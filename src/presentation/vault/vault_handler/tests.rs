use std::sync::Arc;

use async_trait::async_trait;
use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
    middleware,
};
use chrono::Utc;
use ed25519_dalek::SIGNATURE_LENGTH;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;

use crate::{
    presentation::{
        middleware::authentication_middleware::{AuthMiddlewareState, require_authenticated},
        vault::vault_handler::create_vault_handler,
    },
    usecase::{
        error::{Result, UsecaseError},
        port::{
            persistence::{
                dto::ByteArray,
                vault::dto::{
                    node_dto::{
                        ContentPayload, DirectoryTarget, LatestNodeRevision, MetadataPayload, Node,
                        NodeKind, NodeRevision,
                    },
                    vault_dto::Vault,
                },
            },
            service::{
                authentication_service::MockAuthenticationServiceInterface,
                vault_service::{MockVaultServiceInterface, VaultServiceInterface},
            },
        },
        service::dto::user_session::SessionInfo,
    },
    utility::base64::base64encode,
};

#[async_trait]
impl VaultServiceInterface for Arc<Mutex<MockVaultServiceInterface>> {
    async fn is_authorized_to_vault(&mut self, user_id: Uuid, vault_id: Uuid) -> Result<bool> {
        self.lock()
            .await
            .is_authorized_to_vault(user_id, vault_id)
            .await
    }

    async fn is_authorized_to_node(&mut self, user_id: Uuid, node_id: Uuid) -> Result<bool> {
        self.lock()
            .await
            .is_authorized_to_node(user_id, node_id)
            .await
    }

    async fn get_vault_list(&mut self, user_id: Uuid) -> Result<Vec<Vault>> {
        self.lock().await.get_vault_list(user_id).await
    }

    async fn get_vault(&mut self, vault_id: Uuid) -> Result<Vault> {
        self.lock().await.get_vault(vault_id).await
    }

    async fn create_vault(
        &mut self,
        vault_name: ByteArray,
        sign_key_seed_wrap: ByteArray,
        sign_public_key: ByteArray,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
        vault_key_wrap: ByteArray,
        user_id: Uuid,
        wrapper_user_master_key_id: Uuid,
    ) -> Result<Vault> {
        self.lock()
            .await
            .create_vault(
                vault_name,
                sign_key_seed_wrap,
                sign_public_key,
                challenge_id,
                sign,
                vault_key_wrap,
                user_id,
                wrapper_user_master_key_id,
            )
            .await
    }

    async fn get_node_with_latest_revision(&mut self, node_id: Uuid) -> Result<LatestNodeRevision> {
        self.lock()
            .await
            .get_node_with_latest_revision(node_id)
            .await
    }

    async fn get_node_revisions(&mut self, node_id: Uuid) -> Result<Vec<NodeRevision>> {
        self.lock().await.get_node_revisions(node_id).await
    }

    async fn get_children_nodes_with_latest_revision(
        &mut self,
        directory: DirectoryTarget,
    ) -> Result<Vec<LatestNodeRevision>> {
        self.lock()
            .await
            .get_children_nodes_with_latest_revision(directory)
            .await
    }

    async fn get_content_payload(
        &mut self,
        node_id: Uuid,
        serial_number: u64,
        vault_key_id: Uuid,
    ) -> Result<ByteArray> {
        self.lock()
            .await
            .get_content_payload(node_id, serial_number, vault_key_id)
            .await
    }

    async fn delete_vault(
        &mut self,
        vault_id: Uuid,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<()> {
        self.lock()
            .await
            .delete_vault(vault_id, challenge_id, sign)
            .await
    }

    async fn create_node(
        &mut self,
        vault_id: Uuid,
        kind: NodeKind,
        parent_id: Option<Uuid>,
        vault_key_id: Uuid,
        metadata: ByteArray,
        content: Option<ByteArray>,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<Node> {
        self.lock()
            .await
            .create_node(
                vault_id,
                kind,
                parent_id,
                vault_key_id,
                metadata,
                content,
                challenge_id,
                sign,
            )
            .await
    }

    async fn add_new_revision(
        &mut self,
        node_id: Uuid,
        vault_key_id: Uuid,
        metadata: Option<ByteArray>,
        content: Option<ByteArray>,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<LatestNodeRevision> {
        self.lock()
            .await
            .add_new_revision(node_id, vault_key_id, metadata, content, challenge_id, sign)
            .await
    }

    async fn delete_node(
        &mut self,
        node_id: Uuid,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<()> {
        self.lock()
            .await
            .delete_node(node_id, challenge_id, sign)
            .await
    }

    async fn delete_revision(
        &mut self,
        node_id: Uuid,
        serial_number: u64,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<()> {
        self.lock()
            .await
            .delete_revision(node_id, serial_number, challenge_id, sign)
            .await
    }

    async fn issue_challenge(&mut self) -> Result<(Uuid, ByteArray)> {
        self.lock().await.issue_challenge().await
    }
}

#[test]
fn get_vault_forbidden() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_vault()
            .returning(|_, _| Ok(false));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // 保管庫IDによる検索
        let request = Request::builder()
            .method("GET")
            .uri("/00000000-0000-0000-0000-000000000000")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}

#[test]
fn get_vault_directory() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let response_to_be_returned = vec![
            LatestNodeRevision {
                node_id: Uuid::now_v7(),
                vault_id: Uuid::now_v7(),
                vault_key_id: Uuid::now_v7(),
                parent_id: Some(Uuid::now_v7()),
                kind: NodeKind::File,
                created_at: Utc::now(),
                updated_at: Some(Utc::now()),
                serial_number: 11,
                metadata_payload: Some(b"metadata_payload".to_vec()),
            },
            LatestNodeRevision {
                node_id: Uuid::now_v7(),
                vault_id: Uuid::now_v7(),
                vault_key_id: Uuid::now_v7(),
                parent_id: Some(Uuid::now_v7()),
                kind: NodeKind::Directory,
                created_at: Utc::now(),
                updated_at: Some(Utc::now()),
                serial_number: 13,
                metadata_payload: Some(b"metadata_payload".to_vec()),
            },
            LatestNodeRevision {
                node_id: Uuid::now_v7(),
                vault_id: Uuid::now_v7(),
                vault_key_id: Uuid::now_v7(),
                parent_id: Some(Uuid::now_v7()),
                kind: NodeKind::File,
                created_at: Utc::now(),
                updated_at: Some(Utc::now()),
                serial_number: 131,
                metadata_payload: Some(b"metadata_payload".to_vec()),
            },
        ]
        .to_vec();

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_vault()
            .returning(|_, _| Ok(true));
        let response_to_be_returned_clone = response_to_be_returned.clone();
        vault_service
            .expect_get_children_nodes_with_latest_revision()
            .returning(move |_| Ok(response_to_be_returned_clone.clone()));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // 保管庫IDによる検索
        let request = Request::builder()
            .method("GET")
            .uri("/00000000-0000-0000-0000-000000000000/children")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            json,
            serde_json::to_value(&response_to_be_returned).unwrap()
        );

        // ノードIDによる検索
        let request = Request::builder()
            .method("GET")
            .uri("/00000000-0000-0000-0000-000000000000/children")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            json,
            serde_json::to_value(&response_to_be_returned).unwrap()
        );
    });
}

