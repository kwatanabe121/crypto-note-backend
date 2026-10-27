use std::sync::Arc;

use tokio::sync::Mutex;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::{
        s3_client_service::MockS3ClientServiceInterface,
        toasty::{
            repository::authentication::tests::SEED_TEST_USER_SQL, test_db::TestDb,
            toasty_transaction_runner::ToastyTransactionRunner,
        },
    },
    usecase::{
        error::UsecaseError,
        port::persistence::{
            authentication::{
                passkey_repository::{PasskeyCredData, PasskeyRepository},
                user_master_key_repository::TransactionalUserMasterKeyRepository,
                user_repository::{TransactionalUserRepository, UserRepository},
            },
            repository_interface::{
                HasPasskeyRepository, HasTransactionalUserMasterKeyRepository,
                HasTransactionalUserRepository, HasUserRepository,
            },
            transaction_runner::TransactionRunner,
        },
    },
};

#[test]
fn transaction_positive_test() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        let db = test_db.toasty_db().await.clone();
        let mut transaction = ToastyTransactionRunner::new(
            db,
            Arc::new(Mutex::new(MockS3ClientServiceInterface::new())),
        );

        let user_id = Uuid::now_v7();
        let user_master_key_id = Uuid::now_v7();
        transaction
            .run(|repository| {
                Box::pin(async {
                    // ユーザ追加のシナリオ
                    let test_cred_data_json = serde_json::json!({
                        "cred": {
                            "cred_id": "nol4IbHwMfsudlfAp6u_YA",
                            "cred": {
                                "type_": "ES256",
                                "key": {
                                    "EC_EC2": {
                                        "curve": "SECP256R1",
                                        "x": "S_t8kbMPCWylgGA1EcVpmv2Gmg06a_tr4avBD6CAg48",
                                        "y": "cdgh-NZv8CYpr7r8xYz1B3ta6NP6VXhC-58BjwG-kDg"
                                    }
                                }
                            },
                            "counter": 0,
                            "transports": null,
                            "user_verified": true,
                            "backup_eligible": true,
                            "backup_state": true,
                            "registration_policy": "required",
                            "extensions": {
                                "cred_protect": "Ignored",
                                "hmac_create_secret": "NotRequested",
                                "appid": "NotRequested",
                                "cred_props": {
                                    "Unsigned": {
                                        "rk":true
                                    }
                                }
                            },
                            "attestation": {
                                "data": "None",
                                "metadata": "None"
                            },
                            "attestation_format": "none"
                        }
                    });

                    let test_cred_data =
                        serde_json::from_str::<PasskeyCredData>(&test_cred_data_json.to_string())
                            .unwrap();
                    let passkey = repository
                        .passkey()
                        .create_passkey(
                            user_id,
                            b"encrypted_name".to_vec(),
                            user_master_key_id,
                            test_cred_data,
                        )
                        .await
                        .unwrap();

                    let _user_master_key = repository
                        .trn_user_master_key()
                        .create_user_master_key(
                            user_master_key_id,
                            user_id,
                            passkey.id,
                            b"key_wrap".to_vec(),
                        )
                        .await
                        .unwrap();

                    let _user = repository
                        .trn_user()
                        .create_user(
                            user_id,
                            "email".to_string(),
                            "name".to_string(),
                            "display_name".to_string(),
                            user_master_key_id,
                        )
                        .await
                        .unwrap();

                    Ok(())
                })
            })
            .await
            .unwrap();

        // 確認
        let row = test_db
            .query_one("SELECT * FROM \"users\" WHERE \"id\" = $1", &[&user_id])
            .await
            .unwrap();
        assert_eq!(row.get::<&str, Uuid>("id"), user_id);

        let row = test_db
            .query_one(
                "SELECT * FROM \"user_master_keys\" WHERE \"id\" = $1",
                &[&user_master_key_id],
            )
            .await
            .unwrap();
        assert_eq!(row.get::<&str, Uuid>("id"), user_master_key_id);
    });
}

#[test]
fn transaction_negative_test() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        let db = test_db.toasty_db().await.clone();
        let mut transaction = ToastyTransactionRunner::new(
            db,
            Arc::new(Mutex::new(MockS3ClientServiceInterface::new())),
        );

        // insertのチェック
        let user_id = Uuid::now_v7();
        let user_master_key_id = Uuid::now_v7();
        let is_err = transaction
            .run(|repository| {
                Box::pin(async {
                    repository
                        .trn_user()
                        .create_user(
                            user_id,
                            "email".to_string(),
                            "name".to_string(),
                            "display_name".to_string(),
                            user_master_key_id,
                        )
                        .await
                        .unwrap();

                    // エラーを返す
                    Err::<(), UsecaseError>(UsecaseError::InternalServerError)
                })
            })
            .await
            .is_err();
        assert!(is_err);

        // レコードが挿入されていないことの確認
        let row = test_db
            .query_opt("SELECT * FROM \"users\" WHERE \"id\" = $1", &[&user_id])
            .await
            .unwrap();
        assert!(row.is_none());

        // updateのチェック
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        let is_err = transaction
            .run(|repository| {
                Box::pin(async {
                    // ユーザを更新
                    repository
                        .user()
                        .update_user(
                            Uuid::try_from("00000000-0000-0000-0000-000000000000").unwrap(),
                            Some("email modified".to_string()),
                            None,
                            None,
                        )
                        .await
                        .unwrap();

                    // エラーを返す
                    Err::<(), UsecaseError>(UsecaseError::InternalServerError)
                })
            })
            .await
            .is_err();
        assert!(is_err);

        // updateされていないことの確認
        let row = test_db
            .query_opt(
                "SELECT * FROM \"users\" WHERE \"id\" = $1",
                &[&Uuid::try_from("00000000-0000-0000-0000-000000000000").unwrap()],
            )
            .await
            .unwrap()
            .unwrap();
        assert_eq!(row.get::<&str, &str>("email"), "test0@test.com");
    });
}
