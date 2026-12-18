use std::sync::Arc;

use assert_json_diff::assert_json_eq;
use async_trait::async_trait;
use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use axum_extra::extract::cookie::Cookie;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;
use webauthn_rs::prelude::{CreationChallengeResponse, RequestChallengeResponse};

use crate::{
    presentation::authentication::{
        auth_handler::{
            create_auth_handler,
            test_data::{
                TEST_CREATION_CHALLENGE_RESPONSE, TEST_PUBLIC_KEY_CREDENTIAL,
                TEST_REQUEST_CHALLENGE_RESPONSE,
            },
        },
        response::PostLoginStartResponse,
    },
    usecase::{
        error::Result,
        port::{
            persistence::authentication::{
                user_repository::UserIdentifierOption,
                user_session_repository::{USER_SESSION_TOKEN_SIZE_IN_BYTE, UserSessionToken},
                webauthn_request_repository::{WEBAUTHN_TOKEN_SIZE_IN_BYTE, WebAuthnRequestToken},
            },
            service::authentication_service::{
                AuthenticationServiceInterface, MockAuthenticationServiceInterface,
            },
        },
        service::dto::{
            user_session::SessionInfo,
            webauthn_request::{
                AuthenticatePasskeyRegistrationRequest, AuthenticatePasskeyRegistrationResponse,
                FinishAuthenticationRequest, FinishPasskeyRegistrationRequest, FinishSignupRequest,
                StartPasskeyRegistrationResponse, VerifyEmailRequest, VerifyEmailResponse,
            },
        },
    },
    utility::{base64::base64encode, rand::generate_random_bytes},
};

#[async_trait]
impl AuthenticationServiceInterface for Arc<Mutex<MockAuthenticationServiceInterface>> {
    async fn is_user_identifier_available(
        &mut self,
        user_info: UserIdentifierOption,
    ) -> Result<bool> {
        self.lock()
            .await
            .is_user_identifier_available(user_info)
            .await
    }

    async fn start_signup(&mut self, email: String) -> Result<()> {
        self.lock().await.start_signup(email).await
    }

    async fn get_signup_email(&mut self, token: WebAuthnRequestToken) -> Result<String> {
        self.lock().await.get_signup_email(token).await
    }

    async fn verify_email(&mut self, req: VerifyEmailRequest) -> Result<VerifyEmailResponse> {
        self.lock().await.verify_email(req).await
    }

    async fn finish_signup(&mut self, req: FinishSignupRequest) -> Result<UserSessionToken> {
        self.lock().await.finish_signup(req).await
    }

    async fn start_authentication(
        &mut self,
    ) -> Result<(WebAuthnRequestToken, RequestChallengeResponse)> {
        self.lock().await.start_authentication().await
    }

    async fn finish_authentication(
        &mut self,
        req: FinishAuthenticationRequest,
    ) -> Result<UserSessionToken> {
        self.lock().await.finish_authentication(req).await
    }

    async fn get_session_info(&mut self, session_token: UserSessionToken) -> Result<SessionInfo> {
        self.lock().await.get_session_info(session_token).await
    }

    async fn revoke_session(&mut self, session_token: UserSessionToken) -> Result<()> {
        self.lock().await.revoke_session(session_token).await
    }

    async fn start_passkey_registration(
        &mut self,
        user_id: Uuid,
    ) -> Result<(WebAuthnRequestToken, StartPasskeyRegistrationResponse)> {
        self.lock().await.start_passkey_registration(user_id).await
    }

    async fn authenticate_passkey_registration(
        &mut self,
        req: AuthenticatePasskeyRegistrationRequest,
    ) -> Result<AuthenticatePasskeyRegistrationResponse> {
        self.lock()
            .await
            .authenticate_passkey_registration(req)
            .await
    }

    async fn finish_passkey_registration(
        &mut self,
        req: FinishPasskeyRegistrationRequest,
    ) -> Result<UserSessionToken> {
        self.lock().await.finish_passkey_registration(req).await
    }
}