#[test]
fn get_vault_content_forbidden() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_vault()
            .returning(|_, _| Ok(false));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // 保管庫IDによる検索
        let request = Request::builder()
            .method("GET")
            .uri("/00000000-0000-0000-0000-000000000000/children")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}

#[test]
fn get_vault_directory_forbidden() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .returning(|_, _| Ok(false));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // 保管庫IDによる検索
        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000/children")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}
#[test]
fn get_vault_directory_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service.expect_is_authorized_to_vault().never();
        vault_service
            .expect_get_children_nodes_with_latest_revision()
            .never();
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // メソッド不正
        let request = Request::builder()
            .method("PUT")
            .uri("/00000000-0000-0000-0000-000000000000/children")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // パスパラメータ不正
        let request = Request::builder()
            .method("GET")
            .uri("/00000000-0000-0000-0000-000000000000-xx/children")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    });
}

#[test]
fn get_vault_directory_service_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_get_children_nodes_with_latest_revision()
            .returning(move |_| Err(UsecaseError::InternalServerError));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // 保管庫IDによる検索
        let request = Request::builder()
            .method("GET")
            .uri("/00000000-0000-0000-0000-000000000000/children")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    });
}

#[test]
fn create_vault() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let vault_to_be_returned = Vault {
            id: Uuid::now_v7(),
            owner_user_id: Uuid::now_v7(),
            current_vault_key_id: Uuid::now_v7(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let mut vault_service = MockVaultServiceInterface::new();
        let vault_to_be_returned_clone = vault_to_be_returned.clone();
        vault_service
            .expect_create_vault()
            .returning(move |_, _, _, _, _, _, _, _| Ok(vault_to_be_returned_clone.clone()));
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service.expect_get_session_info().returning(|_| {
            Ok(SessionInfo {
                user_id: Uuid::now_v7(),
                session_token: Vec::new(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
        });
        let auth_middleware_state = AuthMiddlewareState {
            auth_service: Arc::new(Mutex::new(auth_service)),
        };
        let auth_middleware =
            middleware::from_fn_with_state(auth_middleware_state, require_authenticated);
        let router =
            create_vault_handler(Arc::new(Mutex::new(vault_service))).layer(auth_middleware);

        let vault_name_base64 = base64encode(b"vault_name_base64".to_vec());
        let sign_key_seed_wrap_base64 = base64encode(b"sign_key_wrap_base64".to_vec());
        let sign_public_key_base64 = base64encode(b"sign_public_key_base64".to_vec());
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let vault_key_wrap_base64 = base64encode(b"vault_key_wrap_base64".to_vec());
        let session_token_base64 = base64encode(b"session_token".to_vec());
        let request = Request::builder()
            .method("POST")
            .uri("/")
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::COOKIE,
                format!("session_token={session_token_base64}"),
            )
            .body(Body::from(
                serde_json::json!({
                    "vaultNameBase64": vault_name_base64,
                    "signKeySeedWrapBase64": sign_key_seed_wrap_base64,
                    "signPublicKeyBase64": sign_public_key_base64,
                    "challengeId": &Uuid::now_v7(),
                    "signBase64": sign_base64,
                    "vaultKeyWrapBase64": vault_key_wrap_base64,
                    "wrapperUserMasterKeyId": &Uuid::now_v7()
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let json = serde_json::from_slice::<serde_json::Value>(
            &to_bytes(response.into_body(), 1024 * 1024).await.unwrap(),
        )
        .unwrap();
        assert_eq!(json, serde_json::to_value(vault_to_be_returned).unwrap());
    });
}

#[test]
fn create_vault_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service.expect_create_vault().never();
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service.expect_get_session_info().returning(|_| {
            Ok(SessionInfo {
                user_id: Uuid::now_v7(),
                session_token: Vec::new(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
        });
        let auth_middleware_state = AuthMiddlewareState {
            auth_service: Arc::new(Mutex::new(auth_service)),
        };
        let auth_middleware =
            middleware::from_fn_with_state(auth_middleware_state, require_authenticated);
        let router =
            create_vault_handler(Arc::new(Mutex::new(vault_service))).layer(auth_middleware);

        let vault_name_base64 = base64encode(b"vault_name_base64".to_vec());
        let sign_key_seed_wrap_base64 = base64encode(b"sign_key_wrap_base64".to_vec());
        let sign_public_key_base64 = base64encode(b"sign_public_key_base64".to_vec());
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let vault_key_wrap_base64 = base64encode(b"vault_key_wrap_base64".to_vec());
        let session_token_base64 = base64encode(b"session_token".to_vec());

        // メソッド不正
        let request = Request::builder()
            .method("PUT")
            .uri("/")
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::COOKIE,
                format!("session_token={session_token_base64}"),
            )
            .body(Body::from(
                serde_json::json!({
                    "vaultNameBase64": vault_name_base64,
                    "signKeySeedWrapBase64": sign_key_seed_wrap_base64,
                    "signPublicKeyBase64": sign_public_key_base64,
                    "challengeId": &Uuid::now_v7(),
                    "signBase64": sign_base64,
                    "vaultKeyWrapBase64": vault_key_wrap_base64,
                    "wrapperUserMasterKeyId": &Uuid::now_v7()
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // uri不正
        let request = Request::builder()
            .method("POST")
            .uri("/xxx")
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::COOKIE,
                format!("session_token={session_token_base64}"),
            )
            .body(Body::from(
                serde_json::json!({
                    "vaultNameBase64": vault_name_base64,
                    "signKeySeedWrapBase64": sign_key_seed_wrap_base64,
                    "signPublicKeyBase64": sign_public_key_base64,
                    "challengeId": &Uuid::now_v7(),
                    "signBase64": sign_base64,
                    "vaultKeyWrapBase64": vault_key_wrap_base64,
                    "wrapperUserMasterKeyId": &Uuid::now_v7()
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // content-type不正
        let request = Request::builder()
            .method("POST")
            .uri("/")
            .header(header::CONTENT_TYPE, "plain/text")
            .header(
                header::COOKIE,
                format!("session_token={session_token_base64}"),
            )
            .body(Body::from(
                serde_json::json!({
                    "vaultNameBase64": vault_name_base64,
                    "signKeySeedWrapBase64": sign_key_seed_wrap_base64,
                    "signPublicKeyBase64": sign_public_key_base64,
                    "challengeId": &Uuid::now_v7(),
                    "signBase64": sign_base64,
                    "vaultKeyWrapBase64": vault_key_wrap_base64,
                    "wrapperUserMasterKeyId": &Uuid::now_v7()
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);

        // vault_name base64エラー
        let request = Request::builder()
            .method("POST")
            .uri("/")
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::COOKIE,
                format!("session_token={session_token_base64}"),
            )
            .body(Body::from(
                serde_json::json!({
                    "vaultNameBase64": "vault_name_base64_error",
                    "signKeySeedWrapBase64": sign_key_seed_wrap_base64,
                    "signPublicKeyBase64": sign_public_key_base64,
                    "challengeId": &Uuid::now_v7(),
                    "signBase64": sign_base64,
                    "vaultKeyWrapBase64": vault_key_wrap_base64,
                    "wrapperUserMasterKeyId": &Uuid::now_v7()
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        // vault_key_wrap base64エラー
        let request = Request::builder()
            .method("POST")
            .uri("/")
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::COOKIE,
                format!("session_token={session_token_base64}"),
            )
            .body(Body::from(
                serde_json::json!({
                    "vaultNameBase64": vault_name_base64,
                    "signKeySeedWrapBase64": sign_key_seed_wrap_base64,
                    "signPublicKeyBase64": sign_public_key_base64,
                    "challengeId": &Uuid::now_v7(),
                    "signBase64": sign_base64,
                    "vaultKeyWrapBase64": "vault_key_wrap_base64_error",
                    "wrapperUserMasterKeyId": &Uuid::now_v7()
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        // wrapper_user_master_key_id UUID形式不正
        let request = Request::builder()
            .method("POST")
            .uri("/")
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::COOKIE,
                format!("session_token={session_token_base64}"),
            )
            .body(Body::from(
                serde_json::json!({
                    "vaultNameBase64": vault_name_base64,
                    "signKeySeedWrapBase64": sign_key_seed_wrap_base64,
                    "signPublicKeyBase64": sign_public_key_base64,
                    "challengeId": &Uuid::now_v7(),
                    "signBase64": sign_base64,
                    "vaultKeyWrapBase64": vault_key_wrap_base64,
                    "wrapperUserMasterKeyId": "00000000-0000-0000-0000-000000000000-xx"
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        // 署名のバイト長不正
        let sign_base64 = base64encode(
            b"012345678901234567890123456789012345678901234567890123456789012".to_vec(), // 63byte
        );
        let request = Request::builder()
            .method("POST")
            .uri("/")
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::COOKIE,
                format!("session_token={session_token_base64}"),
            )
            .body(Body::from(
                serde_json::json!({
                    "vaultNameBase64": vault_name_base64,
                    "signKeySeedWrapBase64": sign_key_seed_wrap_base64,
                    "signPublicKeyBase64": sign_public_key_base64,
                    "challengeId": &Uuid::now_v7(),
                    "signBase64": sign_base64,
                    "vaultKeyWrapBase64": vault_key_wrap_base64,
                    "wrapperUserMasterKeyId": "00000000-0000-0000-0000-000000000000"
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    });
}

#[test]
fn create_vault_service_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_create_vault()
            .returning(move |_, _, _, _, _, _, _, _| Err(UsecaseError::InternalServerError));
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service.expect_get_session_info().returning(|_| {
            Ok(SessionInfo {
                user_id: Uuid::now_v7(),
                session_token: Vec::new(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
        });
        let auth_middleware_state = AuthMiddlewareState {
            auth_service: Arc::new(Mutex::new(auth_service)),
        };
        let auth_middleware =
            middleware::from_fn_with_state(auth_middleware_state, require_authenticated);
        let router =
            create_vault_handler(Arc::new(Mutex::new(vault_service))).layer(auth_middleware);

        let vault_name_base64 = base64encode(b"vault_name_base64".to_vec());
        let sign_key_seed_wrap_base64 = base64encode(b"sign_key_wrap_base64".to_vec());
        let sign_public_key_base64 = base64encode(b"sign_public_key_base64".to_vec());
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let vault_key_wrap_base64 = base64encode(b"vault_key_wrap_base64".to_vec());
        let session_token_base64 = base64encode(b"session_token".to_vec());

        let request = Request::builder()
            .method("POST")
            .uri("/")
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::COOKIE,
                format!("session_token={session_token_base64}"),
            )
            .body(Body::from(
                serde_json::json!({
                    "vaultNameBase64": vault_name_base64,
                    "signKeySeedWrapBase64": sign_key_seed_wrap_base64,
                    "signPublicKeyBase64": sign_public_key_base64,
                    "challengeId": &Uuid::now_v7(),
                    "signBase64": sign_base64,
                    "vaultKeyWrapBase64": vault_key_wrap_base64,
                    "userId": &Uuid::now_v7(),
                    "wrapperUserMasterKeyId": &Uuid::now_v7()
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    });
}

#[test]
fn get_node() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let latest_node_revision_to_be_returned = LatestNodeRevision {
            node_id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            vault_key_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: NodeKind::File,
            created_at: Utc::now(),
            updated_at: Some(Utc::now()),
            serial_number: 113,
            metadata_payload: Some(b"metadata_payload".to_vec()),
        };

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(true));
        let latest_node_revision_to_be_returned_clone = latest_node_revision_to_be_returned.clone();
        vault_service
            .expect_get_node_with_latest_revision()
            .returning(move |_| Ok(latest_node_revision_to_be_returned_clone.clone()));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let json = serde_json::from_slice::<serde_json::Value>(
            &to_bytes(response.into_body(), 1024 * 1024).await.unwrap(),
        )
        .unwrap();
        assert_eq!(
            json,
            serde_json::to_value(latest_node_revision_to_be_returned).unwrap()
        );
    });
}

#[test]
fn get_node_forbidden() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(false));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}

#[test]
fn get_node_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service.expect_is_authorized_to_node().never();
        vault_service.expect_get_node_with_latest_revision().never();
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // メソッド不正
        let request = Request::builder()
            .method("PUT")
            .uri("/node/00000000-0000-0000-0000-000000000000")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // uri不正
        let request = Request::builder()
            .method("GET")
            .uri("/nodde/00000000-0000-0000-0000-000000000000")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        // node_id UUID形式不正
        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000-xx")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    });
}

#[test]
fn get_node_service_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(true));
        vault_service
            .expect_get_node_with_latest_revision()
            .returning(move |_| Err(UsecaseError::InternalServerError));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    });
}

#[test]
fn create_node() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let node_to_be_returned = Node {
            id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: "file".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_vault()
            .once()
            .returning(|_, _| Ok(true));
        let node_to_be_returned_clone = node_to_be_returned.clone();
        vault_service
            .expect_create_node()
            .returning(move |_, _, _, _, _, _, _, _| Ok(node_to_be_returned_clone.clone()));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // リクエスト作成
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let json = serde_json::json!({
            "vaultId": Uuid::now_v7(),
            "kind": "file",
            "parentId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": base64encode(b"metadata".to_vec()),
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let payload = b"content_payload".to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let payload_size = u64::try_from(payload.len()).unwrap();
        let chunk_num = 2u64;
        let request_body = [
            vec![0u8].to_vec(),                  // バージョン(8bit)
            chunk_num.to_be_bytes().to_vec(),    // チャンク数(64bit)
            json_size.to_be_bytes().to_vec(),    // チャンクサイズ(64bit)
            json,                                // チャンク本体
            payload_size.to_be_bytes().to_vec(), // チャンクサイズ(64bit)
            payload,                             // チャンク本体
        ]
        .concat();

        let request = Request::builder()
            .method("POST")
            .uri("/node")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body))
            .unwrap();

        // テスト実行
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let json = serde_json::from_slice::<serde_json::Value>(
            &to_bytes(response.into_body(), 1024 * 1024).await.unwrap(),
        )
        .unwrap();
        assert_eq!(json, serde_json::to_value(node_to_be_returned).unwrap());
    });
}

#[test]
fn create_node_forbidden() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_vault()
            .once()
            .returning(|_, _| Ok(false));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let json = serde_json::json!({
            "vaultId": Uuid::now_v7(),
            "kind": "file",
            "parentId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": base64encode(b"metadata".to_vec()),
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let payload = b"content_payload".to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let payload_size = u64::try_from(payload.len()).unwrap();
        let chunk_num = 2u64;
        let request_body = [
            vec![0u8].to_vec(),                  // バージョン(8bit)
            chunk_num.to_be_bytes().to_vec(),    // チャンク数(64bit)
            json_size.to_be_bytes().to_vec(),    // チャンクサイズ(64bit)
            json,                                // チャンク本体
            payload_size.to_be_bytes().to_vec(), // チャンクサイズ(64bit)
            payload,                             // チャンク本体
        ]
        .concat();
        let request = Request::builder()
            .method("POST")
            .uri("/node")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}

#[test]
fn create_directory_node() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let node_to_be_returned = Node {
            id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: "directory".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_vault()
            .once()
            .returning(|_, _| Ok(true));
        let node_to_be_returned_clone = node_to_be_returned.clone();
        vault_service
            .expect_create_node()
            .returning(move |_, _, _, _, _, _, _, _| Ok(node_to_be_returned_clone.clone()));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // リクエスト作成
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let json = serde_json::json!({
            "vaultId": Uuid::now_v7(),
            "kind": "directory",
            "parentId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": base64encode(b"metadata".to_vec()),
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let chunk_num = 1u64;
        let request_body = [
            vec![0u8].to_vec(),               // バージョン(8bit)
            chunk_num.to_be_bytes().to_vec(), // チャンク数(64bit)
            json_size.to_be_bytes().to_vec(), // チャンクサイズ(64bit)
            json,                             // チャンク本体
        ]
        .concat();

        let request = Request::builder()
            .method("POST")
            .uri("/node")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body))
            .unwrap();

        // テスト実行
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let json = serde_json::from_slice::<serde_json::Value>(
            &to_bytes(response.into_body(), 1024 * 1024).await.unwrap(),
        )
        .unwrap();
        assert_eq!(json, serde_json::to_value(node_to_be_returned).unwrap());
    });
}

#[test]
fn create_node_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service.expect_is_authorized_to_vault().never();
        vault_service.expect_create_node().never();
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // リクエスト作成
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let json = serde_json::json!({
            "vaultId": Uuid::now_v7(),
            "kind": "file",
            "parentId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": base64encode(b"metadata".to_vec()),
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let payload = b"content_payload".to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let payload_size = u64::try_from(payload.len()).unwrap();
        let chunk_num = 2u64;
        let request_body = [
            vec![0u8].to_vec(),                  // バージョン(8bit)
            chunk_num.to_be_bytes().to_vec(),    // チャンク数(64bit)
            json_size.to_be_bytes().to_vec(),    // チャンクサイズ(64bit)
            json.clone(),                        // チャンク本体
            payload_size.to_be_bytes().to_vec(), // チャンクサイズ(64bit)
            payload.clone(),                     // チャンク本体
        ]
        .concat();

        // メソッド不正
        let request = Request::builder()
            .method("PUT")
            .uri("/node")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body.clone()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // uri不正
        let request = Request::builder()
            .method("POST")
            .uri("/nodde")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body.clone()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // content_payload形式不正
        let request_body = [
            vec![0u8].to_vec(),                     // バージョン(8bit)
            chunk_num.to_be_bytes().to_vec(),       // チャンク数(64bit)
            (json_size + 1).to_be_bytes().to_vec(), // チャンクサイズ(64bit)  !!不正!!
            json.clone(),                           // チャンク本体
            payload_size.to_be_bytes().to_vec(),    // チャンクサイズ(64bit)
            payload.clone(),                        // チャンク本体
        ]
        .concat();
        let request = Request::builder()
            .method("POST")
            .uri("/node")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body.clone()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        // content_payload不足
        let request_body = [
            vec![0u8].to_vec(),                     // バージョン(8bit)
            chunk_num.to_be_bytes().to_vec(),       // チャンク数(64bit)
            (json_size + 1).to_be_bytes().to_vec(), // チャンクサイズ(64bit)  !!不正!!
            json.clone(),                           // チャンク本体
        ]
        .concat();
        let request = Request::builder()
            .method("POST")
            .uri("/node")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body.clone()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        // ディレクトリノードにcontentは不要
        let json = serde_json::json!({
            "vaultId": Uuid::now_v7(),
            "kind": "directory",
            "parentId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": base64encode(b"metadata".to_vec()),
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let payload = b"content_payload".to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let payload_size = u64::try_from(payload.len()).unwrap();
        let chunk_num = 2u64;
        let request_body = [
            vec![0u8].to_vec(),                  // バージョン(8bit)
            chunk_num.to_be_bytes().to_vec(),    // チャンク数(64bit)
            json_size.to_be_bytes().to_vec(),    // チャンクサイズ(64bit)
            json.clone(),                        // チャンク本体
            payload_size.to_be_bytes().to_vec(), // チャンクサイズ(64bit)
            payload.clone(),                     // チャンク本体
        ]
        .concat();
        let request = Request::builder()
            .method("POST")
            .uri("/node")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body.clone()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        // kindパースエラー
        let json = serde_json::json!({
            "vaultId": Uuid::now_v7(),
            "kind": "alias",
            "parentId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": base64encode(b"metadata".to_vec()),
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let payload = b"content_payload".to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let payload_size = u64::try_from(payload.len()).unwrap();
        let chunk_num = 2u64;
        let request_body = [
            vec![0u8].to_vec(),                  // バージョン(8bit)
            chunk_num.to_be_bytes().to_vec(),    // チャンク数(64bit)
            json_size.to_be_bytes().to_vec(),    // チャンクサイズ(64bit)
            json.clone(),                        // チャンク本体
            payload_size.to_be_bytes().to_vec(), // チャンクサイズ(64bit)
            payload.clone(),                     // チャンク本体
        ]
        .concat();
        let request = Request::builder()
            .method("POST")
            .uri("/node")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body.clone()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    });
}

#[test]
fn create_node_service_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_vault()
            .once()
            .returning(|_, _| Ok(true));
        vault_service
            .expect_create_node()
            .returning(move |_, _, _, _, _, _, _, _| Err(UsecaseError::InternalServerError));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // リクエスト作成
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let json = serde_json::json!({
            "vaultId": Uuid::now_v7(),
            "kind": "file",
            "parentId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": base64encode(b"metadata".to_vec()),
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let payload = b"content_payload".to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let payload_size = u64::try_from(payload.len()).unwrap();
        let chunk_num = 2u64;
        let request_body = [
            vec![0u8].to_vec(),                  // バージョン(8bit)
            chunk_num.to_be_bytes().to_vec(),    // チャンク数(64bit)
            json_size.to_be_bytes().to_vec(),    // チャンクサイズ(64bit)
            json,                                // チャンク本体
            payload_size.to_be_bytes().to_vec(), // チャンクサイズ(64bit)
            payload,                             // チャンク本体
        ]
        .concat();

        let request = Request::builder()
            .method("POST")
            .uri("/node")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body))
            .unwrap();

        // テスト実行
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    });
}

#[test]
fn get_revisions() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let revisions_to_be_returned = vec![
            NodeRevision {
                node_id: Uuid::now_v7(),
                serial_number: 3,
                revised_at: Utc::now(),
                metadata_payloads: vec![
                    MetadataPayload {
                        vault_key_id: Uuid::now_v7(),
                        payload: b"metadata_payload3".to_vec(),
                    },
                    MetadataPayload {
                        vault_key_id: Uuid::now_v7(),
                        payload: b"metadata_payload3_2".to_vec(),
                    },
                ]
                .to_vec(),
                content_payloads: vec![ContentPayload {
                    vault_key_id: Uuid::now_v7(),
                }]
                .to_vec(),
            },
            NodeRevision {
                node_id: Uuid::now_v7(),
                serial_number: 4,
                revised_at: Utc::now(),
                metadata_payloads: vec![MetadataPayload {
                    vault_key_id: Uuid::now_v7(),
                    payload: b"metadata_payload4".to_vec(),
                }]
                .to_vec(),
                content_payloads: vec![
                    ContentPayload {
                        vault_key_id: Uuid::now_v7(),
                    },
                    ContentPayload {
                        vault_key_id: Uuid::now_v7(),
                    },
                ]
                .to_vec(),
            },
        ]
        .to_vec();

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(true));
        let revisions_to_be_returned_clone = revisions_to_be_returned.clone();
        vault_service
            .expect_get_node_revisions()
            .returning(move |_| Ok(revisions_to_be_returned_clone.clone()));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // テスト実行
        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000/revisions")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let json = serde_json::from_slice::<serde_json::Value>(
            &to_bytes(response.into_body(), 1024 * 1024).await.unwrap(),
        )
        .unwrap();
        assert_eq!(
            json,
            serde_json::to_value(revisions_to_be_returned).unwrap()
        );
    });
}

#[test]
fn get_revisions_forbidden() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(false));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // テスト実行
        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000/revisions")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}
#[test]
fn get_revisions_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service.expect_is_authorized_to_node().never();
        vault_service.expect_get_node_revisions().never();
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // メソッド不正
        let request = Request::builder()
            .method("PUT")
            .uri("/node/00000000-0000-0000-0000-000000000000/revisions")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // uri不正
        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000/revissions")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        // node_id UUID形式不正
        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000-xx/revisions")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    });
}

#[test]
fn get_revisions_service_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(true));
        vault_service
            .expect_get_node_revisions()
            .returning(move |_| Err(UsecaseError::InternalServerError));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // テスト実行
        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000/revisions")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    });
}

#[test]
fn add_new_revision() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let revision_to_be_returned = LatestNodeRevision {
            node_id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            vault_key_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: NodeKind::File,
            created_at: Utc::now(),
            updated_at: Some(Utc::now()),
            serial_number: 11,
            metadata_payload: Some(b"metadata_payload".to_vec()),
        };

        let mut vault_service = MockVaultServiceInterface::new();
        let revision_to_be_returned_clone = revision_to_be_returned.clone();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(true));
        vault_service
            .expect_add_new_revision()
            .once()
            .returning(move |_, _, _, _, _, _| Ok(revision_to_be_returned_clone.clone()));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // リクエストボディ作成
        let metadata_base64 = base64encode(b"metadata_base64".to_vec());
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let json = serde_json::json!({
            "nodeId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": metadata_base64,
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let payload = b"content_payload".to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let payload_size = u64::try_from(payload.len()).unwrap();
        let chunk_num = 2u64;
        let request_body = [
            vec![0u8].to_vec(),
            chunk_num.to_be_bytes().to_vec(),
            json_size.to_be_bytes().to_vec(),
            json,
            payload_size.to_be_bytes().to_vec(),
            payload,
        ]
        .concat();

        // テスト実行
        let request = Request::builder()
            .method("POST")
            .uri("/node/revisions")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let json = serde_json::from_slice::<serde_json::Value>(
            &to_bytes(response.into_body(), 1024 * 1024).await.unwrap(),
        )
        .unwrap();
        assert_eq!(json, serde_json::to_value(revision_to_be_returned).unwrap());
    });
}

#[test]
fn add_new_revision_forbidden() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(false));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // リクエストボディ作成
        let metadata_base64 = base64encode(b"metadata_base64".to_vec());
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let json = serde_json::json!({
            "nodeId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": metadata_base64,
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let payload = b"content_payload".to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let payload_size = u64::try_from(payload.len()).unwrap();
        let chunk_num = 2u64;
        let request_body = [
            vec![0u8].to_vec(),
            chunk_num.to_be_bytes().to_vec(),
            json_size.to_be_bytes().to_vec(),
            json,
            payload_size.to_be_bytes().to_vec(),
            payload,
        ]
        .concat();

        // テスト実行
        let request = Request::builder()
            .method("POST")
            .uri("/node/revisions")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}
#[test]
fn add_new_revision_update_metadata_only() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let revision_to_be_returned = LatestNodeRevision {
            node_id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            vault_key_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: NodeKind::File,
            created_at: Utc::now(),
            updated_at: Some(Utc::now()),
            serial_number: 11,
            metadata_payload: Some(b"metadata_payload".to_vec()),
        };

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(true));
        let revision_to_be_returned_clone = revision_to_be_returned.clone();
        vault_service
            .expect_add_new_revision()
            .once()
            .returning(move |_, _, _, _, _, _| Ok(revision_to_be_returned_clone.clone()));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // リクエストボディ作成
        let metadata_base64 = base64encode(b"metadata_base64".to_vec());
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let json = serde_json::json!({
            "nodeId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": metadata_base64,
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let chunk_num = 1u64;
        let request_body = [
            vec![0u8].to_vec(),
            chunk_num.to_be_bytes().to_vec(),
            json_size.to_be_bytes().to_vec(),
            json,
        ]
        .concat();

        // テスト実行
        let request = Request::builder()
            .method("POST")
            .uri("/node/revisions")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let json = serde_json::from_slice::<serde_json::Value>(
            &to_bytes(response.into_body(), 1024 * 1024).await.unwrap(),
        )
        .unwrap();
        assert_eq!(json, serde_json::to_value(revision_to_be_returned).unwrap());
    });
}

#[test]
fn add_new_revision_update_content_only() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let revision_to_be_returned = LatestNodeRevision {
            node_id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            vault_key_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: NodeKind::File,
            created_at: Utc::now(),
            updated_at: Some(Utc::now()),
            serial_number: 11,
            metadata_payload: Some(b"metadata_payload".to_vec()),
        };

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(true));
        let revision_to_be_returned_clone = revision_to_be_returned.clone();
        vault_service
            .expect_add_new_revision()
            .once()
            .returning(move |_, _, _, _, _, _| Ok(revision_to_be_returned_clone.clone()));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // リクエストボディ作成
        let metadata_base64 = base64encode(b"metadata_base64".to_vec());
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let json = serde_json::json!({
            "nodeId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": metadata_base64,
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let chunk_num = 1u64;
        let request_body = [
            vec![0u8].to_vec(),
            chunk_num.to_be_bytes().to_vec(),
            json_size.to_be_bytes().to_vec(),
            json,
        ]
        .concat();

        // テスト実行
        let request = Request::builder()
            .method("POST")
            .uri("/node/revisions")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let json = serde_json::from_slice::<serde_json::Value>(
            &to_bytes(response.into_body(), 1024 * 1024).await.unwrap(),
        )
        .unwrap();
        assert_eq!(json, serde_json::to_value(revision_to_be_returned).unwrap());
    });
}

