use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::{
        repository::{
            authentication::tests::SEED_TEST_USER_SQL,
            vault::{
                tests::{
                    SEED_TEST_VAULT_SQL, TEST_DATE, TEST_VAULT_ID, TEST_VAULT_KEY_ID,
                    seed_vault_structure, test_content_id, test_metadata_id,
                    test_metadata_payload_id, test_node_id, test_node_revision_id,
                    test_vault_structure,
                },
                toasty_node_repository::ToastyNodeRepository,
            },
        },
        test_db::TestDb,
    },
    usecase::{
        error::{DbError, UsecaseError, ValidationError},
        port::persistence::vault::{
            dto::node_dto::NodeKind,
            node_repository::{NodeRepository, TransactionalNodeRepository},
        },
    },
};

#[test]
fn create_node() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        let mut repository = ToastyNodeRepository::new(test_db.toasty_db().await);
        let start = Utc::now();
        let dir = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                NodeKind::Directory,
                None,
            )
            .await
            .unwrap();
        let file = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                NodeKind::File,
                Some(dir.id),
            )
            .await
            .unwrap();
        let end = Utc::now();

        // check
        let dir_row = test_db
            .query_one("SELECT * FROM \"nodes\" WHERE id = $1", &[&dir.id])
            .await
            .unwrap();
        assert_eq!(dir_row.get::<&str, Uuid>("id"), dir.id);
        assert_eq!(
            dir_row.get::<&str, Uuid>("vault_id"),
            Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap()
        );
        assert_eq!(dir_row.get::<&str, Option<Uuid>>("parent_id"), None);
        assert_eq!(dir_row.get::<&str, String>("kind"), "directory");
        assert!(start <= dir_row.get::<&str, DateTime<Utc>>("created_at"));
        assert!(dir_row.get::<&str, DateTime<Utc>>("created_at") <= end);
        assert!(start <= dir_row.get::<&str, DateTime<Utc>>("updated_at"));
        assert!(dir_row.get::<&str, DateTime<Utc>>("updated_at") <= end);

        let file_row = test_db
            .query_one("SELECT * FROM \"nodes\" WHERE id = $1", &[&file.id])
            .await
            .unwrap();
        assert_eq!(file_row.get::<&str, Uuid>("id"), file.id);
        assert_eq!(
            file_row.get::<&str, Uuid>("vault_id"),
            Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap()
        );
        assert_eq!(
            file_row.get::<&str, Option<Uuid>>("parent_id"),
            Some(dir.id)
        );
        assert_eq!(file_row.get::<&str, String>("kind"), "file");
        assert!(start <= file_row.get::<&str, DateTime<Utc>>("created_at"));
        assert!(file_row.get::<&str, DateTime<Utc>>("created_at") <= end);
        assert!(start <= file_row.get::<&str, DateTime<Utc>>("updated_at"));
        assert!(file_row.get::<&str, DateTime<Utc>>("updated_at") <= end);
    });
}

#[test]
fn check_nodes_constraints() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        let mut repository = ToastyNodeRepository::new(test_db.toasty_db().await);

        // テスト用ノード
        let test_dir_in_vault1 = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-000000000001").unwrap(),
                NodeKind::Directory,
                None,
            )
            .await
            .unwrap();
        let test_file_in_vault0 = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                NodeKind::File,
                None,
            )
            .await
            .unwrap();

        // vault_id fk
        let is_query_failed = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-0000000000aa").unwrap(), // error
                NodeKind::Directory,
                None,
            )
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);

        // parent_id fk
        let is_query_failed = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                NodeKind::Directory,
                Some(Uuid::try_parse("11111111-0000-0000-0001-000000000000").unwrap()), // error
            )
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);

        // 親が別保管庫のディレクトリ
        let is_query_failed = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                NodeKind::Directory,
                Some(test_dir_in_vault1.id), // error
            )
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);

        // 親がファイル
        let is_query_failed = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                NodeKind::Directory,
                Some(test_file_in_vault0.id), // error
            )
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn get_latest_node_revision() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let mut repository = ToastyNodeRepository::new(test_db.toasty_db().await);
        let node_revision = repository
            .get_latest_node_revision(test_node_id(3))
            .await
            .unwrap();
        assert_eq!(node_revision.node_id, test_node_id(3));
        assert_eq!(node_revision.vault_id, TEST_VAULT_ID);
        assert_eq!(node_revision.vault_key_id, TEST_VAULT_KEY_ID);
        assert_eq!(node_revision.parent_id, Some(test_node_id(1)));
        assert_eq!(node_revision.kind, NodeKind::File);
        assert_eq!(node_revision.created_at, TEST_DATE);
        assert_eq!(node_revision.updated_at, Some(TEST_DATE));
        assert_eq!(node_revision.revision_id, test_node_revision_id(3));
        assert_eq!(node_revision.serial_number, 0);
        assert_eq!(node_revision.metadata_id, test_metadata_id(3));
        assert_eq!(
            node_revision.metadata_payload_id,
            Some(test_metadata_payload_id(3))
        );
        assert_eq!(node_revision.content_id, Some(test_content_id(3)));
        assert_eq!(node_revision.metadata_payload, Some(vec![0, 0, 0].to_vec()));
    });
}

