use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::{
        repository::{
            authentication::tests::SEED_TEST_USER_SQL,
            vault::{tests::SEED_TEST_VAULT_SQL, toasty_vault_repository::ToastyVaultRepository},
        },
        test_db::TestDb,
    },
    usecase::{
        error::{DbError, UsecaseError, ValidationError},
        port::persistence::{
            dto::AppDateTime,
            vault::{
                dto::vault_dto::{NodeStructure, VaultStructure},
                vault_repository::{TransactionalVaultRepository, VaultRepository},
            },
        },
    },
};

fn test_content_id(i: u128) -> Uuid {
    assert!(i < 0x1_000000000000);
    Uuid::from_u128(0x11111111_0000_0001_0000_000000000000 + i)
}

fn test_content_payload_id(i: u128) -> Uuid {
    assert!(i < 0x1_000000000000);
    Uuid::from_u128(0x11111111_0000_0002_0000_000000000000 + i)
}

fn test_metadata_id(i: u128) -> Uuid {
    assert!(i < 0x1_000000000000);
    Uuid::from_u128(0x11111111_0000_0003_0000_000000000000 + i)
}

fn test_metadata_payload_id(i: u128) -> Uuid {
    assert!(i < 0x1_000000000000);
    Uuid::from_u128(0x11111111_0000_0004_0000_000000000000 + i)
}

const TEST_VAULT_KEY_ID: Uuid = Uuid::from_u128(0x11111111_0000_0000_0001_000000000000);

async fn seed_test_content_and_metadata(test_db: &mut TestDb, num: u128) {
    assert!(num < 0x1_000000000000);
    for i in 0..12 {
        let content_id = test_content_id(i);
        let content_payload_id = test_content_payload_id(i);
        let metadata_id = test_metadata_id(i);
        let metadata_payload_id = test_metadata_payload_id(i);

        let insert_content_sql = format!(
            "INSERT INTO \"contents\" (\"id\", \"created_at\") VALUES ('{content_id}', '2026-01-01T00:00:00.000000Z');"
        );
        let insert_content_payload_sql = format!(
            "INSERT INTO \"content_payloads\" (\"id\", \"content_id\", \"vault_key_id\", \"num_of_chunks\", \"created_at\") VALUES ('{content_payload_id}', '{content_id}', '{TEST_VAULT_KEY_ID}', 1, '2026-01-01T00:00:00.000000Z');"
        );
        let insert_metadata_sql = format!(
            "INSERT INTO \"metadata\" (\"id\", \"created_at\") VALUES ('{metadata_id}', '2026-01-01T00:00:00.000000Z');"
        );
        let insert_metadata_payload_sql = format!(
            "INSERT INTO \"metadata_payloads\" (\"id\", \"metadata_id\", \"vault_key_id\", \"payload\", \"created_at\") VALUES ('{metadata_payload_id}', '{metadata_id}', '{TEST_VAULT_KEY_ID}', '\\x000000', '2026-01-01T00:00:00.000000Z');"
        );
        test_db.execute_sql(&insert_content_sql).await;
        test_db.execute_sql(&insert_content_payload_sql).await;
        test_db.execute_sql(&insert_metadata_sql).await;
        test_db.execute_sql(&insert_metadata_payload_sql).await;
    }
}

const fn test_node_id(i: u128) -> Uuid {
    Uuid::from_u128(0x11111111_0001_0000_0000_000000000000 + i)
}

const fn test_node_revision_id(i: u128) -> Uuid {
    Uuid::from_u128(0x11111111_0001_0000_0000_000000000000 + i)
}

#[derive(Clone)]
struct TestMetadataPayload {
    pub metadata_id: Uuid,
}

#[derive(Clone)]
struct TestContent {
    pub content_id: Uuid,
}

#[derive(Clone)]
struct TestNodeStructure {
    pub node_id: Uuid,
    pub kind: String,
    pub current_revision_id: Uuid,
    pub current_revision_serial_number: u64,
    pub metadata: Vec<TestMetadataPayload>,
    pub content: Vec<TestContent>,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
    pub children: Vec<TestNodeStructure>,
}

#[derive(Clone)]
struct TestVaultStructure {
    pub nodes: Vec<TestNodeStructure>,
}

