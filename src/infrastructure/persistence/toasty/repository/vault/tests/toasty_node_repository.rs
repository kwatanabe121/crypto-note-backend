use aws_sdk_s3::primitives::ByteStream;
use chrono::{DateTime, Utc};
use futures::future::join_all;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::{
        s3_client_service::MockS3ClientServiceInterface,
        s3_constants::CONTENT_PAYLOAD_BUCKET,
        toasty::{
            repository::{
                authentication::tests::SEED_TEST_USER_SQL,
                vault::{
                    tests::{
                        SEED_TEST_VAULT_SQL, TEST_DATE, TEST_VAULT_ID, TEST_VAULT_KEY_ID,
                        seed_vault_structure, test_content_payload_id, test_node_id,
                        test_vault_structure,
                    },
                    toasty_node_repository::ToastyNodeRepository,
                },
            },
            test_db::TestDb,
        },
    },
    usecase::{
        error::{ApplicationError, DbError, UsecaseError, ValidationError},
        port::persistence::vault::{
            dto::node_dto::{DirectoryTarget, NodeKind},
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

        let start = Utc::now();
        let content_payload_id = ToastyNodeRepository::new(
            test_db.toasty_db().await,
            MockS3ClientServiceInterface::new(),
        )
        .issue_content_payload_id(
            Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
            7,
        )
        .await
        .unwrap();

        let mut s3_client = MockS3ClientServiceInterface::new();
        s3_client.expect_put().returning(|_, _, _| Ok(()));
        let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
        let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);
        let dir = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                NodeKind::Directory,
                None,
                TEST_VAULT_KEY_ID,
                b"metadata".to_vec(),
                None,
            )
            .await
            .unwrap();
        let file = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                NodeKind::File,
                Some(dir.id),
                TEST_VAULT_KEY_ID,
                b"metadata".to_vec(),
                Some((content_payload_id, b"content".to_vec())),
            )
            .await
            .unwrap();
        tx.commit().await.unwrap();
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
fn create_node_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        // 親ノードがファイル
        {
            let mut s3_client = MockS3ClientServiceInterface::new();
            s3_client.expect_put().returning(|_, _, _| Ok(()));
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);

            let content_payload_id = repository
                .issue_content_payload_id(
                    Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
                    0,
                )
                .await
                .unwrap();
            let content_payload_id2 = repository
                .issue_content_payload_id(
                    Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
                    0,
                )
                .await
                .unwrap();
            let parent_node = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::File,
                    None,
                    TEST_VAULT_KEY_ID,
                    b"metadata".to_vec(),
                    Some((content_payload_id, b"content".to_vec())),
                )
                .await
                .unwrap();
            let is_parent_node_is_not_directory_error = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::File,
                    Some(parent_node.id),
                    TEST_VAULT_KEY_ID,
                    b"metadata".to_vec(),
                    Some((content_payload_id2, b"content".to_vec())),
                )
                .await
                .is_err_and(|err| {
                    err == UsecaseError::Validation(ValidationError::ParentNodeIsNotDirectory)
                });
            assert!(is_parent_node_is_not_directory_error);
        }

        // 親ノードが別保管庫
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());

            let parent_node = repository
                .create_node(
                    Uuid::try_from("11111111-0000-0000-0000-000000000001").unwrap(),
                    NodeKind::Directory,
                    None,
                    Uuid::try_from("11111111-0000-0000-0001-000000000011").unwrap(),
                    b"metadata".to_vec(),
                    None,
                )
                .await
                .unwrap();
            let content_payload_id = repository
                .issue_content_payload_id(
                    Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
                    0,
                )
                .await
                .unwrap();
            let is_parent_node_is_not_in_same_vault_error = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::File,
                    Some(parent_node.id),
                    TEST_VAULT_KEY_ID,
                    b"metadata".to_vec(),
                    Some((content_payload_id, b"content".to_vec())),
                )
                .await
                .is_err_and(|err| {
                    err == UsecaseError::Validation(ValidationError::ParentNodeIsNotInSameVault)
                });
            assert!(is_parent_node_is_not_in_same_vault_error);
        }
    });
}