#[test]
fn add_new_revision_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service.expect_is_authorized_to_node().never();
        vault_service.expect_add_new_revision().never();
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // リクエストボディ作成
        let metadata_base64 = base64encode(b"metadata_base64".to_vec());
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let json = serde_json::json!({
            "nodeId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": metadata_base64,
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let payload = b"content_payload".to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let payload_size = u64::try_from(payload.len()).unwrap();
        let chunk_num = 2u64;
        let request_body = [
            vec![0u8].to_vec(),
            chunk_num.to_be_bytes().to_vec(),
            json_size.to_be_bytes().to_vec(),
            json,
            payload_size.to_be_bytes().to_vec(),
            payload,
        ]
        .concat();

        // メソッド不正
        let request = Request::builder()
            .method("PUT")
            .uri("/node/revisions")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body.clone()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // uri不正
        let request = Request::builder()
            .method("POST")
            .uri("/nodde/revisions")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body.clone()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        // リクエストパラメータ不正
        // let metadata_base64 = base64encode(b"metadata_base64".to_vec());
        let json = serde_json::json!({
            "noddeId": Uuid::now_v7(), // タイポ
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": metadata_base64,
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let payload = b"content_payload".to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let payload_size = u64::try_from(payload.len()).unwrap();
        let chunk_num = 2u64;
        let request_body = [
            vec![0u8].to_vec(),
            chunk_num.to_be_bytes().to_vec(),
            json_size.to_be_bytes().to_vec(),
            json,
            payload_size.to_be_bytes().to_vec(),
            payload,
        ]
        .concat();
        let request = Request::builder()
            .method("POST")
            .uri("/node/revisions")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body.clone()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        // リクエストパラメータ不正
        let json = serde_json::json!({
            "nodeId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": "テスト"
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let payload = b"content_payload".to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let payload_size = u64::try_from(payload.len()).unwrap();
        let chunk_num = 2u64;
        let request_body = [
            vec![0u8].to_vec(),
            chunk_num.to_be_bytes().to_vec(),
            json_size.to_be_bytes().to_vec(),
            json,
            payload_size.to_be_bytes().to_vec(),
            payload,
        ]
        .concat();
        let request = Request::builder()
            .method("POST")
            .uri("/node/revisions")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body.clone()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        // メタデータもコンテンツも無し
        let json = serde_json::json!({
            "nodeId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let chunk_num = 1u64;
        let request_body = [
            vec![0u8].to_vec(),
            chunk_num.to_be_bytes().to_vec(),
            json_size.to_be_bytes().to_vec(),
            json,
        ]
        .concat();
        let request = Request::builder()
            .method("POST")
            .uri("/node/revisions")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body.clone()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    });
}

#[test]
fn add_new_revision_service_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(true));
        vault_service
            .expect_add_new_revision()
            .once()
            .returning(move |_, _, _, _, _, _| Err(UsecaseError::InternalServerError));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // リクエストボディ作成
        let metadata_base64 = base64encode(b"metadata_base64".to_vec());
        let sign_base64 = base64encode(
            b"0123456789012345678901234567890123456789012345678901234567890123".to_vec(),
        );
        let json = serde_json::json!({
            "nodeId": Uuid::now_v7(),
            "vaultKeyId": Uuid::now_v7(),
            "metadataBase64": metadata_base64,
            "challengeId": Uuid::now_v7(),
            "signBase64": sign_base64,
        })
        .to_string()
        .as_bytes()
        .to_vec();
        let payload = b"content_payload".to_vec();
        let json_size = u64::try_from(json.len()).unwrap();
        let payload_size = u64::try_from(payload.len()).unwrap();
        let chunk_num = 2u64;
        let request_body = [
            vec![0u8].to_vec(),
            chunk_num.to_be_bytes().to_vec(),
            json_size.to_be_bytes().to_vec(),
            json,
            payload_size.to_be_bytes().to_vec(),
            payload,
        ]
        .concat();

        // テスト実行
        let request = Request::builder()
            .method("POST")
            .uri("/node/revisions")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(request_body))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    });
}

