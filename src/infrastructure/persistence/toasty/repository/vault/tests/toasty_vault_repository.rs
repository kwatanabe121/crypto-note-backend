use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::{
        repository::{
            authentication::tests::SEED_TEST_USER_SQL,
            vault::{
                tests::{
                    SEED_TEST_VAULT_SQL, TEST_VAULT_ID, assert_eq_vault_structure,
                    seed_vault_structure, test_vault_structure,
                },
                toasty_vault_repository::ToastyVaultRepository,
            },
        },
        test_db::TestDb,
    },
    usecase::{
        error::{ApplicationError, DbError, UsecaseError, ValidationError},
        port::persistence::vault::vault_repository::{
            TransactionalVaultRepository, VaultRepository,
        },
    },
};

#[test]
fn create_vault() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        let mut repository = ToastyVaultRepository::new(test_db.toasty_db().await);
        let start = Utc::now();
        let vault = repository
            .create_vault(
                Uuid::now_v7(),
                Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
                Uuid::try_parse("11111111-0000-0000-0001-000000000000").unwrap(),
            )
            .await
            .unwrap();
        let end = Utc::now();

        let vault_record = test_db
            .query_one("SELECT * FROM \"vaults\" WHERE \"id\" = $1", &[&vault.id])
            .await
            .unwrap();
        assert_eq!(vault_record.get::<&str, Uuid>("id"), vault.id);
        assert_eq!(
            vault_record.get::<&str, Uuid>("owner_user_id"),
            Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap()
        );
        assert_eq!(
            vault_record.get::<&str, Uuid>("current_vault_key_id"),
            Uuid::try_parse("11111111-0000-0000-0001-000000000000").unwrap()
        );
        assert!(start <= vault_record.get::<&str, DateTime<Utc>>("created_at"));
        assert!(vault_record.get::<&str, DateTime<Utc>>("created_at") <= end);
        assert!(start <= vault_record.get::<&str, DateTime<Utc>>("updated_at"));
        assert!(vault_record.get::<&str, DateTime<Utc>>("updated_at") <= end);
    });
}

#[test]
fn create_vault_foreign_key() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        let mut repository = ToastyVaultRepository::new(test_db.toasty_db().await);

        // owner_user_id
        let is_query_failed = repository
            .create_vault(
                Uuid::now_v7(),
                Uuid::try_parse("00000000-0000-0000-0000-0000000000aa").unwrap(),
                Uuid::try_parse("11111111-0000-0000-0001-000000000000").unwrap(),
            )
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);

        // current_vault_key_id
        let is_query_failed = repository
            .create_vault(
                Uuid::now_v7(),
                Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
                Uuid::try_parse("11111111-0000-0000-0001-0000000000aa").unwrap(),
            )
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn update_vault() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        // owner_user_id
        let start = Utc::now();
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultRepository::new(&mut tx);
            repository
                .update_vault(
                    Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                    Some(Uuid::try_parse("00000000-0000-0000-0000-000000000001").unwrap()),
                    None,
                )
                .await
                .unwrap();
            tx.commit().await.unwrap();
        }
        let end = Utc::now();

        let vault_record = test_db
            .query_one(
                "SELECT * FROM \"vaults\" WHERE id = $1",
                &[&Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap()],
            )
            .await
            .unwrap();
        assert_eq!(
            vault_record.get::<&str, Uuid>("id"),
            Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap()
        );
        assert_eq!(
            vault_record.get::<&str, Uuid>("owner_user_id"),
            Uuid::try_parse("00000000-0000-0000-0000-000000000001").unwrap()
        );
        assert_eq!(
            vault_record.get::<&str, Uuid>("current_vault_key_id"),
            Uuid::try_parse("11111111-0000-0000-0001-000000000000").unwrap()
        );
        assert_eq!(
            vault_record.get::<&str, DateTime<Utc>>("created_at"),
            "2026-01-01T00:00:00.000000Z"
                .parse::<DateTime<Utc>>()
                .unwrap()
        );
        assert!(start <= vault_record.get::<&str, DateTime<Utc>>("updated_at"));
        assert!(vault_record.get::<&str, DateTime<Utc>>("updated_at") <= end);

        // current_vault_key_id
        let start = Utc::now();
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultRepository::new(&mut tx);
            repository
                .update_vault(
                    Uuid::try_parse("11111111-0000-0000-0000-000000000001").unwrap(),
                    None,
                    Some(Uuid::try_parse("11111111-0000-0000-0001-000000000010").unwrap()),
                )
                .await
                .unwrap();
            tx.commit().await.unwrap();
        }
        let end = Utc::now();

        let vault_record = test_db
            .query_one(
                "SELECT * FROM \"vaults\" WHERE id = $1",
                &[&Uuid::try_parse("11111111-0000-0000-0000-000000000001").unwrap()],
            )
            .await
            .unwrap();
        assert_eq!(
            vault_record.get::<&str, Uuid>("id"),
            Uuid::try_parse("11111111-0000-0000-0000-000000000001").unwrap()
        );
        assert_eq!(
            vault_record.get::<&str, Uuid>("owner_user_id"),
            Uuid::try_parse("00000000-0000-0000-0000-000000000001").unwrap()
        );
        assert_eq!(
            vault_record.get::<&str, Uuid>("current_vault_key_id"),
            Uuid::try_parse("11111111-0000-0000-0001-000000000010").unwrap()
        );
        assert_eq!(
            vault_record.get::<&str, DateTime<Utc>>("created_at"),
            "2026-01-01T00:00:00.000000Z"
                .parse::<DateTime<Utc>>()
                .unwrap()
        );
        assert!(start <= vault_record.get::<&str, DateTime<Utc>>("updated_at"));
        assert!(vault_record.get::<&str, DateTime<Utc>>("updated_at") <= end);

        // both owner_user_id & current_vault_key_id
        let start = Utc::now();
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultRepository::new(&mut tx);
            repository
                .update_vault(
                    Uuid::try_parse("11111111-0000-0000-0000-000000000001").unwrap(),
                    Some(Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap()),
                    Some(Uuid::try_parse("11111111-0000-0000-0001-000000000011").unwrap()),
                )
                .await
                .unwrap();
            tx.commit().await.unwrap();
        }
        let end = Utc::now();

        let vault_record = test_db
            .query_one(
                "SELECT * FROM \"vaults\" WHERE id = $1",
                &[&Uuid::try_parse("11111111-0000-0000-0000-000000000001").unwrap()],
            )
            .await
            .unwrap();
        assert_eq!(
            vault_record.get::<&str, Uuid>("id"),
            Uuid::try_parse("11111111-0000-0000-0000-000000000001").unwrap()
        );
        assert_eq!(
            vault_record.get::<&str, Uuid>("owner_user_id"),
            Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap()
        );
        assert_eq!(
            vault_record.get::<&str, Uuid>("current_vault_key_id"),
            Uuid::try_parse("11111111-0000-0000-0001-000000000011").unwrap()
        );
        assert_eq!(
            vault_record.get::<&str, DateTime<Utc>>("created_at"),
            "2026-01-01T00:00:00.000000Z"
                .parse::<DateTime<Utc>>()
                .unwrap()
        );
        assert!(start <= vault_record.get::<&str, DateTime<Utc>>("updated_at"));
        assert!(vault_record.get::<&str, DateTime<Utc>>("updated_at") <= end);
    });
}