#[test]
fn check_nodes_constraints() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        let mut s3_client = MockS3ClientServiceInterface::new();
        s3_client.expect_put().returning(|_, _, _| Ok(()));
        let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
        let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);

        // テスト用ノード
        let _test_dir_in_vault1 = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-000000000001").unwrap(),
                NodeKind::Directory,
                None,
                Uuid::try_parse("11111111-0000-0000-0001-000000000011").unwrap(),
                b"metadata".to_vec(),
                None,
            )
            .await
            .unwrap();
        let content_payload_id = repository
            .issue_content_payload_id(
                Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
                0,
            )
            .await
            .unwrap();
        let _test_file_in_vault0 = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                NodeKind::File,
                None,
                TEST_VAULT_KEY_ID,
                b"metadata".to_vec(),
                Some((content_payload_id, b"content".to_vec())),
            )
            .await
            .unwrap();

        // vault_id fk
        let is_query_failed = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-0000000000aa").unwrap(), // error
                NodeKind::Directory,
                None,
                TEST_VAULT_KEY_ID,
                b"metadata".to_vec(),
                None,
            )
            .await
            .is_err_and(|err| {
                eprintln!("{err:?}");
                err == UsecaseError::Db(DbError::RecordNotFound)
            });
        assert!(is_query_failed);

        // parent_id fk
        let is_query_failed = repository
            .create_node(
                Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                NodeKind::Directory,
                Some(Uuid::try_parse("11111111-0000-0000-0001-000000000000").unwrap()), // error
                TEST_VAULT_KEY_ID,
                b"metadata".to_vec(),
                None,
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

        let mut repository = ToastyNodeRepository::new(
            test_db.toasty_db().await,
            MockS3ClientServiceInterface::new(),
        );
        let node_revision = repository
            .get_node_with_latest_revision(test_node_id(3))
            .await
            .unwrap();
        assert_eq!(node_revision.node_id, test_node_id(3));
        assert_eq!(node_revision.vault_id, TEST_VAULT_ID);
        assert_eq!(node_revision.vault_key_id, TEST_VAULT_KEY_ID);
        assert_eq!(node_revision.parent_id, Some(test_node_id(1)));
        assert_eq!(node_revision.kind, NodeKind::File);
        assert_eq!(node_revision.created_at, TEST_DATE);
        assert_eq!(node_revision.updated_at, Some(TEST_DATE));
        assert_eq!(node_revision.serial_number, 0);
    });
}

#[test]
fn get_latest_node_revision_not_found() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let mut repository = ToastyNodeRepository::new(
            test_db.toasty_db().await,
            MockS3ClientServiceInterface::new(),
        );
        let is_query_failed = repository
            .get_node_with_latest_revision(test_node_id(10000))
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
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());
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

        // nothing to update
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());
            let is_nothing_to_update_error = repository
                .update_node(test_node_id(1), Some(test_node_id(0)))
                .await
                .is_err_and(|err| {
                    err == UsecaseError::Validation(ValidationError::NothingToUpdate)
                });
            assert!(is_nothing_to_update_error);
        }

        // 親ノードがファイル
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());
            let is_parent_node_is_not_directory_error = repository
                .update_node(test_node_id(2), Some(test_node_id(6)))
                .await
                .is_err_and(|err| {
                    err == UsecaseError::Validation(ValidationError::ParentNodeIsNotDirectory)
                });
            assert!(is_parent_node_is_not_directory_error);
        }

        // 親ノードが別保管庫のディレクトリ
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());
            let parent_node = repository
                .create_node(
                    Uuid::try_from("11111111-0000-0000-0000-000000000001").unwrap(),
                    NodeKind::Directory,
                    None,
                    Uuid::try_from("11111111-0000-0000-0001-000000000011").unwrap(),
                    b"metadata".to_vec(),
                    None,
                )
                .await
                .unwrap();
            let is_parent_node_is_not_in_same_vault_error = repository
                .update_node(test_node_id(2), Some(parent_node.id))
                .await
                .is_err_and(|err| {
                    err == UsecaseError::Validation(ValidationError::ParentNodeIsNotInSameVault)
                });
            assert!(is_parent_node_is_not_in_same_vault_error);
        }
    });
}

#[test]
fn update_node_not_found() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());
            let is_query_failed = repository
                .update_node(test_node_id(1000), None)
                .await
                .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
            assert!(is_query_failed);
        }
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
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());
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
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());
            repository
                .delete_node(test_node_id(1000))
                .await
                .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed))
        };
        assert!(is_query_failed);
    });
}

#[test]
fn create_new_directory() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        // 保管庫直下のディレクトリの新規作成
        let start = Utc::now();
        let dir_node = {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());

            let node = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::Directory,
                    None,
                    TEST_VAULT_KEY_ID,
                    b"dir_metadata".to_vec(),
                    None,
                )
                .await
                .unwrap();

            tx.commit().await.unwrap();

            node
        };
        let end = Utc::now();

        let revision = test_db
            .query_one(
                "SELECT * FROM \"node_revisions\" WHERE node_id = $1 AND serial_number = $2",
                &[&dir_node.id, &0i64],
            )
            .await
            .unwrap();
        assert!(start <= revision.get::<&str, DateTime<Utc>>("created_at"));
        assert!(revision.get::<&str, DateTime<Utc>>("created_at") <= end);

        let metadata_id = revision.get::<&str, Uuid>("metadata_id");
        let metadata = test_db
            .query_one("SELECT * FROM \"metadata\" WHERE id = $1", &[&metadata_id])
            .await
            .unwrap();
        assert!(start <= metadata.get::<&str, DateTime<Utc>>("created_at"));
        assert!(metadata.get::<&str, DateTime<Utc>>("created_at") <= end);

        let metadata_payload = test_db
            .query_one(
                "SELECT * FROM \"metadata_payloads\" WHERE metadata_id = $1",
                &[&metadata_id],
            )
            .await
            .unwrap();
        assert!(start <= metadata_payload.get::<&str, DateTime<Utc>>("created_at"));
        assert!(metadata_payload.get::<&str, DateTime<Utc>>("created_at") <= end);
        assert_eq!(
            metadata_payload.get::<&str, Uuid>("vault_key_id"),
            TEST_VAULT_KEY_ID
        );
        assert_eq!(
            metadata_payload.get::<&str, Vec<u8>>("payload"),
            b"dir_metadata".to_vec()
        );
    });
}

