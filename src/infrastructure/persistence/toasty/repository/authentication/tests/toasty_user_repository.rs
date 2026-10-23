use chrono::{DateTime, Utc};
use tokio_postgres::error::SqlState;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::{
        repository::authentication::{
            tests::{SEED_TEST_PASSKEY_SQL, SEED_TEST_USER_SQL},
            toasty_passkey_repository::ToastyPasskeyRepository,
            toasty_user_master_key_repository::ToastyUserMasterKeyRepository,
            toasty_user_repository::ToastyUserRepository,
        },
        test_db::{TestDb, pg_error_code_check},
    },
    usecase::{
        error::{DbError, UsecaseError},
        port::persistence::authentication::{
            passkey_repository::{PasskeyCredData, PasskeyRepository},
            user_master_key_repository::TransactionalUserMasterKeyRepository,
            user_repository::{TransactionalUserRepository, UserIdentifierOption, UserRepository},
        },
    },
};

#[test]
fn create_user() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        let db = test_db.toasty_db().await;

        let user_id = Uuid::now_v7();
        let user_master_key_id = Uuid::now_v7();
        let start = Utc::now();
        {
            let mut tx = db.transaction().await.unwrap();

            let test_cred_data_json = serde_json::json!({"cred":{"cred_id":"nol4IbHwMfsudlfAp6u_YA","cred":{"type_":"ES256","key":{"EC_EC2":{"curve":"SECP256R1","x":"S_t8kbMPCWylgGA1EcVpmv2Gmg06a_tr4avBD6CAg48","y":"cdgh-NZv8CYpr7r8xYz1B3ta6NP6VXhC-58BjwG-kDg"}}},"counter":0,"transports":null,"user_verified":true,"backup_eligible":true,"backup_state":true,"registration_policy":"required","extensions":{"cred_protect":"Ignored","hmac_create_secret":"NotRequested","appid":"NotRequested","cred_props":{"Unsigned":{"rk":true}}},"attestation":{"data":"None","metadata":"None"},"attestation_format":"none"}});
            let test_cred_data = serde_json::from_str::<PasskeyCredData>(&test_cred_data_json.to_string()).unwrap();
            let passkey = ToastyPasskeyRepository::new(&mut tx)
                .create_passkey(
                    user_id,
                    b"encrypted_name".to_vec(),
                    user_master_key_id,
                    test_cred_data,
                )
                .await
                .unwrap();

            let _user_master_key = ToastyUserMasterKeyRepository::new(&mut tx)
                .create_user_master_key(
                    user_master_key_id,
                    user_id,
                    passkey.id,
                    b"key_wrap".to_vec(),
                )
                .await
                .unwrap();

            let _user = ToastyUserRepository::new(&mut tx)
                .create_user(
                    user_id,
                    "test0@test.com".to_string(),
                    "test0".to_string(),
                    "test user 0".to_string(),
                    user_master_key_id,
                )
                .await
                .unwrap();

            tx.commit().await.unwrap();
        }
        let end = Utc::now();

        // 確認
        let row = test_db.query_one("SELECT * FROM \"users\" WHERE \"id\" = $1", &[&user_id]).await.unwrap();
        assert_eq!(row.get::<&str, Uuid>("id"), user_id);
        assert_eq!(row.get::<&str, &str>("email"), "test0@test.com");
        assert_eq!(row.get::<&str, &str>("name"), "test0");
        assert_eq!(row.get::<&str, &str>("display_name"), "test user 0");
        assert_eq!(row.get::<&str, Uuid>("current_user_master_key_id"), user_master_key_id);
        assert!(start <= row.get::<&str, DateTime<Utc>>("created_at"));
        assert!(row.get::<&str, DateTime<Utc>>("created_at") <= end);
        assert!(start <= row.get::<&str, DateTime<Utc>>("updated_at"));
        assert!(row.get::<&str, DateTime<Utc>>("updated_at") <= end);
    });
}

