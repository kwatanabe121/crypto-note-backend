use assert_json_diff::assert_json_eq;
use chrono::Utc;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::repository::{
        tests::{SEED_TEST_USER_SQL, TestDb},
        toasty_passkey_repository::ToastyPasskeyRepository,
    },
    usecase::{
        error::{DbError, UsecaseError},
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

        let mut passkey_repository = ToastyPasskeyRepository::new(db);

        // パスキーの作成
        let start = Utc::now();
        let test_cred_data_json = serde_json::json!({"cred":{"cred_id":"nol4IbHwMfsudlfAp6u_YA","cred":{"type_":"ES256","key":{"EC_EC2":{"curve":"SECP256R1","x":"S_t8kbMPCWylgGA1EcVpmv2Gmg06a_tr4avBD6CAg48","y":"cdgh-NZv8CYpr7r8xYz1B3ta6NP6VXhC-58BjwG-kDg"}}},"counter":0,"transports":null,"user_verified":true,"backup_eligible":true,"backup_state":true,"registration_policy":"required","extensions":{"cred_protect":"Ignored","hmac_create_secret":"NotRequested","appid":"NotRequested","cred_props":{"Unsigned":{"rk":true}}},"attestation":{"data":"None","metadata":"None"},"attestation_format":"none"}});
        let test_cred_data = serde_json::from_str::<PasskeyCredData>(&test_cred_data_json.to_string()).unwrap();
        let passkey = passkey_repository
            .create_passkey(
                Uuid::try_from("00000000-0000-0000-0000-000000000001").unwrap(),
                b"enc_name".to_vec(),
                Uuid::try_from("00000000-0000-0000-0001-000000000000").unwrap(),
                test_cred_data.clone(),
            )
            .await.expect("failed to create passkey record");
        let end = Utc::now();

        // 比較
        assert_eq!(passkey.user_id, Uuid::try_from("00000000-0000-0000-0000-000000000001").unwrap());
        assert_eq!(passkey.encrypted_name, b"enc_name".to_vec());
        assert_eq!(passkey.name_encryption_user_master_key_id, Uuid::try_from("00000000-0000-0000-0001-000000000000").unwrap());
        assert_eq!(passkey.credential_id, test_cred_data.cred_id().to_vec());
        assert_json_eq!(serde_json::json!(&passkey.cred_data), test_cred_data_json);
        assert!(passkey.last_used_at.is_none());
        assert!(passkey.revoked_at.is_none());
        assert!(start < passkey.created_at);
        assert!(passkey.created_at < end);

        // パスキーの取得
        let passkey = passkey_repository.get_by_credential_id(test_cred_data.cred_id().to_vec()).await.unwrap();

        // 比較
        assert_eq!(passkey.user_id, Uuid::try_from("00000000-0000-0000-0000-000000000001").unwrap());
        assert_eq!(passkey.encrypted_name, b"enc_name".to_vec());
        assert_eq!(passkey.name_encryption_user_master_key_id, Uuid::try_from("00000000-0000-0000-0001-000000000000").unwrap());
        assert_eq!(passkey.credential_id, test_cred_data.cred_id().to_vec());
        assert_json_eq!(serde_json::json!(&passkey.cred_data), test_cred_data_json);
        assert!(passkey.last_used_at.is_none());
        assert!(passkey.revoked_at.is_none());
        assert!(start < passkey.created_at);
        assert!(passkey.created_at < end);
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
fn update_passkey_cred_data() {
    let runtime = tokio::runtime::Runtime::new().expect("failed to establish tokio runtime");
    runtime.block_on(async {
        // テスト用データベース作成
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        let db = test_db.toasty_db().await;

        let mut passkey_repository = ToastyPasskeyRepository::new(db);

        // パスキー作成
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
        let passkey = passkey_repository.get_by_credential_id(test_cred_data.cred_id().to_vec()).await.unwrap();

        // パスキー更新
        let start = Utc::now();
        let new_test_cred_data_json = serde_json::json!({"cred":{"cred_id":"nol4IbHwMfsudlfAp6u_YA","cred":{"type_":"ES256","key":{"EC_EC2":{"curve":"SECP256R1","x":"S_t8kbMPCWylgGA1EcVpmv2Gmg06a_tr4avBD6CAg48","y":"cdgh-NZv8CYpr7r8xYz1B3ta6NP6VXhC-58BjwG-kDg"}}},"counter":1,"transports":null,"user_verified":true,"backup_eligible":true,"backup_state":true,"registration_policy":"required","extensions":{"cred_protect":"Ignored","hmac_create_secret":"NotRequested","appid":"NotRequested","cred_props":{"Unsigned":{"rk":true}}},"attestation":{"data":"None","metadata":"None"},"attestation_format":"none"}});
        let new_test_cred_data = serde_json::from_str::<PasskeyCredData>(&new_test_cred_data_json.to_string()).unwrap();
        let _passkey = passkey_repository
            .update_credential(
                new_test_cred_data.clone(),
            )
            .await.expect("failed to create passkey record");
        let end = Utc::now();
        let new_passkey = passkey_repository.get_by_credential_id(test_cred_data.cred_id().to_vec()).await.unwrap();

        assert_json_eq!(serde_json::json!(&new_passkey.cred_data), new_test_cred_data);
        assert_eq!(new_passkey.id, passkey.id);
        assert_eq!(new_passkey.user_id, passkey.user_id);
        assert_eq!(new_passkey.encrypted_name, passkey.encrypted_name);
        assert_eq!(new_passkey.name_encryption_user_master_key_id, passkey.name_encryption_user_master_key_id);
        assert_eq!(new_passkey.created_at, passkey.created_at);
        assert_eq!(new_passkey.revoked_at, passkey.revoked_at);
        assert!(passkey.last_used_at.is_none() || passkey.last_used_at.is_some_and(|last_used_at| last_used_at < start));
        assert!(new_passkey.last_used_at.is_some_and(|last_used_at| start <= last_used_at && last_used_at <= end));
    });
}
