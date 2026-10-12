use std::thread::sleep;

use chrono::Utc;

use crate::{
    infrastructure::persistence::toasty::{
        repository::authentication::toasty_webauthn_request_repository::ToastyWebAuthnRequestRepository,
        test_db::TestDb,
    },
    usecase::{
        error::{RequestSessionError, UsecaseError},
        port::persistence::authentication::webauthn_request_repository::{
            WEBAUTHN_TOKEN_SIZE_IN_BYTE, WebAuthnRequestRepository,
        },
        segments::webauthn_request::{
            AUTHENTICATION_INITIAL_STATUS, AuthenticationStatus, WebAuthnRequestKindAndStatus,
        },
    },
    utility::rand::generate_random_bytes,
};

#[test]
fn create_get_update_request() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;

        // 作成
        let start = Utc::now();
        let token = generate_random_bytes(WEBAUTHN_TOKEN_SIZE_IN_BYTE).unwrap();
        let kind_status = AUTHENTICATION_INITIAL_STATUS;
        let state = b"test_state".to_vec();
        let valid_duration = chrono::Duration::hours(1);
        ToastyWebAuthnRequestRepository::new(test_db.toasty_db().await)
            .create_request(token.clone(), kind_status, state.clone(), valid_duration)
            .await
            .unwrap();
        let end = Utc::now();

        // 取得
        let request = ToastyWebAuthnRequestRepository::new(test_db.toasty_db().await)
            .get_by_token(token.clone())
            .await
            .unwrap();
        assert_eq!(request.token, token.clone());
        assert_eq!(request.kind_and_status, kind_status);
        assert_eq!(request.state, state);
        assert!(start <= request.created_at);
        assert!(request.created_at <= end);
        assert!(start <= request.updated_at);
        assert!(request.updated_at <= end);
        assert!(start + chrono::Duration::hours(1) <= request.expires_at);
        assert!(request.expires_at <= end + chrono::Duration::hours(1));

        // 更新
        let start = Utc::now();
        ToastyWebAuthnRequestRepository::new(test_db.toasty_db().await)
            .update_request(
                token.clone(),
                Some(WebAuthnRequestKindAndStatus::Authentication(
                    AuthenticationStatus::Completed,
                )),
                Some(b"state update".to_vec()),
            )
            .await
            .unwrap();
        let end = Utc::now();

        // 取得
        let updated_request = ToastyWebAuthnRequestRepository::new(test_db.toasty_db().await)
            .get_by_token(token.clone())
            .await
            .unwrap();
        assert_eq!(updated_request.token, request.token);
        assert_eq!(
            updated_request.kind_and_status,
            WebAuthnRequestKindAndStatus::Authentication(AuthenticationStatus::Completed,)
        );
        assert_eq!(updated_request.state, b"state update".to_vec());
        assert_eq!(updated_request.created_at, request.created_at);
        assert!(start <= updated_request.updated_at);
        assert!(updated_request.updated_at <= end);
        assert_eq!(updated_request.expires_at, request.expires_at);
    });
}

#[test]
fn check_expired_request() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;

        // 作成
        let token = generate_random_bytes(WEBAUTHN_TOKEN_SIZE_IN_BYTE).unwrap();
        let kind_status = AUTHENTICATION_INITIAL_STATUS;
        let state = b"test_state".to_vec();
        let valid_duration = chrono::Duration::microseconds(1);
        ToastyWebAuthnRequestRepository::new(test_db.toasty_db().await)
            .create_request(token.clone(), kind_status, state.clone(), valid_duration)
            .await
            .unwrap();

        // 期限切れ待ち
        sleep(tokio::time::Duration::from_micros(1));

        // 期限切れ確認
        let is_request_expired = ToastyWebAuthnRequestRepository::new(test_db.toasty_db().await)
            .get_valid_request_by_token(token)
            .await
            .is_err_and(|err| err == UsecaseError::RequestSession(RequestSessionError::Expired));
        assert!(is_request_expired);
    });
}
