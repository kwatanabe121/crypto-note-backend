use std::sync::{Arc, Mutex};

use chrono::Utc;
use uuid::Uuid;

use crate::usecase::{
    error::{DbError, UsecaseError},
    port::{
        persistence::vault::dto::{
            node_dto::NodeKind,
            vault_dto::{NodeStructure, Vault, VaultStructure},
            vault_key_dto::{VaultKey, VaultKeyWrap},
        },
        service::vault_service::VaultServiceInterface,
    },
    service::{
        mock_repository::MockRepository, test_transaction_runner::TestTransactionRunner,
        vault_service::VaultService,
    },
};

#[test]
fn create_vault() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let vault_id = Arc::new(Mutex::new((None::<Uuid>, None::<Uuid>)));

        let vault_id_to_vault_key_rep = vault_id.clone();
        let vault_key_id = Uuid::now_v7();
        let vault_key_wrap_id = Uuid::now_v7();
        vault_service
            .transaction
            .repository
            .trn_vault_key
            .expect_create_vault_key()
            .returning(
                move |vault_id, vault_name, wrapper_user_master_key_id, key_wrap| {
                    vault_id_to_vault_key_rep.lock().unwrap().0 = Some(vault_id);
                    Ok((
                        VaultKey {
                            id: vault_key_id,
                            vault_id,
                            vault_name,
                            created_at: Utc::now(),
                        },
                        VaultKeyWrap {
                            id: vault_key_wrap_id,
                            vault_key_id,
                            wrapper_user_master_key_id,
                            key_wrap,
                            created_at: Utc::now(),
                        },
                    ))
                },
            );

        let vault_id_to_vault_rep = vault_id.clone();
        vault_service
            .transaction
            .repository
            .vault
            .expect_create_vault()
            .returning(move |vault_id, user_id, vault_key_id| {
                vault_id_to_vault_rep.lock().unwrap().1 = Some(vault_id);
                Ok(Vault {
                    id: vault_id,
                    owner_user_id: user_id,
                    current_vault_key_id: vault_key_id,
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        // テスト実行
        let vault = vault_service
            .create_vault(
                b"vault_name".to_vec(),
                b"vault_key_wrap".to_vec(),
                Uuid::now_v7(),
                Uuid::now_v7(),
            )
            .await
            .unwrap();

        let vault_id = vault_id.lock().unwrap().to_owned();
        assert_eq!(vault_id.0.unwrap(), vault_id.1.unwrap());
        assert_eq!(vault_id.1.unwrap(), vault.id);
    });
}

#[test]
fn create_vault_failed_to_create_vault_key() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .transaction
            .repository
            .trn_vault_key
            .expect_create_vault_key()
            .returning(|_, _, _, _| Err(UsecaseError::Db(DbError::QueryFailed)));

        vault_service
            .transaction
            .repository
            .vault
            .expect_create_vault()
            .never();

        // テスト実行
        let is_query_failed = vault_service
            .create_vault(
                b"vault_name".to_vec(),
                b"vault_key_wrap".to_vec(),
                Uuid::now_v7(),
                Uuid::now_v7(),
            )
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn create_vault_failed_to_create_vault() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .transaction
            .repository
            .trn_vault_key
            .expect_create_vault_key()
            .returning(
                move |vault_id, vault_name, wrapper_user_master_key_id, key_wrap| {
                    let vault_key_id = Uuid::now_v7();
                    Ok((
                        VaultKey {
                            id: vault_key_id,
                            vault_id,
                            vault_name,
                            created_at: Utc::now(),
                        },
                        VaultKeyWrap {
                            id: Uuid::now_v7(),
                            vault_key_id,
                            wrapper_user_master_key_id,
                            key_wrap,
                            created_at: Utc::now(),
                        },
                    ))
                },
            );

        vault_service
            .transaction
            .repository
            .vault
            .expect_create_vault()
            .returning(|_, _, _| Err(UsecaseError::Db(DbError::QueryFailed)));

        // テスト実行
        let is_query_failed = vault_service
            .create_vault(
                b"vault_name".to_vec(),
                b"vault_key_wrap".to_vec(),
                Uuid::now_v7(),
                Uuid::now_v7(),
            )
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

fn assert_eq_node_structure(lhs: &NodeStructure, rhs: &NodeStructure) {
    assert_eq!(lhs.node_id, rhs.node_id);
    assert_eq!(lhs.kind, rhs.kind);
    assert_eq!(lhs.current_revision_id, rhs.current_revision_id);
    assert_eq!(
        lhs.current_revision_serial_number,
        rhs.current_revision_serial_number
    );
    assert_eq!(lhs.metadata_payload, rhs.metadata_payload);
    assert_eq!(lhs.current_vault_key_id, rhs.current_vault_key_id);
    assert_eq!(lhs.created_at, rhs.created_at);
    assert_eq!(lhs.updated_at, rhs.updated_at);
    assert_eq!(lhs.children.len(), rhs.children.len());
    for lchild in &lhs.children {
        let rchild = lhs
            .children
            .iter()
            .find(|rchild| rchild.node_id == lchild.node_id)
            .unwrap();
        assert_eq_node_structure(lchild, rchild);
    }
}

fn assert_eq_vault_structure(lhs: &VaultStructure, rhs: &VaultStructure) {
    assert_eq!(lhs.vault_id, rhs.vault_id);
    assert_eq!(lhs.nodes.len(), rhs.nodes.len());
    for lnode in &lhs.nodes {
        let rnode = rhs
            .nodes
            .iter()
            .find(|original_node| original_node.node_id == lnode.node_id)
            .unwrap();
        assert_eq_node_structure(&lnode, rnode);
    }
}

#[test]
fn get_vault_structure() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let original_vault_id = Uuid::now_v7();
        let original_vault_structure = VaultStructure {
            vault_id: original_vault_id,
            nodes: vec![NodeStructure {
                node_id: Uuid::now_v7(),
                kind: NodeKind::File,
                current_revision_id: Uuid::now_v7(),
                current_revision_serial_number: 1,
                metadata_payload: Some(b"metadat_payload".to_vec()),
                current_vault_key_id: Uuid::now_v7(),
                children: Vec::new(),
                created_at: Utc::now(),
                updated_at: Some(Utc::now()),
            }],
        };
        let original_vault_structure_clone = original_vault_structure.clone();
        vault_service
            .repository
            .vault
            .expect_get_vault_structure()
            .returning(move |vault_id| {
                assert_eq!(vault_id, original_vault_id);
                Ok(original_vault_structure_clone.clone())
            });

        let vault_structure = vault_service
            .get_vault_structure(original_vault_id)
            .await
            .unwrap();
        assert_eq_vault_structure(&vault_structure, &original_vault_structure);
    });
}

#[test]
fn get_vault_structure_fail() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .repository
            .vault
            .expect_get_vault_structure()
            .returning(|_| Err(UsecaseError::Db(DbError::QueryFailed)));

        let is_query_failed = vault_service
            .get_vault_structure(Uuid::now_v7())
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}