#[test]
fn create_new_file_and_update_file() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        // ファイルの新規作成
        let mut s3_client = MockS3ClientServiceInterface::new();
        s3_client
            .expect_put()
            .once()
            .returning(|bucket, key, payload| {
                assert_eq!(bucket, CONTENT_PAYLOAD_BUCKET);
                assert!(key.parse::<Uuid>().is_ok());
                assert_eq!(payload.bytes().unwrap(), b"content".to_vec());
                Ok(())
            });

        let start = Utc::now();
        let content_payload_id = ToastyNodeRepository::new(
            test_db.toasty_db().await,
            MockS3ClientServiceInterface::new(),
        )
        .issue_content_payload_id(
            Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
            0,
        )
        .await
        .unwrap();
        let node = {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);

            let dir_node = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::Directory,
                    None,
                    TEST_VAULT_KEY_ID,
                    b"metadata".to_vec(),
                    None,
                )
                .await
                .unwrap();
            let node = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::File,
                    Some(dir_node.id),
                    TEST_VAULT_KEY_ID,
                    b"metadata".to_vec(),
                    Some((content_payload_id, b"content".to_vec())),
                )
                .await
                .unwrap();
            tx.commit().await.unwrap();

            node
        };
        let end = Utc::now();

        let revision = test_db
            .query_one(
                "SELECT * FROM \"node_revisions\" WHERE node_id = $1 AND serial_number = $2",
                &[&node.id, &0i64],
            )
            .await
            .unwrap();
        assert!(start <= revision.get::<&str, DateTime<Utc>>("created_at"));
        assert!(revision.get::<&str, DateTime<Utc>>("created_at") <= end);

        let metadata_id = revision.get::<&str, Uuid>("metadata_id");
        let metadata = test_db
            .query_one("SELECT * FROM \"metadata\" WHERE id = $1", &[&metadata_id])
            .await
            .unwrap();
        assert!(start <= metadata.get::<&str, DateTime<Utc>>("created_at"));
        assert!(metadata.get::<&str, DateTime<Utc>>("created_at") <= end);

        let metadata_payload = test_db
            .query_one(
                "SELECT * FROM \"metadata_payloads\" WHERE metadata_id = $1",
                &[&metadata_id],
            )
            .await
            .unwrap();
        assert!(start <= metadata_payload.get::<&str, DateTime<Utc>>("created_at"));
        assert!(metadata_payload.get::<&str, DateTime<Utc>>("created_at") <= end);
        assert_eq!(
            metadata_payload.get::<&str, Uuid>("vault_key_id"),
            TEST_VAULT_KEY_ID
        );
        assert_eq!(
            metadata_payload.get::<&str, Vec<u8>>("payload"),
            b"metadata".to_vec()
        );

        let content_id = revision.get::<&str, Uuid>("content_id");
        let content = test_db
            .query_one("SELECT * FROM \"contents\" WHERE id = $1", &[&content_id])
            .await
            .unwrap();
        assert!(start <= content.get::<&str, DateTime<Utc>>("created_at"));
        assert!(content.get::<&str, DateTime<Utc>>("created_at") <= end);

        let content_payload = test_db
            .query_one(
                "SELECT * FROM \"content_payloads\" WHERE content_id = $1",
                &[&content_id],
            )
            .await
            .unwrap();
        assert!(start <= content_payload.get::<&str, DateTime<Utc>>("created_at"));
        assert!(content_payload.get::<&str, DateTime<Utc>>("created_at") <= end);
        assert_eq!(
            content_payload.get::<&str, Uuid>("vault_key_id"),
            TEST_VAULT_KEY_ID
        );

        // ファイルの更新
        let start = Utc::now();
        let mut s3_client = MockS3ClientServiceInterface::new();
        s3_client
            .expect_put()
            .once()
            .returning(|bucket, key, payload| {
                assert_eq!(bucket, CONTENT_PAYLOAD_BUCKET);
                assert!(key.parse::<Uuid>().is_ok());
                assert_eq!(payload.bytes().unwrap(), b"content mod".to_vec());
                Ok(())
            });
        let content_payload_id = ToastyNodeRepository::new(
            test_db.toasty_db().await,
            MockS3ClientServiceInterface::new(),
        )
        .issue_content_payload_id(
            Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
            0,
        )
        .await
        .unwrap();
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);
            let _latest_revision = repository
                .add_new_revision(
                    node.id,
                    TEST_VAULT_KEY_ID,
                    None,
                    Some((content_payload_id, b"content mod".to_vec())),
                )
                .await
                .unwrap();
            tx.commit().await.unwrap();
        }
        let end = Utc::now();

        let latest_revision = test_db
            .query_one(
                "SELECT * FROM \"latest_node_revisions\" WHERE node_id = $1",
                &[&node.id],
            )
            .await
            .unwrap();
        assert_eq!(latest_revision.get::<&str, i64>("serial_number"), 1);
        assert!(start <= latest_revision.get::<&str, DateTime<Utc>>("updated_at"));
        assert!(latest_revision.get::<&str, DateTime<Utc>>("updated_at") <= end);

        let new_revision_id = latest_revision.get::<&str, Uuid>("revision_id");
        let new_revision = test_db
            .query_one(
                "SELECT * FROM \"node_revisions\" WHERE id = $1",
                &[&new_revision_id],
            )
            .await
            .unwrap();
        let new_metadata_id = new_revision.get::<&str, Uuid>("metadata_id");
        assert_eq!(new_metadata_id, metadata_id);
        let new_content_id = new_revision.get::<&str, Uuid>("content_id");
        assert!(new_content_id != content_id);
    });
}

