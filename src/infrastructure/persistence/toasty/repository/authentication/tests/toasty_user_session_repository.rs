use tokio::time::sleep;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::{
        repository::authentication::{
            tests::{SEED_TEST_PASSKEY_SQL, SEED_TEST_USER_SQL},
            toasty_user_session_repository::ToastyUserSessionRepository,
        },
        test_db::TestDb,
    },
    usecase::{
        error::{SessionError, UsecaseError},
        port::persistence::authentication::user_session_repository::{
            USER_SESSION_TOKEN_SIZE_IN_BYTE, UserSessionRepository,
        },
    },
    utility::rand::generate_random_bytes,
};

#[test]
fn issue_and_confirm_and_revoke_session() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_PASSKEY_SQL).await;

        let token = ToastyUserSessionRepository::new(test_db.toasty_db().await)
            .issue_session(
                Uuid::try_from("00000000-0000-0000-0002-000000000000").unwrap(),
                chrono::Duration::days(1),
            )
            .await
            .unwrap();

        // 有効であることを確認
        ToastyUserSessionRepository::new(test_db.toasty_db().await)
            .confirm_session(token.clone())
            .await
            .unwrap();

        // 存在しないトークンならエラー
        let nonexistent_token = generate_random_bytes(USER_SESSION_TOKEN_SIZE_IN_BYTE).unwrap();
        ToastyUserSessionRepository::new(test_db.toasty_db().await)
            .confirm_session(nonexistent_token)
            .await
            .unwrap_err();

        // セッション削除
        ToastyUserSessionRepository::new(test_db.toasty_db().await)
            .revoke_session(token.clone())
            .await
            .unwrap();

        // 無効であることを確認
        let is_revoked_error = ToastyUserSessionRepository::new(test_db.toasty_db().await)
            .confirm_session(token.clone())
            .await
            .is_err_and(|err| err == UsecaseError::Session(SessionError::Revoked));
        assert!(is_revoked_error);
    });
}

#[test]
fn expired_session_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_PASSKEY_SQL).await;

        // 1um有効なセッション
        let token = ToastyUserSessionRepository::new(test_db.toasty_db().await)
            .issue_session(
                Uuid::try_from("00000000-0000-0000-0002-000000000000").unwrap(),
                chrono::Duration::microseconds(1),
            )
            .await
            .unwrap();

        // 1us待ち
        sleep(tokio::time::Duration::from_micros(1)).await;

        let is_session_expired = ToastyUserSessionRepository::new(test_db.toasty_db().await)
            .confirm_session(token.clone())
            .await
            .is_err_and(|err| err == UsecaseError::Session(SessionError::Expired));
        assert!(is_session_expired);
    });
}
