use assert_json_diff::assert_json_eq;
use chrono::{DateTime, Utc};
use uuid::Uuid;
use webauthn_rs::prelude::AuthenticationResult;

use crate::{
    infrastructure::persistence::toasty::{
        repository::authentication::{
            tests::{SEED_TEST_PASSKEY_SQL, SEED_TEST_USER_SQL},
            toasty_passkey_repository::ToastyPasskeyRepository,
        },
        test_db::TestDb,
    },
    usecase::{
        error::{DbError, UsecaseError, VerificationError},
        port::persistence::authentication::passkey_repository::{
            PasskeyCredData, PasskeyRepository,
        },
    },
};

#[test]
fn create_and_get_passkey() {
    let runtime = tokio::runtime::Runtime::new().expect("failed to establish tokio runtime");
    runtime.block_on(async {
        // テスト用データベース作成
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        let db = test_db.toasty_db().await;

        let test_cred_data_json = serde_json::json!({"cred":{"cred_id":"nol4IbHwMfsudlfAp6u_YA","cred":{"type_":"ES256","key":{"EC_EC2":{"curve":"SECP256R1","x":"S_t8kbMPCWylgGA1EcVpmv2Gmg06a_tr4avBD6CAg48","y":"cdgh-NZv8CYpr7r8xYz1B3ta6NP6VXhC-58BjwG-kDg"}}},"counter":0,"transports":null,"user_verified":true,"backup_eligible":true,"backup_state":true,"registration_policy":"required","extensions":{"cred_protect":"Ignored","hmac_create_secret":"NotRequested","appid":"NotRequested","cred_props":{"Unsigned":{"rk":true}}},"attestation":{"data":"None","metadata":"None"},"attestation_format":"none"}});
        let test_cred_data = serde_json::from_str::<PasskeyCredData>(&test_cred_data_json.to_string()).unwrap();

        // パスキーの作成
        let start = Utc::now();
        let passkey = {
            let mut passkey_repository = ToastyPasskeyRepository::new(db);
            let _passkey = passkey_repository
                .create_passkey(
                    Uuid::try_from("00000000-0000-0000-0000-000000000001").unwrap(),
                    b"enc_name".to_vec(),
                    Uuid::try_from("00000000-0000-0000-0001-000000000000").unwrap(),
                    test_cred_data.clone(),
                )
                .await.expect("failed to create passkey record");

            eprintln!("{:?}", _passkey.credential_id);
            eprintln!("{:?}", test_cred_data.cred_id().to_vec());

            // パスキーの取得
            let passkey = passkey_repository.get_active_by_credential_id_and_user_id(test_cred_data.cred_id().to_vec(), Uuid::try_from("00000000-0000-0000-0000-000000000001").unwrap()).await.unwrap();
            passkey
        };
        let end = Utc::now();

        // 比較
        let passkey_row = test_db.query_one("SELECT * FROM \"passkeys\" WHERE credential_id = $1::bytea;", &[&test_cred_data.cred_id().to_vec()]).await.unwrap();
        assert_eq!(passkey_row.get::<&str, Uuid>("user_id"), Uuid::try_from("00000000-0000-0000-0000-000000000001").unwrap());
        assert_eq!(passkey_row.get::<&str, Vec<u8>>("encrypted_name"), b"enc_name".to_vec());
        assert_eq!(passkey_row.get::<&str, Uuid>("name_encryption_user_master_key_id"), Uuid::try_from("00000000-0000-0000-0001-000000000000").unwrap());
        assert_eq!(passkey_row.get::<&str, Vec<u8>>("credential_id"), test_cred_data.cred_id().to_vec());
        assert_json_eq!(serde_json::from_str::<serde_json::Value>(passkey_row.get::<&str, &str>("cred_data")).unwrap(), test_cred_data_json);
        assert!(passkey_row.get::<&str, Option<DateTime<Utc>>>("last_used_at").is_none());
        assert!(passkey_row.get::<&str, Option<DateTime<Utc>>>("revoked_at").is_none());
        assert!(start < passkey_row.get::<&str, DateTime<Utc>>("created_at"));
        assert!(passkey_row.get::<&str, DateTime<Utc>>("created_at") < end);

        // 比較
        assert_eq!(passkey.user_id, passkey_row.get::<&str, Uuid>("user_id"));
        assert_eq!(passkey.encrypted_name, passkey_row.get::<&str, Vec<u8>>("encrypted_name"));
        assert_eq!(passkey.name_encryption_user_master_key_id, passkey_row.get::<&str, Uuid>("name_encryption_user_master_key_id"));
        assert_eq!(passkey.credential_id, passkey_row.get::<&str, Vec<u8>>("credential_id"));
        assert_json_eq!(serde_json::json!(&passkey.cred_data), test_cred_data_json);
        assert!(passkey.last_used_at.is_none());
        assert!(passkey.revoked_at.is_none());
        assert_eq!(passkey.created_at, passkey_row.get::<&str, DateTime<Utc>>("created_at"));
    });
}