#[test]
fn add_new_revision_storage_limit() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        // ファイルの新規作成
        let mut s3_client = MockS3ClientServiceInterface::new();
        s3_client
            .expect_put()
            .once()
            .returning(|bucket, key, payload| {
                assert_eq!(bucket, CONTENT_PAYLOAD_BUCKET);
                assert!(key.parse::<Uuid>().is_ok());
                assert_eq!(
                    payload.bytes().unwrap(),
                    b"01234567890123456789012345678901234567890123456789".to_vec()
                );
                Ok(())
            });

        let content_payload_id = ToastyNodeRepository::new(
            test_db.toasty_db().await,
            MockS3ClientServiceInterface::new(),
        )
        .issue_content_payload_id(
            Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
            0,
        )
        .await
        .unwrap();
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);

            let _ = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::File,
                    None,
                    TEST_VAULT_KEY_ID,
                    b"0123456789012345678901234567890123456789".to_vec(),
                    Some((
                        content_payload_id,
                        b"01234567890123456789012345678901234567890123456789".to_vec(),
                    )),
                )
                .await
                .unwrap();

            let is_storage_limit_error = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::Directory,
                    None,
                    TEST_VAULT_KEY_ID,
                    b"01234567890".to_vec(), // 101byte目
                    None,
                )
                .await
                .is_err_and(|err| {
                    err == UsecaseError::Application(ApplicationError::StorageQuotaExceeded)
                });
            assert!(is_storage_limit_error);
        }
    });
}

#[test]
fn add_new_revision_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        // nothing to update
        {
            let mut s3_client = MockS3ClientServiceInterface::new();
            s3_client.expect_put().returning(|_, _, _| Ok(()));
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);
            let content_payload_id = repository.issue_content_payload_id(Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(), 0).await.unwrap();
            let node = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::File,
                    None,
                    TEST_VAULT_KEY_ID,
                    b"metadata".to_vec(),
                    Some((content_payload_id, b"content".to_vec())),
                )
                .await
                .unwrap();
            let is_nothing_to_update_error = repository
                .add_new_revision(node.id, TEST_VAULT_KEY_ID, None, None)
                .await
                .is_err_and(|err| {
                    err == UsecaseError::Validation(ValidationError::NothingToUpdate)
                });
            assert!(is_nothing_to_update_error);
        }

        // no metadata
        {
            test_db.execute_sql("INSERT INTO \"nodes\" (\"id\", \"vault_id\", \"parent_id\", \"kind\", \"created_at\", \"updated_at\")
VALUES ('11111111-0000-0000-0002-000000000000', '11111111-0000-0000-0000-000000000000', null, 'file', '2026-01-01T00:00:00.000000Z', '2026-01-01T00:00:00.000000Z');").await;

            let mut s3_client = MockS3ClientServiceInterface::new();
            s3_client.expect_put().returning(|_, _, _| Ok(()));
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);

            let content_payload_id = repository.issue_content_payload_id(Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(), 0).await.unwrap();
            let is_no_metadata_error = repository
                .add_new_revision(
                    Uuid::try_from("11111111-0000-0000-0002-000000000000").unwrap(),
                    TEST_VAULT_KEY_ID,
                    None,
                    Some((content_payload_id, b"content".to_vec())),
                )
                .await
                .is_err_and(|err| err == UsecaseError::Validation(ValidationError::NoMetadata));
            assert!(is_no_metadata_error);
        }

        // コンテンツペイロードID未発行
        {
            let mut s3_client = MockS3ClientServiceInterface::new();
            s3_client.expect_put().returning(|_, _, _| Ok(()));
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);
            let content_payload_id = repository.issue_content_payload_id(Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(), 0).await.unwrap();
            let node = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::File,
                    None,
                    TEST_VAULT_KEY_ID,
                    b"metadata".to_vec(),
                    Some((content_payload_id, b"content".to_vec())),
                )
                .await
                .unwrap();
            let is_query_failed = repository
                .add_new_revision(
                    node.id,
                    TEST_VAULT_KEY_ID,
                    Some(b"metadata".to_vec()),
                    Some((Uuid::now_v7(), b"content".to_vec())), // error
                )
                .await
                .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
            assert!(is_query_failed);
        }

        // 保管庫鍵不整合
        {
            let mut s3_client = MockS3ClientServiceInterface::new();
            s3_client.expect_put().returning(|_, _, _| Ok(()));
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);
            let content_payload_id = repository.issue_content_payload_id(Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(), 0).await.unwrap();
            let node = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::File,
                    None,
                    TEST_VAULT_KEY_ID,
                    b"metadata".to_vec(),
                    Some((content_payload_id, b"content".to_vec())),
                )
                .await
                .unwrap();
            let content_payload_id = repository.issue_content_payload_id(Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(), 0).await.unwrap();
            let is_vault_key_id_unmatched_error = repository
                .add_new_revision(
                    node.id,
                    Uuid::try_from("11111111-0000-0000-0001-000000000010").unwrap(),
                    Some(b"metadata".to_vec()),
                    Some((content_payload_id, b"content".to_vec())),
                )
                .await
                .is_err_and(|err| {
                    err == UsecaseError::Validation(ValidationError::VaultKeyIdUnmatched)
                });
            assert!(is_vault_key_id_unmatched_error);
        }

        // ディレクトリへのコンテンツ登録を禁止
        {
            test_db.execute_sql("INSERT INTO \"nodes\" (\"id\", \"vault_id\", \"parent_id\", \"kind\", \"created_at\", \"updated_at\")
VALUES ('11111111-0000-0000-0002-000000000001', '11111111-0000-0000-0000-000000000000', null, 'directory', '2026-01-01T00:00:00.000000Z', '2026-01-01T00:00:00.000000Z');").await;

            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());
            let is_content_is_unnecessary_error = repository.add_new_revision(
                Uuid::try_from("11111111-0000-0000-0002-000000000001").unwrap(),
                TEST_VAULT_KEY_ID,
                Some(b"metadata".to_vec()),
                Some((Uuid::now_v7() ,b"content".to_vec()))
            )
            .await
            .is_err_and(|err| err == UsecaseError::Validation(ValidationError::ContentIsUnnecessary));
            assert!(is_content_is_unnecessary_error);
        }
    });
}