#[test]
fn get_node_payload() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let payload_to_be_returned = b"content_payload".to_vec();

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(true));
        let payload_to_be_returned_clone = payload_to_be_returned.clone();
        vault_service
            .expect_get_content_payload()
            .once()
            .returning(move |_, _, _| Ok(payload_to_be_returned_clone.clone()));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // テスト実行
        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000/13/payload/00000000-0000-0000-0001-000000000000")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024*1024).await.unwrap().to_vec();
        assert_eq!(body, payload_to_be_returned);
    });
}

#[test]
fn get_node_payload_forbidden() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(false));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // テスト実行
        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000/13/payload/00000000-0000-0000-0001-000000000000")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}

#[test]
fn get_node_payload_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service.expect_is_authorized_to_node().never();
        vault_service
            .expect_get_content_payload()
            .never();
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // メソッド不正
        let request = Request::builder()
            .method("POST")
            .uri("/node/00000000-0000-0000-0000-000000000000/13/payload/00000000-0000-0000-0001-000000000000")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // uri不正
        let request = Request::builder()
            .method("GET")
            .uri("/nodde/00000000-0000-0000-0000-000000000000/13/payload/00000000-0000-0000-0001-000000000000")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        // パスパラメータ不正
        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000/13/payload")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    });
}

#[test]
fn get_node_payload_service_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(|_, _| Ok(true));
        vault_service
            .expect_get_content_payload()
            .once()
            .returning(move |_, _, _| Err(UsecaseError::InternalServerError));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        // テスト実行
        let request = Request::builder()
            .method("GET")
            .uri("/node/00000000-0000-0000-0000-000000000000/13/payload/00000000-0000-0000-0001-000000000000")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id: Uuid::now_v7(),
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    });
}

