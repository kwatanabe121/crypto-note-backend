use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::test_db::TestDb,
    usecase::port::persistence::{
        dto::AppDateTime,
        vault::dto::vault_dto::{NodeStructure, VaultStructure},
    },
};

pub mod toasty_node_repository;
pub mod toasty_vault_key_repository;
pub mod toasty_vault_repository;

pub const SEED_TEST_VAULT_SQL: &'static str = include_str!("seed_test_vault.sql");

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

pub const fn test_node_id(i: u128) -> Uuid {
    Uuid::from_u128(0x11111111_0005_0000_0000_000000000000 + i)
}

pub const fn test_node_revision_id(i: u128) -> Uuid {
    Uuid::from_u128(0x11111111_0006_0000_0000_000000000000 + i)
}

#[derive(Clone)]
pub struct TestNodeStructure {
    pub node_id: Uuid,
    pub kind: String,
    pub current_revision_id: Uuid,
    pub current_revision_serial_number: u64,
    pub metadata_id: Uuid,
    pub metadata_payload_id: Uuid,
    pub content_id: Uuid,
    pub content_payload_id: Uuid,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
    pub children: Vec<TestNodeStructure>,
}

#[derive(Clone)]
pub struct TestVaultStructure {
    pub nodes: Vec<TestNodeStructure>,
}

const TEST_DATE: DateTime<Utc> = DateTime::<Utc>::from_timestamp_nanos(0);

const TEST_VAULT_ID: Uuid = Uuid::from_u128(0x11111111_0000_0000_0000_000000000000);

