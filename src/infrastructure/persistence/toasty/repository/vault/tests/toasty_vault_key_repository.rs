use std::str::FromStr;

use chrono::{DateTime, Utc};
use ed25519_dalek::{Signer, SigningKey};
use tokio_postgres::error::SqlState;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::{
        repository::{
            authentication::tests::SEED_TEST_USER_SQL,
            vault::{
                tests::SEED_TEST_VAULT_SQL, toasty_vault_key_repository::ToastyVaultKeyRepository,
            },
        },
        test_db::{TestDb, pg_error_code_check},
    },
    usecase::{
        error::{DbError, UsecaseError},
        port::persistence::vault::vault_key_repository::{
            TransactionalVaultKeyRepository, VaultKeyRepository,
        },
    },
    utility::rand::generate_random_bytes,
};

#[test]
fn create_vault_key() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        let start = Utc::now();
        let vault_key_id: Uuid;
        let vault_key_wrap_id: Uuid;
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultKeyRepository::new(&mut tx);

            let (vault_key, vault_key_wrap) = repository
                .create_vault_key(
                    Uuid::from_str("11111111-0000-0000-0000-000000000000").unwrap(),
                    b"vault_name".to_vec(),
                    b"sign_key_seed_wrap".to_vec(),
                    b"sign_public_key".to_vec(),
                    Uuid::from_str("00000000-0000-0000-0001-000000000000").unwrap(),
                    b"key_wrap".to_vec(),
                )
                .await
                .unwrap();
            vault_key_id = vault_key.id;
            vault_key_wrap_id = vault_key_wrap.id;

            tx.commit().await.unwrap();
        }
        let end = Utc::now();

        let vault_key = test_db
            .query_one(
                "SELECT * FROM \"vault_keys\" WHERE id = $1",
                &[&vault_key_id],
            )
            .await
            .unwrap();
        assert_eq!(vault_key.get::<&str, Uuid>("id"), vault_key_id);
        assert_eq!(
            vault_key.get::<&str, Uuid>("vault_id"),
            Uuid::from_str("11111111-0000-0000-0000-000000000000").unwrap()
        );
        assert_eq!(
            vault_key.get::<&str, Vec<u8>>("vault_name"),
            b"vault_name".to_vec()
        );
        assert_eq!(
            vault_key.get::<&str, Vec<u8>>("sign_key_seed_wrap"),
            b"sign_key_seed_wrap".to_vec()
        );
        assert_eq!(
            vault_key.get::<&str, Vec<u8>>("sign_public_key"),
            b"sign_public_key".to_vec()
        );
        assert!(start <= vault_key.get::<&str, DateTime<Utc>>("created_at"));
        assert!(vault_key.get::<&str, DateTime<Utc>>("created_at") <= end);

        let vault_key_wrap = test_db
            .query_one(
                "SELECT * FROM \"vault_key_wraps\" WHERE id = $1",
                &[&vault_key_wrap_id],
            )
            .await
            .unwrap();
        assert_eq!(vault_key_wrap.get::<&str, Uuid>("id"), vault_key_wrap_id);
        assert_eq!(
            vault_key_wrap.get::<&str, Uuid>("vault_key_id"),
            vault_key_id
        );
        assert_eq!(
            vault_key_wrap.get::<&str, Option<Uuid>>("wrapper_user_master_key_id"),
            Some(Uuid::from_str("00000000-0000-0000-0001-000000000000").unwrap())
        );
        assert_eq!(
            vault_key_wrap.get::<&str, Vec<u8>>("key_wrap"),
            b"key_wrap".to_vec()
        );
        assert!(start <= vault_key_wrap.get::<&str, DateTime<Utc>>("created_at"));
        assert!(vault_key_wrap.get::<&str, DateTime<Utc>>("created_at") <= end);
    });
}

#[test]
fn check_vault_key_foreign_key_constraint() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        // vault_id
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultKeyRepository::new(&mut tx);

            let (_vault_key, _vault_key_wrap) = repository
                .create_vault_key(
                    Uuid::from_str("11111111-0000-0000-0000-0000000000aa").unwrap(),
                    b"vault_name".to_vec(),
                    b"sign_key_seed_wrap".to_vec(),
                    b"sign_public_key".to_vec(),
                    Uuid::from_str("00000000-0000-0000-0001-000000000000").unwrap(),
                    b"key_wrap".to_vec(),
                )
                .await
                .unwrap();

            let is_fk_constraint_violated = tx
                .commit()
                .await
                .is_err_and(|err| pg_error_code_check(Some(&err), SqlState::FOREIGN_KEY_VIOLATION));
            assert!(is_fk_constraint_violated);
        }

        // user_master_key_id
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultKeyRepository::new(&mut tx);

            let is_query_failed = repository
                .create_vault_key(
                    Uuid::from_str("11111111-0000-0000-0000-000000000000").unwrap(),
                    b"vault_name".to_vec(),
                    b"sign_key_seed_wrap".to_vec(),
                    b"sign_public_key".to_vec(),
                    Uuid::from_str("00000000-0000-0000-0001-0000000000aa").unwrap(),
                    b"key_wrap".to_vec(),
                )
                .await
                .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));

            assert!(is_query_failed);
        }
    });
}

#[test]
fn verify_sign() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        let seed: [u8; 32] = generate_random_bytes(32).unwrap().try_into().unwrap();
        let signing_key = SigningKey::from_bytes(&seed);
        let message = b"message for validation test";
        let sign = signing_key.sign(message);

        let vault_key = {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultKeyRepository::new(&mut tx);

            let (vault_key, _vault_key_wrap) = repository
                .create_vault_key(
                    Uuid::from_str("11111111-0000-0000-0000-000000000000").unwrap(),
                    b"vault_name".to_vec(),
                    b"sign_key_seed_wrap".to_vec(),
                    signing_key.verifying_key().to_bytes().to_vec(),
                    Uuid::from_str("00000000-0000-0000-0001-000000000000").unwrap(),
                    b"key_wrap".to_vec(),
                )
                .await
                .unwrap();

            tx.commit().await.unwrap();

            vault_key
        };

        let mut repository = ToastyVaultKeyRepository::new(test_db.toasty_db().await);
        repository
            .verify_sign(vault_key.id, message.to_vec(), &sign.to_bytes())
            .await
            .unwrap();
    });
}

#[test]
fn verify_sign_err() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        let seed: [u8; 32] = generate_random_bytes(32).unwrap().try_into().unwrap();
        let signing_key = SigningKey::from_bytes(&seed);
        let message = b"message for validation test";
        let sign: [u8; 64] = generate_random_bytes(64).unwrap().try_into().unwrap();

        let vault_key = {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultKeyRepository::new(&mut tx);

            let (vault_key, _vault_key_wrap) = repository
                .create_vault_key(
                    Uuid::from_str("11111111-0000-0000-0000-000000000000").unwrap(),
                    b"vault_name".to_vec(),
                    b"sign_key_seed_wrap".to_vec(),
                    signing_key.verifying_key().to_bytes().to_vec(),
                    Uuid::from_str("00000000-0000-0000-0001-000000000000").unwrap(),
                    b"key_wrap".to_vec(),
                )
                .await
                .unwrap();

            tx.commit().await.unwrap();

            vault_key
        };

        let mut repository = ToastyVaultKeyRepository::new(test_db.toasty_db().await);
        repository
            .verify_sign(vault_key.id, message.to_vec(), &sign)
            .await
            .unwrap_err();
    });
}
