use chrono::{DateTime, Utc};
use tokio_postgres::error::SqlState;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::{
        repository::authentication::{
            tests::{SEED_TEST_PASSKEY_SQL, SEED_TEST_USER_SQL},
            toasty_user_master_key_repository::ToastyUserMasterKeyRepository,
        },
        test_db::{TestDb, pg_error_code_check},
    },
    usecase::port::persistence::authentication::user_master_key_repository::TransactionalUserMasterKeyRepository,
};

#[test]
fn create_user_master_key() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_PASSKEY_SQL).await;

        let db = test_db.toasty_db().await;

        let start = Utc::now();
        {
            let mut tx = db.transaction().await.unwrap();
            let mut user_master_key_repository = ToastyUserMasterKeyRepository::new(&mut tx);

            // 作成
            let (_user_master_key, _user_master_key_wrap) = user_master_key_repository
                .create_user_master_key(
                    Uuid::try_from("00000000-0000-0000-0001-000000000021").unwrap(),
                    Uuid::try_from("00000000-0000-0000-0000-000000000002").unwrap(),
                    Uuid::try_from("00000000-0000-0000-0002-000000000020").unwrap(),
                    b"key_wrap".to_vec(),
                )
                .await
                .unwrap();

            tx.commit().await.unwrap();
        }
        let end = Utc::now();

        let user_master_key = test_db
            .query_one("SELECT * FROM \"user_master_keys\" WHERE id = '00000000-0000-0000-0001-000000000021';", &[])
            .await
            .unwrap();
        assert_eq!(
            user_master_key.get::<&str, Uuid>("id"),
            Uuid::try_from("00000000-0000-0000-0001-000000000021").unwrap()
        );
        assert_eq!(
            user_master_key.get::<&str, Uuid>("user_id"),
            Uuid::try_from("00000000-0000-0000-0000-000000000002").unwrap()
        );
        assert!(
            start
                <= user_master_key
                    .get::<&str, DateTime<Utc>>("created_at")
        );
        assert!(
            user_master_key
                .get::<&str, DateTime<Utc>>("created_at")
                <= end
        );

        let user_master_key_wrap = test_db
            .query_one("SELECT * FROM \"user_master_key_wraps\"", &[])
            .await
            .unwrap();
        assert_eq!(
            user_master_key_wrap.get::<&str, Uuid>("user_master_key_id"),
            user_master_key.get::<&str, Uuid>("id")
        );
        assert_eq!(
            user_master_key_wrap.get::<&str, Uuid>("wrapper_passkey_id"),
            Uuid::try_from("00000000-0000-0000-0002-000000000020").unwrap()
        );
        assert_eq!(
            user_master_key_wrap.get::<&str, Vec<u8>>("key_wrap"),
            b"key_wrap".to_vec()
        );
        assert!(
            start
                <= user_master_key_wrap
                    .get::<&str, DateTime<Utc>>("created_at")
        );
        assert!(
            user_master_key_wrap
                .get::<&str, DateTime<Utc>>("created_at")
                <= end
        );
        assert!(
            user_master_key_wrap
                .get::<&str, Option<DateTime<Utc>>>("revoked_at")
                .is_none()
        );
    });
}

#[test]
fn check_user_master_key_foreign_key_constraint() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_PASSKEY_SQL).await;

        let db = test_db.toasty_db().await;

        // user_id
        {
            let mut tx = db.transaction().await.unwrap();
            let mut user_master_key_repository = ToastyUserMasterKeyRepository::new(&mut tx);

            // 作成
            user_master_key_repository
                .create_user_master_key(
                    Uuid::try_from("00000000-0000-0000-0001-000000000021").unwrap(),
                    Uuid::try_from("00000000-0000-0000-0000-0000000000a2").unwrap(), // 存在しないuser_id
                    Uuid::try_from("00000000-0000-0000-0002-000000000020").unwrap(),
                    b"key_wrap".to_vec(),
                )
                .await
                .unwrap(); // 遅延設定のためここはエラーなし

            let is_fk_constraint_violated = tx
                .commit()
                .await
                .is_err_and(|e| pg_error_code_check(Some(&e), SqlState::FOREIGN_KEY_VIOLATION));
            assert!(is_fk_constraint_violated);
        }

        // passkey_id
        {
            let mut tx = db.transaction().await.unwrap();
            let mut user_master_key_repository = ToastyUserMasterKeyRepository::new(&mut tx);

            // 作成
            user_master_key_repository
                .create_user_master_key(
                    Uuid::try_from("00000000-0000-0000-0001-000000000021").unwrap(),
                    Uuid::try_from("00000000-0000-0000-0000-000000000002").unwrap(),
                    Uuid::try_from("00000000-0000-0000-0002-000000000a20").unwrap(), // 存在しないpasskey_id
                    b"key_wrap".to_vec(),
                )
                .await
                .unwrap(); // 遅延設定のためここはエラーなし

            let is_fk_constraint_violated = tx
                .commit()
                .await
                .is_err_and(|e| pg_error_code_check(Some(&e), SqlState::FOREIGN_KEY_VIOLATION));
            assert!(is_fk_constraint_violated);
        }
    });
}
