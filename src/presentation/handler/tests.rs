use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
    routing::{get, post},
};
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;

use crate::{
    presentation::{
        handler::create_handler, middleware::authentication_middleware::AuthMiddlewareState,
    },
    usecase::{
        port::service::authentication_service::MockAuthenticationServiceInterface,
        service::dto::user_session::SessionInfo,
    },
    utility::base64::base64encode,
};

#[test]
fn healthcheck() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let auth_handler = Router::new().route("/test", get(|| async { "auth test" }));
        let key_handler = Router::new().route("/test", get(|| async { "key test" }));
        let vault_handler = Router::new().route("/test", get(|| async { "vault test" }));
        let session_handler = Router::new().route("/test", get(|| async { "session test" }));
        let user_setting_handler = Router::new().route("/test", get(|| async { "session test" }));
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
        let router = create_handler(
            auth_handler,
            key_handler,
            vault_handler,
            session_handler,
            user_setting_handler,
            auth_middleware_state,
            "https://minobox.dev".to_string(),
        );

        // healthcheck呼び出し
        let request = Request::builder()
            .method("GET")
            .uri("/healthcheck")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    });
}

#[test]
fn auth_route() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let auth_handler = Router::new().route("/test", get(|| async { "auth test" }));
        let key_handler = Router::new().route("/test", get(|| async { "key test" }));
        let vault_handler = Router::new().route("/test", get(|| async { "vault test" }));
        let session_handler = Router::new().route("/test", get(|| async { "session test" }));
        let user_setting_handler = Router::new().route("/test", get(|| async { "session test" }));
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
        let router = create_handler(
            auth_handler,
            key_handler,
            vault_handler,
            session_handler,
            user_setting_handler,
            auth_middleware_state,
            "https://minobox.dev".to_string(),
        );

        // テスト実行
        let request = Request::builder()
            .method("GET")
            .uri("/auth/test")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    });
}

#[test]
fn vault_route() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let auth_handler = Router::new().route("/test", get(|| async { "auth test" }));
        let key_handler = Router::new().route("/test", get(|| async { "key test" }));
        let vault_handler = Router::new().route("/test", get(|| async { "vault test" }));
        let session_handler = Router::new().route("/test", get(|| async { "session test" }));
        let user_setting_handler = Router::new().route("/test", get(|| async { "session test" }));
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
        let router = create_handler(
            auth_handler,
            key_handler,
            vault_handler,
            session_handler,
            user_setting_handler,
            auth_middleware_state,
            "https://minobox.dev".to_string(),
        );

        // tokenあり
        let token_base64 = base64encode(b"token".to_vec());
        let cookie_value = format!("session_token={token_base64}");
        let request = Request::builder()
            .method("GET")
            .uri("/vault/test")
            .header(header::COOKIE, cookie_value)
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        // token無し
        let request = Request::builder()
            .method("GET")
            .uri("/vault/test")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    });
}

#[test]
fn session_route() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let auth_handler = Router::new().route("/test", get(|| async { "auth test" }));
        let key_handler = Router::new().route("/test", get(|| async { "key test" }));
        let vault_handler = Router::new().route("/test", get(|| async { "vault test" }));
        let session_handler = Router::new().route("/test", get(|| async { "session test" }));
        let user_setting_handler = Router::new().route("/test", get(|| async { "session test" }));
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
        let router = create_handler(
            auth_handler,
            key_handler,
            vault_handler,
            session_handler,
            user_setting_handler,
            auth_middleware_state,
            "https://minobox.dev".to_string(),
        );

        // tokenあり
        let token_base64 = base64encode(b"token".to_vec());
        let cookie_value = format!("session_token={token_base64}");
        let request = Request::builder()
            .method("GET")
            .uri("/session/test")
            .header(header::COOKIE, cookie_value)
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        // token無し
        let request = Request::builder()
            .method("GET")
            .uri("/session/test")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    });
}

#[test]
fn key_route() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let auth_handler = Router::new().route("/test", get(|| async { "auth test" }));
        let key_handler = Router::new().route("/test", get(|| async { "key test" }));
        let vault_handler = Router::new().route("/test", get(|| async { "vault test" }));
        let session_handler = Router::new().route("/test", get(|| async { "session test" }));
        let user_setting_handler = Router::new().route("/test", get(|| async { "session test" }));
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
        let router = create_handler(
            auth_handler,
            key_handler,
            vault_handler,
            session_handler,
            user_setting_handler,
            auth_middleware_state,
            "https://minobox.dev".to_string(),
        );

        // tokenあり
        let token_base64 = base64encode(b"token".to_vec());
        let cookie_value = format!("session_token={token_base64}");
        let request = Request::builder()
            .method("GET")
            .uri("/key/test")
            .header(header::COOKIE, cookie_value)
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        // token無し
        let request = Request::builder()
            .method("GET")
            .uri("/key/test")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    });
}

#[test]
fn origin_check() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let auth_handler = Router::new().route("/test", get(|| async { "auth test" }));
        let key_handler = Router::new().route("/test", get(|| async { "key test" }));
        let vault_handler = Router::new().route("/test", post(|| async { "vault test" }));
        let session_handler = Router::new().route("/test", get(|| async { "session test" }));
        let user_setting_handler = Router::new().route("/test", get(|| async { "session test" }));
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
        let router = create_handler(
            auth_handler,
            key_handler,
            vault_handler,
            session_handler,
            user_setting_handler,
            auth_middleware_state,
            "https://minobox.dev".to_string(),
        );

        // originあり
        let token_base64 = base64encode(b"token".to_vec());
        let cookie_value = format!("session_token={token_base64}");
        let request = Request::builder()
            .method("POST")
            .uri("/vault/test")
            .header(header::COOKIE, cookie_value.clone())
            .header(header::ORIGIN, "https://minobox.dev")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        // origin違い
        let request = Request::builder()
            .method("POST")
            .uri("/vault/test")
            .header(header::COOKIE, cookie_value.clone())
            .header(header::ORIGIN, "https://minoboxes.dev") // origin違い
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        // originなし
        let request = Request::builder()
            .method("POST")
            .uri("/vault/test")
            .header(header::COOKIE, cookie_value.clone())
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}