const TEST_DATE: DateTime<Utc> = DateTime::<Utc>::from_timestamp_nanos(0);

const TEST_VAULT_ID: Uuid = Uuid::from_u128(0x11111111_0000_0000_0000_000000000000);

fn test_node_structure() -> TestNodeStructure {
    TestNodeStructure {
        node_id: test_node_id(0),
        kind: "directory".to_string(),
        current_revision_id: test_node_revision_id(0),
        current_revision_serial_number: 0,
        metadata: vec![TestMetadataPayload {
            metadata_id: test_metadata_id(0),
        }]
        .to_vec(),
        content: vec![TestContent {
            content_id: test_content_id(0),
        }]
        .to_vec(),
        created_at: TEST_DATE,
        updated_at: TEST_DATE,
        children: vec![
            TestNodeStructure {
                node_id: test_node_id(1),
                kind: "directory".to_string(),
                current_revision_id: test_node_revision_id(1),
                current_revision_serial_number: 0,
                metadata: vec![TestMetadataPayload {
                    metadata_id: test_metadata_id(1),
                }]
                .to_vec(),
                content: vec![TestContent {
                    content_id: test_content_id(1),
                }]
                .to_vec(),
                created_at: TEST_DATE,
                updated_at: TEST_DATE,
                children: vec![
                    TestNodeStructure {
                        node_id: test_node_id(3),
                        kind: "file".to_string(),
                        current_revision_id: test_node_revision_id(3),
                        current_revision_serial_number: 0,
                        metadata: vec![TestMetadataPayload {
                            metadata_id: test_metadata_id(3),
                        }]
                        .to_vec(),
                        content: vec![TestContent {
                            content_id: test_content_id(3),
                        }]
                        .to_vec(),
                        created_at: TEST_DATE,
                        updated_at: TEST_DATE,
                        children: vec![].to_vec(),
                    },
                    TestNodeStructure {
                        node_id: test_node_id(4),
                        kind: "file".to_string(),
                        current_revision_id: test_node_revision_id(4),
                        current_revision_serial_number: 0,
                        metadata: vec![TestMetadataPayload {
                            metadata_id: test_metadata_id(4),
                        }]
                        .to_vec(),
                        content: vec![TestContent {
                            content_id: test_content_id(4),
                        }]
                        .to_vec(),
                        created_at: TEST_DATE,
                        updated_at: TEST_DATE,
                        children: vec![].to_vec(),
                    },
                    TestNodeStructure {
                        node_id: test_node_id(5),
                        kind: "directory".to_string(),
                        current_revision_id: test_node_revision_id(5),
                        current_revision_serial_number: 0,
                        metadata: vec![TestMetadataPayload {
                            metadata_id: test_metadata_id(5),
                        }]
                        .to_vec(),
                        content: vec![TestContent {
                            content_id: test_content_id(5),
                        }]
                        .to_vec(),
                        created_at: TEST_DATE,
                        updated_at: TEST_DATE,
                        children: vec![].to_vec(),
                    },
                ]
                .to_vec(),
            },
            TestNodeStructure {
                node_id: test_node_id(2),
                kind: "file".to_string(),
                current_revision_id: test_node_revision_id(2),
                current_revision_serial_number: 0,
                metadata: vec![TestMetadataPayload {
                    metadata_id: test_metadata_id(2),
                }]
                .to_vec(),
                content: vec![TestContent {
                    content_id: test_content_id(2),
                }]
                .to_vec(),
                created_at: TEST_DATE,
                updated_at: TEST_DATE,
                children: vec![].to_vec(),
            },
        ]
        .to_vec(),
    }
}

fn test_vault_structure() -> TestVaultStructure {
    TestVaultStructure {
        nodes: vec![
            test_node_structure(),
            TestNodeStructure {
                node_id: test_node_id(6),
                kind: "file".to_string(),
                current_revision_id: test_node_revision_id(6),
                current_revision_serial_number: 0,
                metadata: vec![TestMetadataPayload {
                    metadata_id: test_metadata_id(6),
                }]
                .to_vec(),
                content: vec![TestContent {
                    content_id: test_content_id(6),
                }]
                .to_vec(),
                created_at: TEST_DATE,
                updated_at: TEST_DATE,
                children: vec![].to_vec(),
            },
        ]
        .to_vec(),
    }
}