#[test]
fn s3_upload_failed() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        let mut repository = ToastyNodeRepository::new(
            test_db.toasty_db().await,
            MockS3ClientServiceInterface::new(),
        );
        let content_payload_id = repository
            .issue_content_payload_id(
                Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
                0,
            )
            .await
            .unwrap();
        {
            let mut s3_client = MockS3ClientServiceInterface::new();
            s3_client.expect_put().times(1).returning(|_, _, _| Ok(()));
            s3_client
                .expect_put()
                .times(1)
                .returning(|_, _, _| Err(UsecaseError::InternalServerError));
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);
            let first_content_payload_id = repository
                .issue_content_payload_id(
                    Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
                    0,
                )
                .await
                .unwrap();
            let node = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::File,
                    None,
                    TEST_VAULT_KEY_ID,
                    b"metadata".to_vec(),
                    Some((first_content_payload_id, b"content".to_vec())),
                )
                .await
                .unwrap();
            let is_internal_server_error = repository
                .add_new_revision(
                    node.id,
                    TEST_VAULT_KEY_ID,
                    Some(b"metadata".to_vec()),
                    Some((content_payload_id, b"content".to_vec())),
                )
                .await
                .is_err_and(|err| err == UsecaseError::InternalServerError);
            assert!(is_internal_server_error);
            tx.rollback().await.unwrap();
        }

        let s3_upload_task_record = test_db
            .query_opt(
                "SELECT * FROM \"s3_upload_tasks\" WHERE bucket = $1 AND object_key = $2",
                &[&CONTENT_PAYLOAD_BUCKET, &content_payload_id.to_string()],
            )
            .await
            .unwrap();
        assert!(s3_upload_task_record.is_some());
    });
}

