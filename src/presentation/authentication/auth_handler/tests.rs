use std::sync::Arc;

use assert_json_diff::assert_json_eq;
use async_trait::async_trait;
use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use tokio::sync::Mutex;
use tower::ServiceExt;
use webauthn_rs::prelude::RequestChallengeResponse;

use crate::{
    presentation::authentication::auth_handler::create_auth_handler,
    usecase::{
        error::Result,
        port::{
            persistence::authentication::{
                user_repository::UserIdentifierOption, user_session_repository::UserSessionToken,
                webauthn_request_repository::WebAuthnRequestToken,
            },
            service::authentication_service::{
                AuthenticationServiceInterface, MockAuthenticationServiceInterface,
            },
        },
        service::dto::webauthn_request::{
            FinishAuthenticationRequest, FinishSignupRequest, VerifyEmailRequest,
            VerifyEmailResponse,
        },
    },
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
        user_info: UserIdentifierOption,
    ) -> Result<(WebAuthnRequestToken, RequestChallengeResponse)> {
        self.lock().await.start_authentication(user_info).await
    }

    async fn finish_authentication(
        &mut self,
        req: FinishAuthenticationRequest,
    ) -> Result<UserSessionToken> {
        self.lock().await.finish_authentication(req).await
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
#[test]
fn post_signup_request() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service
            .expect_start_signup()
            .once()
            .returning(|_| Ok(()));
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
        assert_eq!(response.status(), StatusCode::OK);
        assert!(response.headers().get(header::CONTENT_TYPE).is_none());
        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        assert!(body.is_empty());
    });
}

#[test]
fn post_signup_request_validation_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut auth_service = MockAuthenticationServiceInterface::new();
        auth_service.expect_start_signup().never();
        let router = create_auth_handler(Arc::new(Mutex::new(auth_service)));

        // メソッド不正
        let request = Request::builder()
            .method("GET")
            .uri("/signup/request")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({"email": "test@test.com"}).to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // URLスペルミス
        let request = Request::builder()
            .method("POST")
            .uri("/signup_/request")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({"email": "test@test.com"}).to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        // content-type不正
        let request = Request::builder()
            .method("POST")
            .uri("/signup/request")
            .header(header::CONTENT_TYPE, "plain/text")
            .body(Body::from(
                serde_json::json!({"email": "test@test.com"}).to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);

        // 空json
        let request = Request::builder()
            .method("POST")
            .uri("/signup/request")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::json!({}).to_string()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        // json形式不正
        let request = Request::builder()
            .method("POST")
            .uri("/signup/request")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({"email_address": "test@test.com"}).to_string(),
            ))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    });
}