#[test]
fn check_users_foreign_key_constraint() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;

        // insert時のチェック
        let user_id = Uuid::now_v7();
        let user_master_key_id = Uuid::now_v7();
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();

            let _user = ToastyUserRepository::new(&mut tx)
                .create_user(
                    user_id,
                    "test0@test.com".to_string(),
                    "test0".to_string(),
                    "test user 0".to_string(),
                    user_master_key_id,
                )
                .await
                .unwrap();

            let is_fk_constraint_violated = tx
                .commit()
                .await
                .is_err_and(|e| pg_error_code_check(Some(&e), SqlState::FOREIGN_KEY_VIOLATION));
            assert!(is_fk_constraint_violated);
        }

        // update時のチェック
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();

            let _user = ToastyUserRepository::new(&mut tx)
                .update_user(
                    Uuid::try_from("00000000-0000-0000-0000-000000000000").unwrap(),
                    None,
                    None,
                    Some(Uuid::try_from("00000000-0000-0000-0001-111111111111").unwrap()),
                )
                .await
                .unwrap();

            let is_fk_constraint_violated = tx
                .commit()
                .await
                .is_err_and(|e| pg_error_code_check(Some(&e), SqlState::FOREIGN_KEY_VIOLATION));
            assert!(is_fk_constraint_violated);
        }
    });
}

#[test]
fn get_user_auth_data() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_PASSKEY_SQL).await;

        let user_auth_data = ToastyUserRepository::new(test_db.toasty_db().await)
            .get_user_auth_data(UserIdentifierOption::UserName("test2".to_string()))
            .await
            .unwrap();

        assert_eq!(
            user_auth_data.id,
            Uuid::try_from("00000000-0000-0000-0000-000000000002").unwrap()
        );
        assert_eq!(user_auth_data.email, "test2@test.com".to_string());
        assert_eq!(user_auth_data.name, "test2".to_string());
        assert_eq!(user_auth_data.display_name, "test2 user".to_string());

        let passkey = user_auth_data
            .passkeys
            .iter()
            .find(|passkey| {
                passkey.id == Uuid::try_from("00000000-0000-0000-0002-000000000020").unwrap()
            })
            .unwrap();
        assert_eq!(
            passkey.user_id,
            Uuid::try_from("00000000-0000-0000-0000-000000000002").unwrap()
        );
        assert_eq!(passkey.encrypted_name, [0u8, 0u8, 32u8].to_vec());
        assert_eq!(
            passkey.name_encryption_user_master_key_id,
            Uuid::try_from("00000000-0000-0000-0001-000000000002").unwrap()
        );
        assert_eq!(passkey.credential_id, [0u8, 0u8, 32u8].to_vec());

        let passkey = user_auth_data
            .passkeys
            .iter()
            .find(|passkey| {
                passkey.id == Uuid::try_from("00000000-0000-0000-0002-000000000021").unwrap()
            })
            .unwrap();
        assert_eq!(
            passkey.user_id,
            Uuid::try_from("00000000-0000-0000-0000-000000000002").unwrap()
        );
        assert_eq!(passkey.encrypted_name, [0u8, 0u8, 33u8].to_vec());
        assert_eq!(
            passkey.name_encryption_user_master_key_id,
            Uuid::try_from("00000000-0000-0000-0001-000000000002").unwrap()
        );
        assert_eq!(passkey.credential_id, [0u8, 0u8, 33u8].to_vec());
    });
}