#[test]
fn get_latest_node_revision_not_found() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let mut repository = ToastyNodeRepository::new(test_db.toasty_db().await);
        let is_query_failed = repository
            .get_latest_node_revision(test_node_id(10000))
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn updated_node() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let start = Utc::now();
        let before = test_db
            .query_one("SELECT * FROM \"nodes\" WHERE id = $1", &[&test_node_id(1)])
            .await
            .unwrap();
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx);
            repository.update_node(test_node_id(1), None).await.unwrap();
            tx.commit().await.unwrap();
        }
        let end = Utc::now();

        // check
        let after = test_db
            .query_one("SELECT * FROM \"nodes\" WHERE id = $1", &[&test_node_id(1)])
            .await
            .unwrap();
        assert_eq!(
            after.get::<&str, Uuid>("id"),
            before.get::<&str, Uuid>("id")
        );
        assert_eq!(
            after.get::<&str, Uuid>("vault_id"),
            before.get::<&str, Uuid>("vault_id")
        );
        assert_eq!(after.get::<&str, Option<Uuid>>("parent_id"), None);
        assert_eq!(
            after.get::<&str, String>("kind"),
            before.get::<&str, String>("kind")
        );
        assert_eq!(
            after.get::<&str, DateTime<Utc>>("created_at"),
            before.get::<&str, DateTime<Utc>>("created_at")
        );
        assert!(start <= after.get::<&str, DateTime<Utc>>("updated_at"));
        assert!(after.get::<&str, DateTime<Utc>>("updated_at") <= end);
    });
}

#[test]
fn update_node_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let is_nothing_to_update_error = {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx);
            repository
                .update_node(test_node_id(1), Some(test_node_id(0)))
                .await
                .is_err_and(|err| err == UsecaseError::Validation(ValidationError::NothingToUpdate))
        };
        assert!(is_nothing_to_update_error);
    });
}

#[test]
fn update_node_not_found() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let is_query_failed = {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx);
            repository
                .update_node(test_node_id(1000), None)
                .await
                .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed))
        };
        assert!(is_query_failed);
    });
}

#[test]
fn delete_node() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        // 存在確認
        for i in 0..=6 {
            let row = test_db
                .query_opt("SELECT * FROM \"nodes\" WHERE id = $1", &[&test_node_id(i)])
                .await
                .unwrap();
            assert!(row.is_some());
        }

        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx);
            repository.delete_node(test_node_id(1)).await.unwrap();
            tx.commit().await.unwrap();
        }

        // 存在・削除確認
        for i in 0..=6 {
            let row = test_db
                .query_opt("SELECT * FROM \"nodes\" WHERE id = $1", &[&test_node_id(i)])
                .await
                .unwrap();
            if i == 1 || i == 3 || i == 4 || i == 5 {
                assert!(row.is_none());
            } else {
                assert!(row.is_some());
            }
        }
    });
}

#[test]
fn delete_node_not_found() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let is_query_failed = {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx);
            repository
                .delete_node(test_node_id(1000))
                .await
                .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed))
        };
        assert!(is_query_failed);
    });
}