#[test]
fn delete_revision() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        // ノードとリビジョンの作成
        let mut repository = ToastyNodeRepository::new(
            test_db.toasty_db().await,
            MockS3ClientServiceInterface::new(),
        );
        let content_payload_id_0 = repository
            .issue_content_payload_id(
                Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
                0,
            )
            .await
            .unwrap();
        let content_payload_id_1 = repository
            .issue_content_payload_id(
                Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
                0,
            )
            .await
            .unwrap();
        let node_id = {
            let mut s3_client = MockS3ClientServiceInterface::new();
            s3_client.expect_put().returning(|_, _, _| Ok(()));
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);
            let node = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::File,
                    None,
                    TEST_VAULT_KEY_ID,
                    b"metadata".to_vec(),
                    Some((content_payload_id_0, b"content".to_vec())),
                )
                .await
                .unwrap();
            let _ = repository
                .add_new_revision(
                    node.id,
                    TEST_VAULT_KEY_ID,
                    Some(b"metadata_mod".to_vec()),
                    None,
                )
                .await
                .unwrap();
            let _ = repository
                .add_new_revision(
                    node.id,
                    TEST_VAULT_KEY_ID,
                    None,
                    Some((content_payload_id_1, b"content_mod".to_vec())),
                )
                .await
                .unwrap();
            tx.commit().await.unwrap();

            node.id
        };

        // 存在確認
        let revisions = join_all((0..3).map(async |i: i64| {
            test_db
                .query_one(
                    "SELECT * FROM \"node_revisions\" WHERE node_id = $1 AND serial_number = $2",
                    &[&node_id, &i],
                )
                .await
                .unwrap()
        }))
        .await;
        for revision in &revisions {
            assert_eq!(revision.get::<&str, Uuid>("node_id"), node_id);
        }
        let metadata_ids = revisions
            .iter()
            .map(|revision| revision.get::<&str, Uuid>("metadata_id"))
            .collect::<Vec<Uuid>>();
        assert!(metadata_ids[0] != metadata_ids[1]);
        assert_eq!(metadata_ids[1], metadata_ids[2]);
        let content_ids = revisions
            .iter()
            .map(|revision| revision.get::<&str, Uuid>("content_id"))
            .collect::<Vec<Uuid>>();
        assert_eq!(content_ids[0], content_ids[1]);
        assert!(content_ids[1] != content_ids[2]);
        let metadata_payloads = join_all(metadata_ids.iter().map(async |metadata_id| {
            test_db
                .query_one(
                    "SELECT * FROM \"metadata_payloads\" WHERE metadata_id = $1",
                    &[&metadata_id],
                )
                .await
                .unwrap()
        }))
        .await;
        for (i, metadata_payload) in metadata_payloads.iter().enumerate() {
            assert_eq!(
                metadata_payload.get::<&str, Uuid>("vault_key_id"),
                TEST_VAULT_KEY_ID
            );
            let payload = if i == 0 {
                b"metadata".to_vec()
            } else {
                b"metadata_mod".to_vec()
            };
            assert_eq!(metadata_payload.get::<&str, Vec<u8>>("payload"), payload);
        }
        let content_payloads = join_all(content_ids.iter().map(async |content_id| {
            test_db
                .query_one(
                    "SELECT * FROM \"content_payloads\" WHERE content_id = $1",
                    &[&content_id],
                )
                .await
                .unwrap()
        }))
        .await;
        for content_payload in &content_payloads {
            assert_eq!(
                content_payload.get::<&str, Uuid>("vault_key_id"),
                TEST_VAULT_KEY_ID
            );
        }

        // 削除実行
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());
            repository.delete_revision(node_id, 0).await.unwrap();
            tx.commit().await.unwrap();
        }

        // 削除確認
        for i in 0i64..3 {
            let new_revision = test_db
                .query_opt(
                    "SELECT * FROM \"node_revisions\" WHERE node_id = $1 AND serial_number = $2",
                    &[&node_id, &i],
                )
                .await
                .unwrap();

            let i = usize::try_from(i).unwrap();
            if i == 0 {
                assert!(new_revision.is_none());
            } else {
                assert!(new_revision.is_some());
                assert_eq!(
                    new_revision
                        .clone()
                        .unwrap()
                        .get::<&str, Uuid>("metadata_id"),
                    revisions[i].get::<&str, Uuid>("metadata_id")
                );
                assert_eq!(
                    new_revision
                        .clone()
                        .unwrap()
                        .get::<&str, Uuid>("content_id"),
                    revisions[i].get::<&str, Uuid>("content_id")
                );
            }

            let new_metadata = test_db
                .query_opt(
                    "SELECT * FROM \"metadata\" WHERE id = $1",
                    &[&metadata_ids[i]],
                )
                .await
                .unwrap();
            if i == 0 {
                assert!(new_metadata.is_none());
            } else {
                assert!(new_metadata.is_some());
            }

            let new_content = test_db
                .query_opt(
                    "SELECT * FROM \"contents\" WHERE id = $1",
                    &[&content_ids[i]],
                )
                .await
                .unwrap();
            assert!(new_content.is_some());

            let metadata_payload_id = metadata_payloads[i].get::<&str, Uuid>("id");
            let new_metadata_payload = test_db
                .query_opt(
                    "SELECT * FROM \"metadata_payloads\" WHERE id = $1",
                    &[&metadata_payload_id],
                )
                .await
                .unwrap();
            if i == 0 {
                assert!(new_metadata_payload.is_none());
            } else {
                assert!(new_metadata_payload.is_some());
                assert_eq!(
                    new_metadata_payload
                        .clone()
                        .unwrap()
                        .get::<&str, Uuid>("vault_key_id"),
                    metadata_payloads[i].get::<&str, Uuid>("vault_key_id")
                );
                assert_eq!(
                    new_metadata_payload
                        .clone()
                        .unwrap()
                        .get::<&str, Vec<u8>>("payload"),
                    metadata_payloads[i].get::<&str, Vec<u8>>("payload")
                );
            }

            let content_payload_id = content_payloads[i].get::<&str, Uuid>("id");
            let new_content_payload = test_db
                .query_opt(
                    "SELECT * FROM \"content_payloads\" WHERE id = $1",
                    &[&content_payload_id],
                )
                .await
                .unwrap();
            assert!(new_content_payload.is_some());
            assert_eq!(
                new_content_payload
                    .clone()
                    .unwrap()
                    .get::<&str, Uuid>("vault_key_id"),
                content_payloads[i].get::<&str, Uuid>("vault_key_id")
            );
        }

        let s3_deletion_task = test_db
            .query_opt(
                "SELECT * FROM \"s3_deletion_tasks\" WHERE bucket = $1 AND object_key = $2",
                &[
                    &CONTENT_PAYLOAD_BUCKET,
                    &content_payloads[0].get::<&str, Uuid>("id").to_string(),
                ],
            )
            .await
            .unwrap();
        assert!(s3_deletion_task.is_none());

        // 削除実行2
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());
            repository.delete_revision(node_id, 1).await.unwrap();
            tx.commit().await.unwrap();
        }

        // 削除確認2
        for i in 0i64..2 {
            let new_revision = test_db
                .query_opt(
                    "SELECT * FROM \"node_revisions\" WHERE node_id = $1 AND serial_number = $2",
                    &[&node_id, &i],
                )
                .await
                .unwrap();

            let i = usize::try_from(i).unwrap();
            if i == 0 || i == 1 {
                assert!(new_revision.is_none());
            } else {
                assert!(new_revision.is_some());
                assert_eq!(
                    new_revision
                        .clone()
                        .unwrap()
                        .get::<&str, Uuid>("metadata_id"),
                    revisions[i].get::<&str, Uuid>("metadata_id")
                );
                assert_eq!(
                    new_revision
                        .clone()
                        .unwrap()
                        .get::<&str, Uuid>("content_id"),
                    revisions[i].get::<&str, Uuid>("content_id")
                );
            }

            let new_metadata = test_db
                .query_opt(
                    "SELECT * FROM \"metadata\" WHERE id = $1",
                    &[&metadata_ids[i]],
                )
                .await
                .unwrap();
            if i == 0 {
                assert!(new_metadata.is_none());
            } else {
                assert!(new_metadata.is_some());
            }

            let new_content = test_db
                .query_opt(
                    "SELECT * FROM \"contents\" WHERE id = $1",
                    &[&content_ids[i]],
                )
                .await
                .unwrap();
            if i == 0 || i == 1 {
                assert!(new_content.is_none());
            } else {
                assert!(new_content.is_some());
            }

            let metadata_payload_id = metadata_payloads[i].get::<&str, Uuid>("id");
            let new_metadata_payload = test_db
                .query_opt(
                    "SELECT * FROM \"metadata_payloads\" WHERE id = $1",
                    &[&metadata_payload_id],
                )
                .await
                .unwrap();
            if i == 0 {
                assert!(new_metadata_payload.is_none());
            } else {
                assert!(new_metadata_payload.is_some());
                assert_eq!(
                    new_metadata_payload
                        .clone()
                        .unwrap()
                        .get::<&str, Uuid>("vault_key_id"),
                    metadata_payloads[i].get::<&str, Uuid>("vault_key_id")
                );
                assert_eq!(
                    new_metadata_payload
                        .clone()
                        .unwrap()
                        .get::<&str, Vec<u8>>("payload"),
                    metadata_payloads[i].get::<&str, Vec<u8>>("payload")
                );
            }

            let content_payload_id = content_payloads[i].get::<&str, Uuid>("id");
            let new_content_payload = test_db
                .query_opt(
                    "SELECT * FROM \"content_payloads\" WHERE id = $1",
                    &[&content_payload_id],
                )
                .await
                .unwrap();
            if i == 0 || i == 1 {
                assert!(new_content_payload.is_none());
            } else {
                assert!(new_content_payload.is_some());
                assert_eq!(
                    new_content_payload
                        .clone()
                        .unwrap()
                        .get::<&str, Uuid>("vault_key_id"),
                    content_payloads[i].get::<&str, Uuid>("vault_key_id")
                );
            }
        }

        let s3_deletion_task = test_db
            .query_opt(
                "SELECT * FROM \"s3_deletion_tasks\" WHERE bucket = $1 AND object_key = $2",
                &[
                    &CONTENT_PAYLOAD_BUCKET,
                    &content_payloads[1].get::<&str, Uuid>("id").to_string(),
                ],
            )
            .await
            .unwrap();
        assert!(s3_deletion_task.is_some());
        assert_eq!(
            content_payloads[0].get::<&str, Uuid>("id"),
            content_payloads[1].get::<&str, Uuid>("id")
        );

        // 削除実行3
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());
            repository.delete_revision(node_id, 2).await.unwrap();
            tx.commit().await.unwrap();
        }
        let node_record = test_db
            .query_opt("SELECT * FROM \"nodes\" WHERE id = $1", &[&node_id])
            .await
            .unwrap();
        assert!(node_record.is_none());
        for i in 0i64..2 {
            let revision_record = test_db
                .query_opt(
                    "SELECT * FROM \"node_revisions\" WHERE node_id = $1 AND serial_number = $2",
                    &[&node_id, &i],
                )
                .await
                .unwrap();
            assert!(revision_record.is_none());

            let content = test_db
                .query_opt(
                    "SELECT * FROM \"contents\" WHERE id = $1",
                    &[&(content_ids[usize::try_from(i).unwrap()])],
                )
                .await
                .unwrap();
            assert!(content.is_none());

            let metadata = test_db
                .query_opt(
                    "SELECT * FROM \"metadata\" WHERE id = $1",
                    &[&(metadata_ids[usize::try_from(i).unwrap()])],
                )
                .await
                .unwrap();
            assert!(metadata.is_none());
        }
    });
}