#[test]
fn get_signup_email() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service
            .expect_get_signup_email()
            .once()
            .returning(|_| Ok(String::from("test@test.com")));
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        let request = Request::builder()
            .method("GET")
            .uri("/signup/get_email?token=jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();

        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&body.to_vec()).unwrap();
        assert_json_eq!(body, serde_json::json!({"email": "test@test.com"}));
    });
}

#[test]
fn get_signup_email_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service.expect_get_signup_email().never();
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        // メソッド不正
        let request = Request::builder()
            .method("POST")
            .uri("/signup/get_email?token=jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // URLミススペル
        let request = Request::builder()
            .method("GET")
            .uri("/signups/get_emails?token=jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        // base64エンコード不正
        let request = Request::builder()
            .method("GET")
            .uri("/signup/get_email?token=aaaaa")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    });
}

// #[test]
// fn post_signup_request() {
//     tokio::runtime::Runtime::new().unwrap().block_on(async {
//         let mut auth_service = MockAuthenticationServiceInterface::new();
//         auth_service
//             .expect_start_signup()
//             .once()
//             .returning(|_| Ok(()));
//         let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

//         // リクエストを送信
//         let request = Request::builder()
//             .method("POST")
//             .uri("/signup/request")
//             .header(header::CONTENT_TYPE, "application/json")
//             .body(Body::from(
//                 serde_json::json!({"email": "test@test.com"}).to_string(),
//             ))
//             .unwrap();
//         let response = router.oneshot(request).await.unwrap();

//         // レスポンスチェック
//         assert_eq!(response.status(), StatusCode::OK);
//         assert!(response.headers().get(header::CONTENT_TYPE).is_none());
//         let body = to_bytes(response.into_body(), 1024).await.unwrap();
//         assert!(body.is_empty());
//     });
// }

// #[test]
// fn post_signup_request_validation_error() {
//     tokio::runtime::Runtime::new().unwrap().block_on(async {
//         let mut auth_service = MockAuthenticationServiceInterface::new();
//         auth_service.expect_start_signup().never();
//         let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

//         // メソッド不正
//         let request = Request::builder()
//             .method("GET")
//             .uri("/signup/request")
//             .header(header::CONTENT_TYPE, "application/json")
//             .body(Body::from(
//                 serde_json::json!({"email": "test@test.com"}).to_string(),
//             ))
//             .unwrap();
//         let response = router.clone().oneshot(request).await.unwrap();
//         assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

//         // URLスペルミス
//         let request = Request::builder()
//             .method("POST")
//             .uri("/signup_/request")
//             .header(header::CONTENT_TYPE, "application/json")
//             .body(Body::from(
//                 serde_json::json!({"email": "test@test.com"}).to_string(),
//             ))
//             .unwrap();
//         let response = router.clone().oneshot(request).await.unwrap();
//         assert_eq!(response.status(), StatusCode::NOT_FOUND);

//         // content-type不正
//         let request = Request::builder()
//             .method("POST")
//             .uri("/signup/request")
//             .header(header::CONTENT_TYPE, "plain/text")
//             .body(Body::from(
//                 serde_json::json!({"email": "test@test.com"}).to_string(),
//             ))
//             .unwrap();
//         let response = router.clone().oneshot(request).await.unwrap();
//         assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);

//         // 空json
//         let request = Request::builder()
//             .method("POST")
//             .uri("/signup/request")
//             .header(header::CONTENT_TYPE, "application/json")
//             .body(Body::from(serde_json::json!({}).to_string()))
//             .unwrap();
//         let response = router.clone().oneshot(request).await.unwrap();
//         assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

//         // json形式不正
//         let request = Request::builder()
//             .method("POST")
//             .uri("/signup/request")
//             .header(header::CONTENT_TYPE, "application/json")
//             .body(Body::from(
//                 serde_json::json!({"email_address": "test@test.com"}).to_string(),
//             ))
//             .unwrap();
//         let response = router.clone().oneshot(request).await.unwrap();
//         assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
//     });
// }