#[test]
fn update_user() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_PASSKEY_SQL).await;

        // メールアドレスのみ変更
        let start = Utc::now();
        let _user = ToastyUserRepository::new(test_db.toasty_db().await)
            .update_user(
                Uuid::try_from("00000000-0000-0000-0000-000000000000").unwrap(),
                Some("test_mod@test.com".to_string()),
                None,
                None,
            )
            .await;
        let end = Utc::now();

        // 変更確認
        let row = test_db
            .query_one(
                "SELECT * FROM \"users\" WHERE \"id\" = $1",
                &[&Uuid::try_from("00000000-0000-0000-0000-000000000000").unwrap()],
            )
            .await
            .unwrap();
        assert_eq!(row.get::<&str, &str>("email"), "test_mod@test.com"); // 変更点
        assert_eq!(row.get::<&str, &str>("name"), "test0");
        assert_eq!(row.get::<&str, &str>("display_name"), "test0 user");
        assert_eq!(
            row.get::<&str, DateTime<Utc>>("created_at"),
            "2026-01-01T00:00:00.000000Z"
                .parse::<DateTime<Utc>>()
                .unwrap()
        );
        assert!(start <= row.get::<&str, DateTime<Utc>>("updated_at"));
        assert!(row.get::<&str, DateTime<Utc>>("updated_at") <= end);

        // 他のレコードには影響ないことを確認
        let row = test_db
            .query_one(
                "SELECT * FROM \"users\" WHERE \"id\" = $1",
                &[&Uuid::try_from("00000000-0000-0000-0000-000000000001").unwrap()],
            )
            .await
            .unwrap();
        assert_eq!(row.get::<&str, &str>("email"), "test1@test.com");

        // 表示名とマスターキーIDを変更
        let start = Utc::now();
        let _user = ToastyUserRepository::new(test_db.toasty_db().await)
            .update_user(
                Uuid::try_from("00000000-0000-0000-0000-000000000001").unwrap(),
                None,
                Some("test1 mod".to_string()),
                Some(Uuid::try_from("00000000-0000-0000-0001-000000000002").unwrap()),
            )
            .await;
        let end = Utc::now();

        // 変更確認
        let row = test_db
            .query_one(
                "SELECT * FROM \"users\" WHERE \"id\" = $1",
                &[&Uuid::try_from("00000000-0000-0000-0000-000000000001").unwrap()],
            )
            .await
            .unwrap();
        assert_eq!(row.get::<&str, &str>("email"), "test1@test.com");
        assert_eq!(row.get::<&str, &str>("name"), "test1");
        assert_eq!(row.get::<&str, &str>("display_name"), "test1 mod"); // 変更点
        assert_eq!(
            row.get::<&str, Uuid>("current_user_master_key_id"),
            Uuid::try_from("00000000-0000-0000-0001-000000000002").unwrap()
        ); // 変更点
        assert_eq!(
            row.get::<&str, DateTime<Utc>>("created_at"),
            "2026-02-01T00:00:00.000000Z"
                .parse::<DateTime<Utc>>()
                .unwrap()
        );
        assert!(start <= row.get::<&str, DateTime<Utc>>("updated_at"));
        assert!(row.get::<&str, DateTime<Utc>>("updated_at") <= end);

        // 他のレコードに影響ないことを確認
        let row = test_db
            .query_one(
                "SELECT * FROM \"users\" WHERE \"id\" = $1",
                &[&Uuid::try_from("00000000-0000-0000-0000-000000000000").unwrap()],
            )
            .await
            .unwrap();
        assert_eq!(row.get::<&str, &str>("display_name"), "test0 user");
        assert_eq!(
            row.get::<&str, Uuid>("current_user_master_key_id"),
            Uuid::try_from("00000000-0000-0000-0001-000000000000").unwrap()
        );
    });
}

#[test]
fn not_modified_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;

        let is_not_modified = ToastyUserRepository::new(test_db.toasty_db().await)
            .update_user(
                Uuid::try_from("00000000-0000-0000-0000-000000000000").unwrap(),
                None,
                None,
                None,
            )
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::NotModified));
        assert!(is_not_modified);
    });
}

#[test]
fn user_already_exists_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;

        // メールアドレス重複
        let is_email_available = ToastyUserRepository::new(test_db.toasty_db().await)
            .is_user_identifier_available(UserIdentifierOption::Email("test0@test.com".to_string()))
            .await
            .unwrap();
        assert!(!is_email_available);

        // 新規メールアドレス
        let is_email_available = ToastyUserRepository::new(test_db.toasty_db().await)
            .is_user_identifier_available(UserIdentifierOption::Email(
                "new_test0@test.com".to_string(),
            ))
            .await
            .unwrap();
        assert!(is_email_available);

        // ユーザ名重複
        let is_username_available = ToastyUserRepository::new(test_db.toasty_db().await)
            .is_user_identifier_available(UserIdentifierOption::UserName("test0".to_string()))
            .await
            .unwrap();
        assert!(!is_username_available);

        // 新規ユーザ名
        let is_username_available = ToastyUserRepository::new(test_db.toasty_db().await)
            .is_user_identifier_available(UserIdentifierOption::UserName("new_test0".to_string()))
            .await
            .unwrap();
        assert!(is_username_available);
    });
}