#[test]
fn delete_all_node_in_vault() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        // 存在確認
        let nodes = test_db
            .query(
                "SELECT * FROM \"nodes\" WHERE vault_id = $1",
                &[&TEST_VAULT_ID],
            )
            .await
            .unwrap();
        assert!(nodes.len() > 0);

        // ノード全削除
        {
            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository =
                ToastyNodeRepository::new(&mut tx, MockS3ClientServiceInterface::new());
            repository
                .delete_all_node_in_vault(TEST_VAULT_ID)
                .await
                .unwrap();
            tx.commit().await.unwrap();
        }

        // 削除確認
        let nodes = test_db
            .query(
                "SELECT * FROM \"nodes\" WHERE vault_id = $1",
                &[&TEST_VAULT_ID],
            )
            .await
            .unwrap();
        assert!(nodes.len() == 0);
    });
}

#[test]
fn get_revisions() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;

        // ノードとリビジョン作成
        let node = {
            let mut s3_client = MockS3ClientServiceInterface::new();
            s3_client.expect_put().returning(|_, _, _| Ok(()));

            let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
            let mut repository = ToastyNodeRepository::new(&mut tx, s3_client);

            let content_payload_id = repository
                .issue_content_payload_id(
                    Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
                    0,
                )
                .await
                .unwrap();
            let node = repository
                .create_node(
                    TEST_VAULT_ID,
                    NodeKind::File,
                    None,
                    TEST_VAULT_KEY_ID,
                    b"metadata".to_vec(),
                    Some((content_payload_id, b"content".to_vec())),
                )
                .await
                .unwrap();

            let _ = repository
                .add_new_revision(
                    node.id,
                    TEST_VAULT_KEY_ID,
                    Some(b"metadata_mod".to_vec()),
                    None,
                )
                .await
                .unwrap();

            let content_payload_id = repository
                .issue_content_payload_id(
                    Uuid::try_parse("00000000-0000-0000-0000-000000000000").unwrap(),
                    0,
                )
                .await
                .unwrap();
            let _ = repository
                .add_new_revision(
                    node.id,
                    TEST_VAULT_KEY_ID,
                    None,
                    Some((content_payload_id, b"content_mod".to_vec())),
                )
                .await
                .unwrap();

            tx.commit().await.unwrap();

            node
        };

        // リビジョンの取得
        let mut repository = ToastyNodeRepository::new(
            test_db.toasty_db().await,
            MockS3ClientServiceInterface::new(),
        );
        let revisions = repository.get_revisions(node.id).await.unwrap();
        assert_eq!(revisions.len(), 3);
        for i in 0..3 {
            assert_eq!(revisions[i].node_id, node.id);
            assert_eq!(revisions[i].serial_number, u64::try_from(i).unwrap());

            let metadata_payloads = &revisions[i].metadata_payloads;
            assert_eq!(metadata_payloads.len(), 1);
            assert_eq!(metadata_payloads[0].vault_key_id, TEST_VAULT_KEY_ID);
            if i == 0 {
                assert_eq!(metadata_payloads[0].payload, b"metadata");
            } else {
                assert_eq!(metadata_payloads[0].payload, b"metadata_mod");
            }

            let content_payloads = &revisions[i].content_payloads;
            assert_eq!(content_payloads.len(), 1);
            assert_eq!(content_payloads[0].vault_key_id, TEST_VAULT_KEY_ID);
        }
    });
}