#[test]
fn post_signup_request_not_found() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service.expect_start_signup().never();
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        // リクエストを送信
        let request = Request::builder()
            .method("POST")
            .uri("/signup/request")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({"email": "test@test.com"}).to_string(),
            ))
            .unwrap();
        let response = router.oneshot(request).await.unwrap();

        // レスポンスチェック
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    });
}

#[test]
fn post_verify_email() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service.expect_verify_email().once().returning(|_| {
            Ok(
                serde_json::from_str::<CreationChallengeResponse>(TEST_CREATION_CHALLENGE_RESPONSE)
                    .unwrap(),
            )
        });
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        let request = Request::builder()
            .method("POST")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/signup/verify_email")
            .body(Body::from(
                serde_json::json!({
                    "token": "jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI",
                    "email": "test@test.com",
                    "userName": "user_name",
                    "displayName": "display name"
                })
                .to_string(),
            ))
            .unwrap();
        let _response = router.clone().oneshot(request).await.unwrap();
    });
}

#[test]
fn post_verify_email_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service.expect_verify_email().never();
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        // メソッド不正
        let request = Request::builder()
            .method("GET")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/signup/verify_email")
            .body(Body::from(
                serde_json::json!({
                    "token": "jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI",
                    "email": "test@test.com",
                    "userName": "user_name",
                    "displayName": "display name"
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // URLタイポ
        let request = Request::builder()
            .method("POST")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/signups/verify_emails")
            .body(Body::from(
                serde_json::json!({
                    "token": "jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI",
                    "email": "test@test.com",
                    "userName": "user_name",
                    "displayName": "display name"
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        // content-type不正
        let request = Request::builder()
            .method("POST")
            .header(header::CONTENT_TYPE, "plain/text")
            .uri("/signup/verify_email")
            .body(Body::from(
                serde_json::json!({
                    "token": "jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI",
                    "email": "test@test.com",
                    "userName": "user_name",
                    "displayName": "display name"
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);

        // base64デコード不可なtoken
        let request = Request::builder()
            .method("POST")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/signup/verify_email")
            .body(Body::from(
                serde_json::json!({
                    "token": "aaa",
                    "email": "test@test.com",
                    "userName": "user_name",
                    "displayName": "display name"
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    });
}

#[test]
fn post_signup_complete() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        let session_token = generate_random_bytes(USER_SESSION_TOKEN_SIZE_IN_BYTE).unwrap();
        let session_token_ret = session_token.clone();
        auth_service
            .expect_finish_signup()
            .once()
            .returning(move |_| Ok(session_token_ret.clone()));
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        let reg = serde_json::from_str::<serde_json::Value>(TEST_PUBLIC_KEY_CREDENTIAL).unwrap();

        let request = Request::builder()
            .method("POST")
            .uri("/signup/complete")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({
                    "token": "jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI",
                    "reg": reg,
                    "keyWrap": base64encode(b"key_wrap".to_vec()),
                    "encryptedPasskeyName": base64encode(b"encrypted_passkey_name".to_vec())
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        let session_token_cookie = response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .filter_map(|cookie| {
                let cookie = Cookie::parse(cookie.to_str().unwrap()).unwrap();
                if cookie.name() == "session_token" {
                    Some(cookie)
                } else {
                    None
                }
            })
            .collect::<Vec<Cookie>>();
        assert_eq!(session_token_cookie.len(), 1);
        assert_eq!(session_token_cookie[0].value(), base64encode(session_token));
        assert_eq!(session_token_cookie[0].http_only(), Some(true));
    });
}

#[test]
fn post_signup_complete_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service.expect_finish_signup().never();
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        let reg = serde_json::from_str::<serde_json::Value>(TEST_PUBLIC_KEY_CREDENTIAL).unwrap();

        // メソッド不正
        let request = Request::builder()
            .method("GET")
            .uri("/signup/complete")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({
                    "token": "jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI",
                    "reg": reg,
                    "keyWrap": base64encode(b"key_wrap".to_vec()),
                    "encryptedPasskeyName": base64encode(b"encrypted_passkey_name".to_vec())
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // URLタイポ
        let request = Request::builder()
            .method("POST")
            .uri("/signups/completes")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({
                    "token": "jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI",
                    "reg": reg,
                    "keyWrap": base64encode(b"key_wrap".to_vec()),
                    "encryptedPasskeyName": base64encode(b"encrypted_passkey_name".to_vec())
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        // content-type不正
        let request = Request::builder()
            .method("POST")
            .uri("/signup/complete")
            .header(header::CONTENT_TYPE, "plain/text")
            .body(Body::from(
                serde_json::json!({
                    "token": "jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI",
                    "reg": reg,
                    "keyWrap": base64encode(b"key_wrap".to_vec()),
                    "encryptedPasskeyName": base64encode(b"encrypted_passkey_name".to_vec())
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);

        // token不正
        let request = Request::builder()
            .method("POST")
            .uri("/signup/complete")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({
                    "token": "aaa",
                    "reg": reg,
                    "keyWrap": base64encode(b"key_wrap".to_vec()),
                    "encryptedPasskeyName": base64encode(b"encrypted_passkey_name".to_vec())
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        // reg不正
        let request = Request::builder()
            .method("POST")
            .uri("/signup/complete")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({
                    "token": "jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI",
                    "reg": serde_json::json!({"test": "test"}),
                    "keyWrap": base64encode(b"key_wrap".to_vec()),
                    "encryptedPasskeyName": base64encode(b"encrypted_passkey_name".to_vec())
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        // key_wrap base64デコードエラー
        let request = Request::builder()
            .method("POST")
            .uri("/signup/complete")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({
                    "token": "jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI",
                    "reg": reg,
                    "keyWrap": b"key_wrap".to_vec(),
                    "encryptedPasskeyName": base64encode(b"encrypted_passkey_name".to_vec())
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        // encrypted_passkey_name base64デコードエラー
        let request = Request::builder()
            .method("POST")
            .uri("/signup/complete")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({
                    "token": "jTI4n3PM4zP-B0OpqUwijmd5-Y4xUX0cNLslvkI7yLI",
                    "reg": reg,
                    "keyWrap": base64encode(b"key_wrap".to_vec()),
                    "encryptedPasskeyName": b"encrypted_passkey_name".to_vec()
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    });
}

#[test]
fn post_login_start_by_email() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        let request_token = generate_random_bytes(WEBAUTHN_TOKEN_SIZE_IN_BYTE).unwrap();
        let request_token_ret = request_token.clone();
        auth_service
            .expect_start_authentication()
            .once()
            .returning(move || {
                Ok((
                    request_token_ret.clone(),
                    serde_json::from_str::<RequestChallengeResponse>(
                        TEST_REQUEST_CHALLENGE_RESPONSE,
                    )
                    .unwrap(),
                ))
            });
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        let request = Request::builder()
            .method("POST")
            .uri("/login/start")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({
                    "email": "test@test.com"
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        let response = serde_json::from_slice::<PostLoginStartResponse>(&body.to_vec()).unwrap();
        assert_eq!(response.token, base64encode(request_token));
    });
}

#[test]
fn post_login_start_by_username() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        let request_token = generate_random_bytes(WEBAUTHN_TOKEN_SIZE_IN_BYTE).unwrap();
        let request_token_ret = request_token.clone();
        auth_service
            .expect_start_authentication()
            .once()
            .returning(move || {
                Ok((
                    request_token_ret.clone(),
                    serde_json::from_str::<RequestChallengeResponse>(
                        TEST_REQUEST_CHALLENGE_RESPONSE,
                    )
                    .unwrap(),
                ))
            });
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        let request = Request::builder()
            .method("POST")
            .uri("/login/start")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({
                    "userName": "test00"
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        let response = serde_json::from_slice::<PostLoginStartResponse>(&body.to_vec()).unwrap();
        assert_eq!(response.token, base64encode(request_token));
    });
}

#[test]
fn post_login_start_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service.expect_finish_authentication().never();
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        // メソッド不正
        let request = Request::builder()
            .method("GET")
            .uri("/login/start")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({
                    "email": "test@test.com"
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // URLタイポ
        let request = Request::builder()
            .method("POST")
            .uri("/logins/starts")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({
                    "email": "test@test.com"
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    });
}

#[test]
fn post_finish_login() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        let session_token = generate_random_bytes(USER_SESSION_TOKEN_SIZE_IN_BYTE).unwrap();
        let session_token_ret = session_token.clone();
        auth_service
            .expect_finish_authentication()
            .once()
            .returning(move |_| Ok(session_token_ret.clone()));
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        let public_key_credential =
            serde_json::json!({
                "id": "AQID",
                "rawId": "AQID",
                "type": "public-key",
                "response": {
                    "authenticatorData": "AQID",
                    "clientDataJSON": "AQID",
                    "signature": "AQID",
                    "userHandle": null
                }
            });
        let request = Request::builder()
            .method("POST")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/login/finish")
            .body(Body::from(
                serde_json::json!({
                    "token": base64encode(generate_random_bytes(WEBAUTHN_TOKEN_SIZE_IN_BYTE).unwrap()),
                    "reg": public_key_credential
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        let session_token_cookie = response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .filter_map(|cookie| {
                let cookie = Cookie::parse(cookie.to_str().unwrap()).unwrap();
                if cookie.name() == "session_token" {
                    Some(cookie)
                } else {
                    None
                }
            })
            .collect::<Vec<Cookie>>();
        assert_eq!(session_token_cookie.len(), 1);
        assert_eq!(session_token_cookie[0].value(), base64encode(session_token));
        assert_eq!(session_token_cookie[0].http_only(), Some(true));
    });
}

#[test]
fn post_finish_login_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service.expect_finish_authentication().never();
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        let public_key_credential =
            serde_json::json!({
                "id": "AQID",
                "rawId": "AQID",
                "type": "public-key",
                "response": {
                    "authenticatorData": "AQID",
                    "clientDataJSON": "AQID",
                    "signature": "AQID",
                    "userHandle": null
                }
            });

        // メソッド不正
        let request = Request::builder()
            .method("GET")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/login/finish")
            .body(Body::from(
                serde_json::json!({
                    "token": base64encode(generate_random_bytes(WEBAUTHN_TOKEN_SIZE_IN_BYTE).unwrap()),
                    "reg": public_key_credential.clone()
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // content-type不正
        let request = Request::builder()
            .method("POST")
            .header(header::CONTENT_TYPE, "plain/text")
            .uri("/login/finish")
            .body(Body::from(
                serde_json::json!({
                    "token": base64encode(generate_random_bytes(WEBAUTHN_TOKEN_SIZE_IN_BYTE).unwrap()),
                    "reg": public_key_credential.clone()
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);

        // URLタイポ
        let request = Request::builder()
            .method("POST")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/logins/finishs")
            .body(Body::from(
                serde_json::json!({
                    "token": base64encode(generate_random_bytes(WEBAUTHN_TOKEN_SIZE_IN_BYTE).unwrap()),
                    "reg": public_key_credential.clone()
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        // token base64デコードエラー
        let request = Request::builder()
            .method("POST")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/login/finish")
            .body(Body::from(
                serde_json::json!({
                    "token": "aaa",
                    "reg": public_key_credential.clone()
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        // reg形式不正
        let request = Request::builder()
            .method("POST")
            .header(header::CONTENT_TYPE, "application/json")
            .uri("/login/finish")
            .body(Body::from(
                serde_json::json!({
                    "token": base64encode(generate_random_bytes(WEBAUTHN_TOKEN_SIZE_IN_BYTE).unwrap()),
                    "reg": serde_json::json!({"test": "test"})
                })
                .to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    });
}
