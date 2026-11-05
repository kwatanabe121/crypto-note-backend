use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;
use uuid::Uuid;

use crate::{
    presentation::session::session_handler::create_session_handler,
    usecase::service::dto::user_session::SessionInfo, utility::base64::base64encode,
};

#[test]
fn get_session() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let router = create_session_handler();

        let session_info = SessionInfo {
            user_id: Uuid::now_v7(),
            passkey_id: Uuid::now_v7(),
            session_token_hash: b"session_token_hash".to_vec(),
            passkey_cred_id: b"passkey_cred_id".to_vec(),
        };
        let request = Request::builder()
            .method("GET")
            .uri("/")
            .extension(session_info.clone())
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        let body = to_bytes(response.into_body(), 1024 * 1024)
            .await
            .unwrap()
            .to_vec();
        let json = serde_json::from_slice::<serde_json::Value>(&body).unwrap();
        let session_info = serde_json::json!({
            "userId": session_info.user_id,
            "passkeyId": session_info.passkey_id,
            "passkeyCredId": base64encode(session_info.passkey_cred_id)
        });
        assert_eq!(json, session_info);
    });
}

#[test]
fn get_session_without_extension() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let router = create_session_handler();

        let request = Request::builder()
            .method("GET")
            .uri("/")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    });
}