#[test]
fn check_passkeys_forign_key_constraint() {
    let runtime = tokio::runtime::Runtime::new().expect("failed to establish tokio runtime");
    runtime.block_on(async {
        // テスト用データベース作成
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        let db = test_db.toasty_db().await;

        let mut passkey_repository = ToastyPasskeyRepository::new(db);

        // パスキー作成 (正常)
        let test_cred_data_json = serde_json::json!({"cred":{"cred_id":"nol4IbHwMfsudlfAp6u_YA","cred":{"type_":"ES256","key":{"EC_EC2":{"curve":"SECP256R1","x":"S_t8kbMPCWylgGA1EcVpmv2Gmg06a_tr4avBD6CAg48","y":"cdgh-NZv8CYpr7r8xYz1B3ta6NP6VXhC-58BjwG-kDg"}}},"counter":0,"transports":null,"user_verified":true,"backup_eligible":true,"backup_state":true,"registration_policy":"required","extensions":{"cred_protect":"Ignored","hmac_create_secret":"NotRequested","appid":"NotRequested","cred_props":{"Unsigned":{"rk":true}}},"attestation":{"data":"None","metadata":"None"},"attestation_format":"none"}});
        let test_cred_data = serde_json::from_str::<PasskeyCredData>(&test_cred_data_json.to_string()).unwrap();
        let _passkey = passkey_repository
            .create_passkey(
                Uuid::try_from("00000000-0000-0000-0000-000000000001").unwrap(),
                b"enc_name".to_vec(),
                Uuid::try_from("00000000-0000-0000-0001-000000000000").unwrap(),
                test_cred_data.clone(),
            )
            .await.expect("failed to create passkey record");

        // ユーザIDの外部キー制約違反
        let result = passkey_repository
            .create_passkey(
                Uuid::try_from("00000000-0000-0000-0000-000000000010").unwrap(), // 存在しないuser_id
                b"enc_name".to_vec(),
                Uuid::try_from("00000000-0000-0000-0001-000000000000").unwrap(),
                test_cred_data.clone(),
            )
            .await;
        assert!(result.is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed)) );

        // ユーザマスターキーIDの外部キー制約違反
        let result = passkey_repository
            .create_passkey(
                Uuid::try_from("00000000-0000-0000-0000-000000000001").unwrap(),
                b"enc_name".to_vec(),
                Uuid::try_from("00000000-0000-0000-0001-000000000100").unwrap(), // 存在しないuser_master_key_id
                test_cred_data.clone(),
            )
            .await;
        assert!(result.is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed)) );
    });
}

#[test]
fn get_active_by_credential_id_and_user_id_filtered_by_revoked_at() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_PASSKEY_SQL).await;

        let is_error = ToastyPasskeyRepository::new(test_db.toasty_db().await)
            .get_active_by_credential_id_and_user_id(
                [0, 0, 0x22].to_vec(),
                Uuid::try_from("00000000-0000-0000-0000-000000000002").unwrap(),
            )
            .await
            .is_err();
        assert!(is_error);
    });
}

#[test]
fn get_active_by_credential_id_and_user_id_passkey_not_found() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_PASSKEY_SQL).await;

        let is_passkey_not_found_error = ToastyPasskeyRepository::new(test_db.toasty_db().await)
            .get_active_by_credential_id_and_user_id(
                [0, 0, 0x21].to_vec(),
                Uuid::try_from("00000000-0000-0000-0000-000000000000").unwrap(),
            )
            .await
            .is_err_and(|err| {
                err == UsecaseError::Verification(VerificationError::PasskeyNotFound)
            });
        assert!(is_passkey_not_found_error);
    });
}