#[test]
fn delete_node() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let node_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();
        let challenge_id = Uuid::now_v7();
        let sign = b"0123456789012345678901234567890123456789012345678901234567890123".clone();

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(move |uid, nid| {
                assert_eq!(uid, user_id);
                assert_eq!(nid, node_id);
                Ok(true)
            });
        vault_service
            .expect_delete_node()
            .once()
            .returning(move |nid, cid, s| {
                assert_eq!(nid, node_id);
                assert_eq!(cid, challenge_id);
                assert_eq!(s, sign);
                Ok(())
            });
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        let request = Request::builder()
            .method("DELETE")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/node")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id,
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(
                serde_json::json!({
                    "nodeId": node_id,
                    "challengeId": challenge_id,
                    "signBase64": base64encode(sign.to_vec()),
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    });
}

#[test]
fn delete_forbidden() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let node_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(move |_, _| Ok(false));
        vault_service.expect_delete_node().never();
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        let request = Request::builder()
            .method("DELETE")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/node")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id,
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(
                serde_json::json!({
                    "nodeId": node_id,
                    "challengeId": Uuid::now_v7(),
                    "signBase64": base64encode(b"0123456789012345678901234567890123456789012345678901234567890123".to_vec())
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}

#[test]
fn delete_revision() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let node_id = Uuid::now_v7();
        let serial_number = 113;
        let user_id = Uuid::now_v7();
        let challenge_id = Uuid::now_v7();
        let sign = b"0123456789012345678901234567890123456789012345678901234567890123".clone();

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(move |uid, nid| {
                assert_eq!(uid, user_id);
                assert_eq!(nid, node_id);
                Ok(true)
            });
        vault_service
            .expect_delete_revision()
            .once()
            .returning(move |nid, num, cid, s| {
                assert_eq!(nid, node_id);
                assert_eq!(num, serial_number);
                assert_eq!(cid, challenge_id);
                assert_eq!(s, sign);
                Ok(())
            });
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        let request = Request::builder()
            .method("DELETE")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/node/revisions")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id,
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(
                serde_json::json!({
                    "nodeId": node_id,
                    "serialNumber": serial_number,
                    "challengeId": challenge_id,
                    "signBase64": base64encode(sign.to_vec()),
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    });
}

#[test]
fn delete_revision_forbidden() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let node_id = Uuid::now_v7();
        let serial_number = 113;
        let user_id = Uuid::now_v7();

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_node()
            .once()
            .returning(move |_, _| Ok(false));
        vault_service.expect_delete_revision().never();
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        let request = Request::builder()
            .method("DELETE")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/node/revisions")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id,
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(
                serde_json::json!({
                    "nodeId": node_id,
                    "serialNumber": serial_number,
                    "challengeId": Uuid::now_v7(),
                    "signBase64": base64encode(b"0123456789012345678901234567890123456789012345678901234567890123".to_vec()),
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}

#[test]
fn delete_vault() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let vault_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_vault()
            .once()
            .returning(move |uid, vid| {
                assert_eq!(uid, user_id);
                assert_eq!(vid, vault_id);
                Ok(true)
            });
        vault_service
            .expect_delete_vault()
            .once()
            .returning(move |vid, _, _| {
                assert_eq!(vid, vault_id);
                Ok(())
            });
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        let challenge_id = Uuid::now_v7();
        let sign = b"0123456789012345678901234567890123456789012345678901234567890123";
        let sign_base64 = base64encode(sign.to_vec());
        let request = Request::builder()
            .method("DELETE")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id,
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(
                serde_json::json!({
                    "vaultId": vault_id,
                    "challengeId": challenge_id,
                    "signBase64": sign_base64,
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    });
}

#[test]
fn delete_vault_forbidden() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let vault_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();

        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_is_authorized_to_vault()
            .once()
            .returning(move |_, _| Ok(false));
        vault_service.expect_delete_vault().never();
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        let challenge_id = Uuid::now_v7();
        let sign = b"0123456789012345678901234567890123456789012345678901234567890123";
        let sign_base64 = base64encode(sign.to_vec());
        let request = Request::builder()
            .method("DELETE")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/")
            .extension(SessionInfo {
                session_token: Vec::new(),
                user_id,
                passkey_id: Uuid::now_v7(),
                passkey_cred_id: Vec::new(),
            })
            .body(Body::from(
                serde_json::json!({
                    "vaultId": vault_id,
                    "challengeId": challenge_id,
                    "signBase64": sign_base64,
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}

#[test]
fn request_challenge() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut vault_service = MockVaultServiceInterface::new();
        vault_service
            .expect_issue_challenge()
            .once()
            .returning(|| Ok((Uuid::now_v7(), Vec::new())));
        let router = create_vault_handler(Arc::new(Mutex::new(vault_service)));

        let request = Request::builder()
            .method("POST")
            .uri("/request_challenge")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    });
}