pub fn test_node_structure() -> TestNodeStructure {
    TestNodeStructure {
        node_id: test_node_id(0),
        kind: "directory".to_string(),
        current_revision_id: test_node_revision_id(0),
        current_revision_serial_number: 0,
        metadata_id: test_metadata_id(0),
        metadata_payload_id: test_metadata_payload_id(0),
        content_id: test_content_id(0),
        content_payload_id: test_content_payload_id(0),
        created_at: TEST_DATE,
        updated_at: TEST_DATE,
        children: vec![
            TestNodeStructure {
                node_id: test_node_id(1),
                kind: "directory".to_string(),
                current_revision_id: test_node_revision_id(1),
                current_revision_serial_number: 0,
                metadata_id: test_metadata_id(1),
                metadata_payload_id: test_metadata_payload_id(1),
                content_id: test_content_id(1),
                content_payload_id: test_content_payload_id(1),
                created_at: TEST_DATE,
                updated_at: TEST_DATE,
                children: vec![
                    TestNodeStructure {
                        node_id: test_node_id(3),
                        kind: "file".to_string(),
                        current_revision_id: test_node_revision_id(3),
                        current_revision_serial_number: 0,
                        metadata_id: test_metadata_id(3),
                        metadata_payload_id: test_metadata_payload_id(3),
                        content_id: test_content_id(3),
                        content_payload_id: test_content_payload_id(3),
                        created_at: TEST_DATE,
                        updated_at: TEST_DATE,
                        children: vec![].to_vec(),
                    },
                    TestNodeStructure {
                        node_id: test_node_id(4),
                        kind: "file".to_string(),
                        current_revision_id: test_node_revision_id(4),
                        current_revision_serial_number: 0,
                        metadata_id: test_metadata_id(4),
                        content_id: test_content_id(4),
                        metadata_payload_id: test_metadata_payload_id(4),
                        content_payload_id: test_content_payload_id(4),
                        created_at: TEST_DATE,
                        updated_at: TEST_DATE,
                        children: vec![].to_vec(),
                    },
                    TestNodeStructure {
                        node_id: test_node_id(5),
                        kind: "directory".to_string(),
                        current_revision_id: test_node_revision_id(5),
                        current_revision_serial_number: 0,
                        metadata_id: test_metadata_id(5),
                        content_id: test_content_id(5),
                        metadata_payload_id: test_metadata_payload_id(5),
                        content_payload_id: test_content_payload_id(5),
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
                metadata_id: test_metadata_id(2),
                content_id: test_content_id(2),
                metadata_payload_id: test_metadata_payload_id(2),
                content_payload_id: test_content_payload_id(2),
                created_at: TEST_DATE,
                updated_at: TEST_DATE,
                children: vec![].to_vec(),
            },
        ]
        .to_vec(),
    }
}

pub fn test_vault_structure() -> TestVaultStructure {
    TestVaultStructure {
        nodes: vec![
            test_node_structure(),
            TestNodeStructure {
                node_id: test_node_id(6),
                kind: "file".to_string(),
                current_revision_id: test_node_revision_id(6),
                current_revision_serial_number: 0,
                metadata_id: test_metadata_id(6),
                content_id: test_content_id(6),
                metadata_payload_id: test_metadata_payload_id(6),
                content_payload_id: test_content_payload_id(6),
                created_at: TEST_DATE,
                updated_at: TEST_DATE,
                children: vec![].to_vec(),
            },
        ]
        .to_vec(),
    }
}

pub async fn seed_node_structure(
    test_db: &mut TestDb,
    node: TestNodeStructure,
    parent_id: Option<Uuid>,
) {
    let insert_revision_sql = format!(
        "INSERT INTO \"node_revisions\" (\"id\", \"node_id\", \"serial_number\", \"metadata_id\", \"content_id\", \"created_at\") VALUES ('{}', '{}', '{}', '{}', '{}', '{}')",
        node.current_revision_id,
        node.node_id,
        node.current_revision_serial_number,
        node.metadata_id,
        node.content_id,
        TEST_DATE
    );
    let insert_node_sql = format!(
        "INSERT INTO \"nodes\" (\"id\", \"vault_id\", \"parent_id\", \"kind\", \"created_at\", \"updated_at\") VALUES ('{}', '{}', {}, '{}', '{}', '{}')",
        node.node_id,
        TEST_VAULT_ID,
        match parent_id {
            Some(parent_id) => format!("'{parent_id}'"),
            None => "null".to_string(),
        },
        node.kind,
        node.created_at,
        node.updated_at
    );

    let insert_content_sql = format!(
        "INSERT INTO \"contents\" (\"id\", \"node_id\", \"created_at\") VALUES ('{}', '{}', '{}');",
        node.content_id, node.node_id, TEST_DATE
    );
    let insert_content_payload_sql = format!(
        "INSERT INTO \"content_payloads\" (\"id\", \"content_id\", \"vault_key_id\", \"payload_size\", \"created_at\") VALUES ('{}', '{}', '{}', 1, '{}');",
        node.content_payload_id, node.content_id, TEST_VAULT_KEY_ID, TEST_DATE
    );
    let insert_metadata_sql = format!(
        "INSERT INTO \"metadata\" (\"id\", \"node_id\", \"created_at\") VALUES ('{}', '{}', '{}');",
        node.metadata_id, node.node_id, TEST_DATE
    );
    let insert_metadata_payload_sql = format!(
        "INSERT INTO \"metadata_payloads\" (\"id\", \"metadata_id\", \"vault_key_id\", \"payload\", \"payload_size\", \"created_at\") VALUES ('{}', '{}', '{}', '\\x000000', 1, '{}');",
        node.metadata_payload_id, node.metadata_id, TEST_VAULT_KEY_ID, TEST_DATE
    );

    let insert_sql = format!(
        "BEGIN;{insert_node_sql};{insert_content_sql};{insert_content_payload_sql};{insert_metadata_sql};{insert_metadata_payload_sql};{insert_revision_sql};END;"
    );
    test_db.execute_sql(&insert_sql).await;

    for child in node.children {
        Box::pin(seed_node_structure(test_db, child, Some(node.node_id))).await;
    }
}

pub async fn seed_vault_structure(test_db: &mut TestDb, vault: TestVaultStructure) {
    for node in vault.nodes {
        seed_node_structure(test_db, node, None).await;
    }
}

pub fn assert_eq_node_structure(lhs: &NodeStructure, rhs: &TestNodeStructure) {
    assert_eq!(lhs.children.len(), rhs.children.len());
    for lchild in &lhs.children {
        let rchild = rhs
            .children
            .iter()
            .find(|rchild| rchild.node_id == lchild.node_id)
            .unwrap();
        assert_eq_node_structure(lchild, rchild);
    }
    assert_eq!(lhs.node_id, rhs.node_id);
    assert_eq!(lhs.kind.to_string(), rhs.kind);
    assert_eq!(lhs.current_revision_id, rhs.current_revision_id);
    assert_eq!(
        lhs.current_revision_serial_number,
        rhs.current_revision_serial_number
    );
}

pub fn assert_eq_vault_structure(lhs: &VaultStructure, rhs: &TestVaultStructure) {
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