#[test]
fn update_passkey_cred_data() {
    let runtime = tokio::runtime::Runtime::new().expect("failed to establish tokio runtime");
    runtime.block_on(async {
        // テスト用データベース作成
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;

        // パスキー作成
        let test_cred_data_json = serde_json::json!({"cred":{"cred_id":"nol4IbHwMfsudlfAp6u_YA","cred":{"type_":"ES256","key":{"EC_EC2":{"curve":"SECP256R1","x":"S_t8kbMPCWylgGA1EcVpmv2Gmg06a_tr4avBD6CAg48","y":"cdgh-NZv8CYpr7r8xYz1B3ta6NP6VXhC-58BjwG-kDg"}}},"counter":0,"transports":null,"user_verified":true,"backup_eligible":true,"backup_state":true,"registration_policy":"required","extensions":{"cred_protect":"Ignored","hmac_create_secret":"NotRequested","appid":"NotRequested","cred_props":{"Unsigned":{"rk":true}}},"attestation":{"data":"None","metadata":"None"},"attestation_format":"none"}});
        let test_cred_data = serde_json::from_str::<PasskeyCredData>(&test_cred_data_json.to_string()).unwrap();
        {
                let mut passkey_repository = ToastyPasskeyRepository::new(test_db.toasty_db().await);
                let _passkey = passkey_repository
                    .create_passkey(
                        Uuid::try_from("00000000-0000-0000-0000-000000000001").unwrap(),
                        b"enc_name".to_vec(),
                        Uuid::try_from("00000000-0000-0000-0001-000000000000").unwrap(),
                        test_cred_data.clone(),
                    )
                    .await.expect("failed to create passkey record");
        }
        let old_passkey = test_db.query_one("SELECT * FROM \"passkeys\" WHERE credential_id = $1::bytea;", &[&test_cred_data.cred_id().to_vec()]).await.unwrap();


        // パスキー更新
        let new_test_cred_data_json = serde_json::json!({"cred":{"cred_id":"nol4IbHwMfsudlfAp6u_YA","cred":{"type_":"ES256","key":{"EC_EC2":{"curve":"SECP256R1","x":"S_t8kbMPCWylgGA1EcVpmv2Gmg06a_tr4avBD6CAg48","y":"cdgh-NZv8CYpr7r8xYz1B3ta6NP6VXhC-58BjwG-kDg"}}},"counter":1,"transports":null,"user_verified":true,"backup_eligible":true,"backup_state":true,"registration_policy":"required","extensions":{"cred_protect":"Ignored","hmac_create_secret":"NotRequested","appid":"NotRequested","cred_props":{"Unsigned":{"rk":true}}},"attestation":{"data":"None","metadata":"None"},"attestation_format":"none"}});
        let new_test_cred_data = serde_json::from_str::<PasskeyCredData>(&new_test_cred_data_json.to_string()).unwrap();
        {
            let test_authentication_result =
                serde_json::from_value::<AuthenticationResult>(serde_json::json!({
                    "cred_id": new_test_cred_data.cred_id(),
                    "needs_update": true,
                    "user_verified": true,
                    "backup_state": false,
                    "backup_eligible": false,
                    "counter": 1,
                    "extensions": {}
                }))
                .unwrap();
            let mut passkey_repository = ToastyPasskeyRepository::new(test_db.toasty_db().await);
            let _passkey = passkey_repository
                .update_credential(
                    &test_authentication_result,
                )
                .await.expect("failed to create passkey record");
        }

        // 結果確認
        let new_passkey = test_db.query_one("SELECT * FROM \"passkeys\" WHERE credential_id = $1::bytea;", &[&test_cred_data.cred_id().to_vec()]).await.unwrap();
        assert_eq!(old_passkey.get::<&str, Uuid>("user_id"), new_passkey.get::<&str, Uuid>("user_id"));
        assert_eq!(old_passkey.get::<&str, Vec<u8>>("encrypted_name"), new_passkey.get::<&str, Vec<u8>>("encrypted_name"));
        assert_eq!(old_passkey.get::<&str, Uuid>("name_encryption_user_master_key_id"), new_passkey.get::<&str, Uuid>("name_encryption_user_master_key_id"));
        assert_eq!(old_passkey.get::<&str, Vec<u8>>("credential_id"), new_passkey.get::<&str, Vec<u8>>("credential_id"));
        assert!(serde_json::from_str::<serde_json::Value>(old_passkey.get::<&str, &str>("cred_data")).unwrap() != serde_json::from_str::<serde_json::Value>(new_passkey.get::<&str, &str>("cred_data")).unwrap());

        assert_eq!(old_passkey.get::<&str, DateTime<Utc>>("created_at"), new_passkey.get::<&str, DateTime<Utc>>("created_at"));
        assert!(new_passkey.get::<&str, Option<DateTime<Utc>>>("last_used_at").is_some());
        assert_eq!(old_passkey.get::<&str, Option<DateTime<Utc>>>("revoked_at"), new_passkey.get::<&str, Option<DateTime<Utc>>>("revoked_at"));
    });
}