async fn seed_node_structure(
    test_db: &mut TestDb,
    node: TestNodeStructure,
    parent_id: Option<Uuid>,
) {
    let insert_revision_sql = format!(
        "INSERT INTO \"node_revisions\" (\"id\", \"node_id\", \"serial_number\", \"metadata_id\", \"content_id\", \"created_at\") VALUES ('{}', '{}', '{}', '{}', '{}', '{}')",
        node.current_revision_id,
        node.node_id,
        node.current_revision_serial_number,
        node.metadata[0].metadata_id,
        node.content[0].content_id,
        TEST_DATE
    );
    let insert_node_sql = format!(
        "INSERT INTO \"nodes\" (\"id\", \"vault_id\", \"current_revision_id\", \"parent_id\", \"kind\", \"created_at\", \"updated_at\") VALUES ('{}', '{}', '{}', {}, '{}', '{}', '{}')",
        node.node_id,
        TEST_VAULT_ID,
        node.current_revision_id,
        match parent_id {
            Some(parent_id) => format!("'{parent_id}'"),
            None => "null".to_string(),
        },
        node.kind,
        node.created_at,
        node.updated_at
    );
    let insert_sql = format!("BEGIN;{insert_revision_sql};{insert_node_sql};END;");
    test_db.execute_sql(&insert_sql).await;

    for child in node.children {
        Box::pin(seed_node_structure(test_db, child, Some(node.node_id))).await;
    }
}

async fn seed_vault_structure(test_db: &mut TestDb, vault: TestVaultStructure) {
    for node in vault.nodes {
        seed_node_structure(test_db, node, None).await;
    }
}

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
                Uuid::try_parse("00000000-0000-0000-0000-0000000000aa").unwrap(),
                Uuid::try_parse("11111111-0000-0000-0001-000000000000").unwrap(),
            )
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);

        // current_vault_key_id
        let is_query_failed = repository
            .create_vault(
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

        let mut tx = test_db.toasty_db().await.transaction().await.unwrap();
        let mut repository = ToastyVaultRepository::new(&mut tx);

        // owner_user_id
        let is_query_failed = repository
            .update_vault(
                Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                Some(Uuid::try_parse("00000000-0000-0000-0000-0000000000aa").unwrap()), // error
                Some(Uuid::try_parse("11111111-0000-0000-0001-000000000011").unwrap()),
            )
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);

        // current_vault_key_id
        let is_query_failed = repository
            .update_vault(
                Uuid::try_parse("11111111-0000-0000-0000-000000000000").unwrap(),
                Some(Uuid::try_parse("00000000-0000-0000-0000-000000000001").unwrap()),
                Some(Uuid::try_parse("11111111-0000-0000-0001-0000000000aa").unwrap()), // error
            )
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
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

fn assert_eq_node_structure(lhs: &NodeStructure, rhs: &TestNodeStructure) {
    assert_eq!(lhs.children.len(), rhs.children.len());
    for lchild in &lhs.children {
        let rchild = rhs
            .children
            .iter()
            .find(|rchild| rchild.node_id == lchild.node_id)
            .unwrap();
        assert_eq_node_structure(lchild, rchild);
    }
}

fn assert_eq_vault_structure(lhs: &VaultStructure, rhs: &TestVaultStructure) {
    assert_eq!(lhs.nodes.len(), rhs.nodes.len());
    for lnode in &lhs.nodes {
        let rnode = rhs
            .nodes
            .iter()
            .find(|rnode| rnode.node_id == lnode.node_id)
            .unwrap();
        assert_eq_node_structure(&lnode, &rnode);
    }
}

#[test]
fn get_vault_structure() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut test_db = TestDb::new().await;
        test_db.execute_sql(SEED_TEST_USER_SQL).await;
        test_db.execute_sql(SEED_TEST_VAULT_SQL).await;
        seed_test_content_and_metadata(&mut test_db, 0x100).await;
        seed_vault_structure(&mut test_db, test_vault_structure()).await;

        let mut repository = ToastyVaultRepository::new(test_db.toasty_db().await);
        let vault_structure = repository.get_vault_structure(TEST_VAULT_ID).await.unwrap();
        assert_eq_vault_structure(&vault_structure, &test_vault_structure());
    });
}