#[test]
fn get_children_nodes_with_latest_revision() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let mut repository = ToastyNodeRepository::new(
            test_db.toasty_db().await,
            MockS3ClientServiceInterface::new(),
        );

        // 保管庫ルート
        let children = repository
            .get_children_nodes_with_latest_revision(DirectoryTarget::VaultRoot(TEST_VAULT_ID))
            .await
            .unwrap();
        assert_eq!(children.len(), 2);

        // ディレクトリ指定
        let children = repository
            .get_children_nodes_with_latest_revision(DirectoryTarget::DirectoryNode(test_node_id(
                1,
            )))
            .await
            .unwrap();
        assert_eq!(children.len(), 3);
    });
}

#[test]
fn get_children_nodes_with_latest_revision_validation() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let mut repository = ToastyNodeRepository::new(
            test_db.toasty_db().await,
            MockS3ClientServiceInterface::new(),
        );

        // ファイルノードをディレクトリとして指定
        let is_parent_node_is_not_directory_error = repository
            .get_children_nodes_with_latest_revision(DirectoryTarget::DirectoryNode(test_node_id(
                3,
            )))
            .await
            .is_err_and(|err| {
                err == UsecaseError::Validation(ValidationError::ParentNodeIsNotDirectory)
            });
        assert!(is_parent_node_is_not_directory_error);
    });
}

#[test]
fn get_content_payload() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let mut s3_client = MockS3ClientServiceInterface::new();
        s3_client.expect_get().returning(|bucket, object_key| {
            assert_eq!(bucket, CONTENT_PAYLOAD_BUCKET);
            assert_eq!(object_key, test_content_payload_id(6).to_string());
            Ok(ByteStream::from_static(b"content_payload"))
        });

        let mut repository = ToastyNodeRepository::new(test_db.toasty_db().await, s3_client);

        let payload = repository
            .get_content_payload(test_node_id(6), 0, TEST_VAULT_KEY_ID)
            .await
            .unwrap();
        assert_eq!(payload, b"content_payload");
    });
}

#[test]
fn get_content_payload_s3_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let mut s3_client = MockS3ClientServiceInterface::new();
        s3_client
            .expect_get()
            .returning(|_, _| Err(UsecaseError::InternalServerError));

        let mut repository = ToastyNodeRepository::new(test_db.toasty_db().await, s3_client);

        let is_internal_server_error = repository
            .get_content_payload(test_node_id(6), 0, TEST_VAULT_KEY_ID)
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}