#[test]
fn update_vault_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultRepository::new(&mut tx);
            let is_nothing_to_update_error = repository
                .update_vault(
                    Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                    None,
                    None,
                )
                .await
                .is_err_and(|err| {
                    err == UsecaseError::Validation(ValidationError::NothingToUpdate)
                });
            assert!(is_nothing_to_update_error);
        }
    });
}

#[test]
fn update_vault_foreign_key_constraint() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        // owner_user_id
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultRepository::new(&mut tx);
            let is_query_failed = repository
                .update_vault(
                    Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                    Some(Uuid::try_parse("00000000-0000-0000-0000-0000000000aa").unwrap()), // error
                    Some(Uuid::try_parse("11111111-0000-0000-0001-000000000011").unwrap()),
                )
                .await
                .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
            assert!(is_query_failed);
            tx.rollback().await.unwrap();
        }

        // current_vault_key_id
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultRepository::new(&mut tx);
            repository
                .update_vault(
                    Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                    Some(Uuid::try_parse("00000000-0000-0000-0000-000000000001").unwrap()),
                    Some(Uuid::try_parse("11111111-0000-0000-0001-0000000000aa").unwrap()), // error
                )
                .await
                .unwrap();
            let is_commit_error = tx.commit().await.is_err();
            assert!(is_commit_error);
        }
    });
}

#[test]
fn update_vault_not_found() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;

        let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
        let mut repository = ToastyVaultRepository::new(&mut tx);
        let is_query_failed = repository
            .update_vault(
                Uuid::try_parse("11111111-0000-0000-0000-0000000000aa").unwrap(), // error
                Some(Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap()),
                Some(Uuid::try_parse("11111111-0000-0000-0001-000000000000").unwrap()),
            )
            .await
            .is_err_and(|err| {
                eprintln!("{err:?}");
                err == UsecaseError::Db(DbError::QueryFailed)
            });
        assert!(is_query_failed);
    });
}

#[test]
fn delete_vault() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultRepository::new(&mut tx);
            repository
                .delete_vault(Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap())
                .await
                .unwrap();
            tx.commit().await.unwrap();
        }

        let vault_record = test_db
            .query_opt(
                "SELECT * FROM \"vaults\" WHERE id = $1",
                &[&Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap()],
            )
            .await
            .unwrap();
        assert!(vault_record.is_none());
    });
}

#[test]
fn delete_vault_not_found() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;

        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultRepository::new(&mut tx);
            let is_query_failed = repository
                .delete_vault(Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap())
                .await
                .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
            assert!(is_query_failed);
        }
    });
}

#[test]
fn delete_vault_node_remain() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyVaultRepository::new(&mut tx);
            let is_inconsistent_data = repository
                .delete_vault(Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap())
                .await
                .is_err_and(|err| {
                    err == UsecaseError::Application(ApplicationError::InconsistentData)
                });
            assert!(is_inconsistent_data);
        }
    });
}

#[test]
fn get_vault_structure() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let mut repository = ToastyVaultRepository::new(test_db.toasty_db().await);
        let vault_structure = repository.get_vault_structure(TEST_VAULT_ID).await.unwrap();
        assert_eq_vault_structure(&vault_structure, &test_vault_structure());
    });
}
