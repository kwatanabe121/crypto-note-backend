use std::sync::{Arc, Mutex};

use chrono::Utc;
use uuid::Uuid;

use crate::{
    usecase::{
        error::{DbError, UsecaseError, VerificationError},
        port::{
            persistence::vault::dto::{
                node_dto::{
                    ContentPayload, DirectoryTarget, LatestNodeRevision, MetadataPayload, Node,
                    NodeKind, NodeRevision,
                },
                vault_dto::Vault,
                vault_key_dto::{VaultKey, VaultKeyWrap},
            },
            service::vault_service::VaultServiceInterface,
        },
        service::{
            mock_repository::MockRepository, test_transaction_runner::TestTransactionRunner,
            vault_service::VaultService,
        },
    },
    utility::rand::generate_random_bytes,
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
            .once()
            .returning(
                move |vault_id,
                      vault_name,
                      sign_key_seed_wrap,
                      _,
                      wrapper_user_master_key_id,
                      key_wrap| {
                    vault_id_to_vault_key_rep.lock().unwrap().0 = Some(vault_id);
                    Ok((
                        VaultKey {
                            id: vault_key_id,
                            vault_id,
                            vault_name,
                            sign_key_seed_wrap,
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

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        let vault_id_to_vault_rep = vault_id.clone();
        vault_service
            .transaction
            .repository
            .vault
            .expect_create_vault()
            .once()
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
                b"sign_key_seed_wrap".to_vec(),
                b"sign_public_key".to_vec(),
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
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
            .once()
            .returning(|_, _, _, _, _, _| Err(UsecaseError::Db(DbError::QueryFailed)));

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .never();

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .never();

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
                b"sign_key_seed_wrap".to_vec(),
                b"sign_public_key".to_vec(),
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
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
            .once()
            .returning(
                move |vault_id,
                      vault_name,
                      sign_key_seed_wrap,
                      _,
                      wrapper_user_master_key_id,
                      key_wrap| {
                    let vault_key_id = Uuid::now_v7();
                    Ok((
                        VaultKey {
                            id: vault_key_id,
                            vault_id,
                            vault_name,
                            sign_key_seed_wrap,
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
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        vault_service
            .transaction
            .repository
            .vault
            .expect_create_vault()
            .once()
            .returning(|_, _, _| Err(UsecaseError::Db(DbError::QueryFailed)));

        // テスト実行
        let is_query_failed = vault_service
            .create_vault(
                b"vault_name".to_vec(),
                b"sign_key_seed_wrap".to_vec(),
                b"sign_public_key".to_vec(),
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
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
fn get_node_with_latest_revision() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let latest_node_revision_to_be_returned = LatestNodeRevision {
            node_id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            vault_key_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: NodeKind::File,
            created_at: Utc::now(),
            updated_at: Some(Utc::now()),
            serial_number: 113,
            metadata_payload: Some(b"metadata_payload".to_vec()),
        };

        let latest_node_revision_to_be_returned_clone = latest_node_revision_to_be_returned.clone();
        vault_service
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .once()
            .returning(move |_| Ok(latest_node_revision_to_be_returned_clone.clone()));

        // テスト実行
        let latest_node_revision = vault_service
            .get_node_with_latest_revision(Uuid::now_v7())
            .await
            .unwrap();
        assert_eq!(latest_node_revision, latest_node_revision_to_be_returned);
    });
}

#[test]
fn get_node_with_latest_revision_fail() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .once()
            .returning(move |_| Err(UsecaseError::InternalServerError));

        // テスト実行
        let is_internal_server_error = vault_service
            .get_node_with_latest_revision(Uuid::now_v7())
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn get_directory_content() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let directory_to_repository = Arc::new(Mutex::new(None::<DirectoryTarget>));
        let original_directory_content = vec![LatestNodeRevision {
            node_id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            vault_key_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: NodeKind::File,
            created_at: Utc::now(),
            updated_at: Some(Utc::now()),
            serial_number: 54,
            metadata_payload: Some(b"metadata_payload".to_vec()),
        }]
        .to_vec();

        let directory_to_node_repository = directory_to_repository.clone();
        let original_directory_content_clone = original_directory_content.clone();
        vault_service
            .repository
            .node
            .expect_get_children_nodes_with_latest_revision()
            .once()
            .returning(move |directory| {
                let mut guard = directory_to_node_repository.lock().unwrap();
                *guard = Some(directory);
                Ok(original_directory_content_clone.clone())
            });

        // テスト実行
        let directory = DirectoryTarget::DirectoryNode(Uuid::now_v7());
        let directory_content = vault_service
            .get_children_nodes_with_latest_revision(directory)
            .await
            .unwrap();

        assert_eq!(directory_content, original_directory_content);
    });
}

#[test]
fn get_directory_content_fail() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .repository
            .node
            .expect_get_children_nodes_with_latest_revision()
            .once()
            .returning(|_| Err(UsecaseError::InternalServerError));

        // テスト実行
        let directory = DirectoryTarget::DirectoryNode(Uuid::now_v7());
        let is_internal_server_error = vault_service
            .get_children_nodes_with_latest_revision(directory)
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn get_content_payload() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let node_id_to_be_passed = Uuid::now_v7();
        let serial_number_to_be_passed = 13;
        let vault_key_id_to_be_passed = Uuid::now_v7();

        vault_service
            .repository
            .node
            .expect_get_content_payload()
            .once()
            .returning(move |node_id, serial_number, vault_key_id| {
                assert_eq!(node_id, node_id_to_be_passed);
                assert_eq!(serial_number, serial_number_to_be_passed);
                assert_eq!(vault_key_id, vault_key_id_to_be_passed);
                Ok(b"content_payload".to_vec())
            });

        let content_payload = vault_service
            .get_content_payload(
                node_id_to_be_passed,
                serial_number_to_be_passed,
                vault_key_id_to_be_passed,
            )
            .await
            .unwrap();
        assert_eq!(content_payload, b"content_payload");
    });
}

#[test]
fn get_content_payload_fail() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .repository
            .node
            .expect_get_content_payload()
            .once()
            .returning(|_, _, _| Err(UsecaseError::InternalServerError));

        let is_internal_server_error = vault_service
            .get_content_payload(Uuid::now_v7(), 11, Uuid::now_v7())
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn delete_vault() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .repository
            .vault
            .expect_get_vault()
            .once()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        let vault_id_to_node_repository = Arc::new(Mutex::new(None::<Uuid>));
        let vault_id_to_vault_repository = Arc::new(Mutex::new(None::<Uuid>));

        let vault_id_to_node_repository_clone = vault_id_to_node_repository.clone();
        vault_service
            .transaction
            .repository
            .trn_node
            .expect_delete_all_node_in_vault()
            .once()
            .returning(move |vault_id| {
                let mut guard = vault_id_to_node_repository_clone.lock().unwrap();
                *guard = Some(vault_id);
                Ok(())
            });

        let vault_id_to_vault_repository_clone = vault_id_to_vault_repository.clone();
        vault_service
            .transaction
            .repository
            .trn_vault
            .expect_delete_vault()
            .once()
            .returning(move |vault_id| {
                let mut guard = vault_id_to_vault_repository_clone.lock().unwrap();
                *guard = Some(vault_id);
                Ok(())
            });

        vault_service
            .delete_vault(
                Uuid::now_v7(),
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .unwrap();
        let vault_id_to_node_repository = vault_id_to_node_repository.lock().unwrap().unwrap();
        let vault_id_to_vault_repository = vault_id_to_vault_repository.lock().unwrap().unwrap();
        assert_eq!(vault_id_to_node_repository, vault_id_to_vault_repository);
    });
}

#[test]
fn delete_vault_failed_to_verify_sign() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .repository
            .vault
            .expect_get_vault()
            .once()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| {
                Err(UsecaseError::Verification(
                    VerificationError::FailedToVerifySignature,
                ))
            });

        vault_service
            .transaction
            .repository
            .trn_node
            .expect_delete_all_node_in_vault()
            .never();

        vault_service
            .transaction
            .repository
            .trn_vault
            .expect_delete_vault()
            .never();

        let is_failed_to_verify_error = vault_service
            .delete_vault(
                Uuid::now_v7(),
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .is_err_and(|err| {
                err == UsecaseError::Verification(VerificationError::FailedToVerifySignature)
            });
        assert!(is_failed_to_verify_error);
    });
}
#[test]
fn delete_vault_failed_to_delete_nodes() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .repository
            .vault
            .expect_get_vault()
            .once()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        vault_service
            .transaction
            .repository
            .trn_node
            .expect_delete_all_node_in_vault()
            .once()
            .returning(|_| Err(UsecaseError::InternalServerError));

        vault_service
            .transaction
            .repository
            .trn_vault
            .expect_delete_vault()
            .never();

        let is_internal_server_error = vault_service
            .delete_vault(
                Uuid::now_v7(),
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn delete_vault_failed_to_delete_vault() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .repository
            .vault
            .expect_get_vault()
            .once()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        vault_service
            .transaction
            .repository
            .trn_node
            .expect_delete_all_node_in_vault()
            .once()
            .returning(|_| Ok(()));

        vault_service
            .transaction
            .repository
            .trn_vault
            .expect_delete_vault()
            .once()
            .returning(|_| Err(UsecaseError::InternalServerError));

        let is_internal_server_error = vault_service
            .delete_vault(
                Uuid::now_v7(),
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn create_file_node() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .repository
            .vault
            .expect_get_vault()
            .once()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        let content_payload_id_to_be_issued = Uuid::now_v7();
        vault_service
            .repository
            .node
            .expect_issue_content_payload_id()
            .once()
            .returning(move |_, _| Ok(content_payload_id_to_be_issued));

        let node_to_be_returned = Node {
            id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: "test_kind".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let vault_id_to_be_passed = Uuid::now_v7();
        let kind_to_be_passed = NodeKind::File;
        let parent_id_to_be_passed = Some(Uuid::now_v7());
        let vault_key_id_to_be_passed = Uuid::now_v7();
        let metadata_to_be_passed = generate_random_bytes(23).unwrap();
        let content_payload_to_be_passed = generate_random_bytes(11).unwrap();

        let node_to_be_returned_clone = node_to_be_returned.clone();
        let metadata_to_be_passed_clone = metadata_to_be_passed.clone();
        let content_payload_to_be_passed_clone = content_payload_to_be_passed.clone();
        vault_service
            .transaction
            .repository
            .trn_node
            .expect_create_node()
            .once()
            .returning(
                move |vault_id, kind, parent_id, vault_key_id, metadata, content| {
                    assert_eq!(vault_id, vault_id_to_be_passed);
                    assert_eq!(kind, kind_to_be_passed);
                    assert_eq!(parent_id, parent_id_to_be_passed);
                    assert_eq!(vault_key_id, vault_key_id_to_be_passed);
                    assert_eq!(metadata, metadata_to_be_passed_clone);
                    let (content_payload_id, content_payload) = content.unwrap();
                    assert_eq!(content_payload_id, content_payload_id_to_be_issued);
                    assert_eq!(content_payload, content_payload_to_be_passed_clone);

                    Ok(node_to_be_returned_clone.clone())
                },
            );

        // テスト実行
        let node = vault_service
            .create_node(
                vault_id_to_be_passed,
                kind_to_be_passed,
                parent_id_to_be_passed,
                vault_key_id_to_be_passed,
                metadata_to_be_passed,
                Some(content_payload_to_be_passed),
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .unwrap();
        assert_eq!(node, node_to_be_returned);
    });
}

#[test]
fn create_directory_node() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .repository
            .node
            .expect_issue_content_payload_id()
            .never();

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        vault_service
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .returning(|_| {
                Ok(LatestNodeRevision {
                    node_id: Uuid::now_v7(),
                    vault_id: Uuid::now_v7(),
                    vault_key_id: Uuid::now_v7(),
                    parent_id: Some(Uuid::now_v7()),
                    kind: NodeKind::File,
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                    serial_number: 111,
                    metadata_payload: Some(b"metadata".to_vec()),
                })
            });
        vault_service
            .repository
            .vault
            .expect_get_vault()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        let node_to_be_returned = Node {
            id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: "test_kind".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let vault_id_to_be_passed = Uuid::now_v7();
        let kind_to_be_passed = NodeKind::Directory;
        let parent_id_to_be_passed = Some(Uuid::now_v7());
        let vault_key_id_to_be_passed = Uuid::now_v7();
        let metadata_to_be_passed = generate_random_bytes(23).unwrap();

        let node_to_be_returned_clone = node_to_be_returned.clone();
        let metadata_to_be_passed_clone = metadata_to_be_passed.clone();
        vault_service
            .transaction
            .repository
            .trn_node
            .expect_create_node()
            .once()
            .returning(
                move |vault_id, kind, parent_id, vault_key_id, metadata, content| {
                    assert_eq!(vault_id, vault_id_to_be_passed);
                    assert_eq!(kind, kind_to_be_passed);
                    assert_eq!(parent_id, parent_id_to_be_passed);
                    assert_eq!(vault_key_id, vault_key_id_to_be_passed);
                    assert_eq!(metadata, metadata_to_be_passed_clone);
                    assert!(content.is_none());

                    Ok(node_to_be_returned_clone.clone())
                },
            );

        // テスト実行
        let node = vault_service
            .create_node(
                vault_id_to_be_passed,
                kind_to_be_passed,
                parent_id_to_be_passed,
                vault_key_id_to_be_passed,
                metadata_to_be_passed,
                None,
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .unwrap();
        assert_eq!(node, node_to_be_returned);
    });
}

#[test]
fn update_node_metadata_and_content() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let content_payload_id_to_be_issued = Uuid::now_v7();

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        vault_service
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .returning(|_| {
                Ok(LatestNodeRevision {
                    node_id: Uuid::now_v7(),
                    vault_id: Uuid::now_v7(),
                    vault_key_id: Uuid::now_v7(),
                    parent_id: Some(Uuid::now_v7()),
                    kind: NodeKind::File,
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                    serial_number: 111,
                    metadata_payload: Some(b"metadata".to_vec()),
                })
            });
        vault_service
            .repository
            .vault
            .expect_get_vault()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });
        vault_service
            .repository
            .node
            .expect_issue_content_payload_id()
            .once()
            .returning(move |_, _| Ok(content_payload_id_to_be_issued));

        let latest_node_revision_to_be_returned = LatestNodeRevision {
            node_id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            vault_key_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: NodeKind::File,
            created_at: Utc::now(),
            updated_at: Some(Utc::now()),
            serial_number: 154,
            metadata_payload: Some(b"metadata_payload".to_vec()),
        };

        let node_id_to_be_passed = Uuid::now_v7();
        let vault_key_id_to_be_passed = Uuid::now_v7();
        let metadata_payload_to_be_passed = generate_random_bytes(43).unwrap();
        let content_payload_to_be_passed = generate_random_bytes(47).unwrap();

        let latest_node_revision_to_be_returned_clone = latest_node_revision_to_be_returned.clone();
        let metadata_payload_to_be_passed_clone = metadata_payload_to_be_passed.clone();
        let content_payload_to_be_passed_clone = content_payload_to_be_passed.clone();
        vault_service
            .transaction
            .repository
            .trn_node
            .expect_add_new_revision()
            .once()
            .returning(move |node_id, vault_key_id, metadata, content| {
                assert_eq!(node_id, node_id_to_be_passed);
                assert_eq!(vault_key_id, vault_key_id_to_be_passed);
                assert_eq!(metadata, Some(metadata_payload_to_be_passed_clone.clone()));
                assert_eq!(
                    content,
                    Some((
                        content_payload_id_to_be_issued,
                        content_payload_to_be_passed_clone.clone()
                    ))
                );

                Ok(latest_node_revision_to_be_returned_clone.clone())
            });

        let latest_node_revision = vault_service
            .add_new_revision(
                node_id_to_be_passed,
                vault_key_id_to_be_passed,
                Some(metadata_payload_to_be_passed),
                Some(content_payload_to_be_passed),
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .unwrap();
        assert_eq!(latest_node_revision, latest_node_revision_to_be_returned);
    });
}

#[test]
fn update_node_content_only() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let content_payload_id_to_be_issued = Uuid::now_v7();

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        vault_service
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .returning(|_| {
                Ok(LatestNodeRevision {
                    node_id: Uuid::now_v7(),
                    vault_id: Uuid::now_v7(),
                    vault_key_id: Uuid::now_v7(),
                    parent_id: Some(Uuid::now_v7()),
                    kind: NodeKind::File,
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                    serial_number: 111,
                    metadata_payload: Some(b"metadata".to_vec()),
                })
            });
        vault_service
            .repository
            .vault
            .expect_get_vault()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });
        vault_service
            .repository
            .node
            .expect_issue_content_payload_id()
            .once()
            .returning(move |_, _| Ok(content_payload_id_to_be_issued));

        let latest_node_revision_to_be_returned = LatestNodeRevision {
            node_id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            vault_key_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: NodeKind::File,
            created_at: Utc::now(),
            updated_at: Some(Utc::now()),
            serial_number: 154,
            metadata_payload: Some(b"metadata_payload".to_vec()),
        };

        let node_id_to_be_passed = Uuid::now_v7();
        let vault_key_id_to_be_passed = Uuid::now_v7();
        let content_payload_to_be_passed = generate_random_bytes(47).unwrap();

        let latest_node_revision_to_be_returned_clone = latest_node_revision_to_be_returned.clone();
        let content_payload_to_be_passed_clone = content_payload_to_be_passed.clone();
        vault_service
            .transaction
            .repository
            .trn_node
            .expect_add_new_revision()
            .once()
            .returning(move |node_id, vault_key_id, metadata, content| {
                assert_eq!(node_id, node_id_to_be_passed);
                assert_eq!(vault_key_id, vault_key_id_to_be_passed);
                assert_eq!(metadata, None);
                assert_eq!(
                    content,
                    Some((
                        content_payload_id_to_be_issued,
                        content_payload_to_be_passed_clone.clone()
                    ))
                );

                Ok(latest_node_revision_to_be_returned_clone.clone())
            });

        let latest_node_revision = vault_service
            .add_new_revision(
                node_id_to_be_passed,
                vault_key_id_to_be_passed,
                None,
                Some(content_payload_to_be_passed),
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .unwrap();
        assert_eq!(latest_node_revision, latest_node_revision_to_be_returned);
    });
}

#[test]
fn update_node_metadata_only() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        vault_service
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .returning(|_| {
                Ok(LatestNodeRevision {
                    node_id: Uuid::now_v7(),
                    vault_id: Uuid::now_v7(),
                    vault_key_id: Uuid::now_v7(),
                    parent_id: Some(Uuid::now_v7()),
                    kind: NodeKind::File,
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                    serial_number: 111,
                    metadata_payload: Some(b"metadata".to_vec()),
                })
            });
        vault_service
            .repository
            .vault
            .expect_get_vault()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });
        vault_service
            .repository
            .node
            .expect_issue_content_payload_id()
            .never();

        let latest_node_revision_to_be_returned = LatestNodeRevision {
            node_id: Uuid::now_v7(),
            vault_id: Uuid::now_v7(),
            vault_key_id: Uuid::now_v7(),
            parent_id: Some(Uuid::now_v7()),
            kind: NodeKind::File,
            created_at: Utc::now(),
            updated_at: Some(Utc::now()),
            serial_number: 154,
            metadata_payload: Some(b"metadata_payload".to_vec()),
        };

        let node_id_to_be_passed = Uuid::now_v7();
        let vault_key_id_to_be_passed = Uuid::now_v7();
        let metadata_payload_to_be_passed = generate_random_bytes(43).unwrap();

        let latest_node_revision_to_be_returned_clone = latest_node_revision_to_be_returned.clone();
        let metadata_payload_to_be_passed_clone = metadata_payload_to_be_passed.clone();
        vault_service
            .transaction
            .repository
            .trn_node
            .expect_add_new_revision()
            .once()
            .returning(move |node_id, vault_key_id, metadata, content| {
                assert_eq!(node_id, node_id_to_be_passed);
                assert_eq!(vault_key_id, vault_key_id_to_be_passed);
                assert_eq!(metadata, Some(metadata_payload_to_be_passed_clone.clone()));
                assert_eq!(content, None);

                Ok(latest_node_revision_to_be_returned_clone.clone())
            });

        let latest_node_revision = vault_service
            .add_new_revision(
                node_id_to_be_passed,
                vault_key_id_to_be_passed,
                Some(metadata_payload_to_be_passed),
                None,
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .unwrap();
        assert_eq!(latest_node_revision, latest_node_revision_to_be_returned);
    });
}

#[test]
fn update_node_failed_to_issue_content_payload_id() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        vault_service
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .returning(|_| {
                Ok(LatestNodeRevision {
                    node_id: Uuid::now_v7(),
                    vault_id: Uuid::now_v7(),
                    vault_key_id: Uuid::now_v7(),
                    parent_id: Some(Uuid::now_v7()),
                    kind: NodeKind::File,
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                    serial_number: 111,
                    metadata_payload: Some(b"metadata".to_vec()),
                })
            });
        vault_service
            .repository
            .vault
            .expect_get_vault()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });
        vault_service
            .repository
            .node
            .expect_issue_content_payload_id()
            .returning(|_, _| Err(UsecaseError::InternalServerError));

        vault_service
            .transaction
            .repository
            .trn_node
            .expect_add_new_revision()
            .never();

        let is_internal_server_error = vault_service
            .add_new_revision(
                Uuid::now_v7(),
                Uuid::now_v7(),
                Some(generate_random_bytes(11).unwrap()),
                Some(generate_random_bytes(13).unwrap()),
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn update_node_failed_to_add_new_revision() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let content_payload_id_to_be_issued = Uuid::now_v7();

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        vault_service
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .returning(|_| {
                Ok(LatestNodeRevision {
                    node_id: Uuid::now_v7(),
                    vault_id: Uuid::now_v7(),
                    vault_key_id: Uuid::now_v7(),
                    parent_id: Some(Uuid::now_v7()),
                    kind: NodeKind::File,
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                    serial_number: 111,
                    metadata_payload: Some(b"metadata".to_vec()),
                })
            });
        vault_service
            .repository
            .vault
            .expect_get_vault()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });
        vault_service
            .repository
            .node
            .expect_issue_content_payload_id()
            .once()
            .returning(move |_, _| Ok(content_payload_id_to_be_issued));

        vault_service
            .transaction
            .repository
            .trn_node
            .expect_add_new_revision()
            .once()
            .returning(|_, _, _, _| Err(UsecaseError::InternalServerError));

        let is_internal_server_error = vault_service
            .add_new_revision(
                Uuid::now_v7(),
                Uuid::now_v7(),
                Some(generate_random_bytes(11).unwrap()),
                Some(generate_random_bytes(13).unwrap()),
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn get_node_revisions() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let revisions_to_be_returned = vec![
            NodeRevision {
                node_id: Uuid::now_v7(),
                serial_number: 13,
                revised_at: Utc::now(),
                metadata_payloads: vec![
                    MetadataPayload {
                        vault_key_id: Uuid::now_v7(),
                        payload: b"metadata_payload".to_vec(),
                    },
                    MetadataPayload {
                        vault_key_id: Uuid::now_v7(),
                        payload: b"metadata_payload_2".to_vec(),
                    },
                ]
                .to_vec(),
                content_payloads: vec![
                    ContentPayload {
                        vault_key_id: Uuid::now_v7(),
                    },
                    ContentPayload {
                        vault_key_id: Uuid::now_v7(),
                    },
                ]
                .to_vec(),
            },
            NodeRevision {
                node_id: Uuid::now_v7(),
                serial_number: 29,
                revised_at: Utc::now(),
                metadata_payloads: vec![
                    MetadataPayload {
                        vault_key_id: Uuid::now_v7(),
                        payload: b"metadata2_payload".to_vec(),
                    },
                    MetadataPayload {
                        vault_key_id: Uuid::now_v7(),
                        payload: b"metadata2_payload_2".to_vec(),
                    },
                ]
                .to_vec(),
                content_payloads: vec![
                    ContentPayload {
                        vault_key_id: Uuid::now_v7(),
                    },
                    ContentPayload {
                        vault_key_id: Uuid::now_v7(),
                    },
                ]
                .to_vec(),
            },
        ]
        .to_vec();

        let revisions_to_be_returned_clone = revisions_to_be_returned.clone();
        vault_service
            .repository
            .node
            .expect_get_revisions()
            .returning(move |_| Ok(revisions_to_be_returned_clone.clone()));

        // テスト実行
        let revisions = vault_service
            .get_node_revisions(Uuid::now_v7())
            .await
            .unwrap();
        assert_eq!(revisions, revisions_to_be_returned);
    });
}

#[test]
fn get_node_revisions_fail() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .repository
            .node
            .expect_get_revisions()
            .returning(|_| Err(UsecaseError::InternalServerError));

        // テスト実行
        let is_internal_server_error = vault_service
            .get_node_revisions(Uuid::now_v7())
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn delete_node() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let node_id = Uuid::now_v7();
        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        vault_service
            .transaction
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .once()
            .returning(|_| {
                Ok(LatestNodeRevision {
                    node_id: Uuid::now_v7(),
                    vault_id: Uuid::now_v7(),
                    vault_key_id: Uuid::now_v7(),
                    parent_id: Some(Uuid::now_v7()),
                    kind: NodeKind::File,
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                    serial_number: 113,
                    metadata_payload: Some(b"metadata_payload".to_vec()),
                })
            });

        vault_service
            .transaction
            .repository
            .vault
            .expect_get_vault()
            .once()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        vault_service
            .transaction
            .repository
            .trn_node
            .expect_delete_node()
            .once()
            .returning(move |id| {
                assert_eq!(id, node_id);
                Ok(())
            });

        // テスト実行
        vault_service
            .delete_node(
                node_id,
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .unwrap();
    });
}

#[test]
fn delete_node_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        let node_id = Uuid::now_v7();

        vault_service
            .transaction
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .once()
            .returning(|_| {
                Ok(LatestNodeRevision {
                    node_id: Uuid::now_v7(),
                    vault_id: Uuid::now_v7(),
                    vault_key_id: Uuid::now_v7(),
                    parent_id: Some(Uuid::now_v7()),
                    kind: NodeKind::File,
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                    serial_number: 113,
                    metadata_payload: Some(b"metadata_payload".to_vec()),
                })
            });

        vault_service
            .transaction
            .repository
            .vault
            .expect_get_vault()
            .once()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        vault_service
            .transaction
            .repository
            .trn_node
            .expect_delete_node()
            .once()
            .returning(move |_| Err(UsecaseError::InternalServerError));

        // テスト実行
        let is_internal_server_error = vault_service
            .delete_node(
                node_id,
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn delete_node_verification_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| {
                Err(UsecaseError::Verification(
                    VerificationError::FailedToVerifySignature,
                ))
            });

        let node_id = Uuid::now_v7();

        vault_service
            .transaction
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .once()
            .returning(|_| {
                Ok(LatestNodeRevision {
                    node_id: Uuid::now_v7(),
                    vault_id: Uuid::now_v7(),
                    vault_key_id: Uuid::now_v7(),
                    parent_id: Some(Uuid::now_v7()),
                    kind: NodeKind::File,
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                    serial_number: 113,
                    metadata_payload: Some(b"metadata_payload".to_vec()),
                })
            });

        vault_service
            .transaction
            .repository
            .vault
            .expect_get_vault()
            .once()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        vault_service
            .transaction
            .repository
            .trn_node
            .expect_delete_node()
            .never();

        // テスト実行
        let is_verification_error = vault_service
            .delete_node(
                node_id,
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .is_err_and(|err| {
                err == UsecaseError::Verification(VerificationError::FailedToVerifySignature)
            });
        assert!(is_verification_error);
    });
}

#[test]
fn delete_revision() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let node_id = Uuid::now_v7();
        let serial_number = 13;

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        vault_service
            .transaction
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .once()
            .returning(|_| {
                Ok(LatestNodeRevision {
                    node_id: Uuid::now_v7(),
                    vault_id: Uuid::now_v7(),
                    vault_key_id: Uuid::now_v7(),
                    parent_id: Some(Uuid::now_v7()),
                    kind: NodeKind::File,
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                    serial_number: 113,
                    metadata_payload: Some(b"metadata_payload".to_vec()),
                })
            });

        vault_service
            .transaction
            .repository
            .vault
            .expect_get_vault()
            .once()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        vault_service
            .transaction
            .repository
            .trn_node
            .expect_delete_revision()
            .once()
            .returning(move |id, num| {
                assert_eq!(id, node_id);
                assert_eq!(num, serial_number);
                Ok(())
            });

        // テスト実行
        vault_service
            .delete_revision(
                node_id,
                serial_number,
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .unwrap();
    });
}

#[test]
fn delete_revision_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let node_id = Uuid::now_v7();
        let serial_number = 13;

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| Ok(()));

        vault_service
            .transaction
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .once()
            .returning(|_| {
                Ok(LatestNodeRevision {
                    node_id: Uuid::now_v7(),
                    vault_id: Uuid::now_v7(),
                    vault_key_id: Uuid::now_v7(),
                    parent_id: Some(Uuid::now_v7()),
                    kind: NodeKind::File,
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                    serial_number: 113,
                    metadata_payload: Some(b"metadata_payload".to_vec()),
                })
            });

        vault_service
            .transaction
            .repository
            .vault
            .expect_get_vault()
            .once()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        vault_service
            .transaction
            .repository
            .trn_node
            .expect_delete_revision()
            .once()
            .returning(move |_, _| Err(UsecaseError::InternalServerError));

        // テスト実行
        let is_internal_server_error = vault_service
            .delete_revision(
                node_id,
                serial_number,
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn delete_revision_verification_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mut vault_service = VaultService::new(repository, transaction);

        let node_id = Uuid::now_v7();
        let serial_number = 13;

        vault_service
            .transaction
            .repository
            .node
            .expect_get_node_with_latest_revision()
            .once()
            .returning(|_| {
                Ok(LatestNodeRevision {
                    node_id: Uuid::now_v7(),
                    vault_id: Uuid::now_v7(),
                    vault_key_id: Uuid::now_v7(),
                    parent_id: Some(Uuid::now_v7()),
                    kind: NodeKind::File,
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                    serial_number: 113,
                    metadata_payload: Some(b"metadata_payload".to_vec()),
                })
            });

        vault_service
            .transaction
            .repository
            .vault
            .expect_get_vault()
            .once()
            .returning(|_| {
                Ok(Vault {
                    id: Uuid::now_v7(),
                    owner_user_id: Uuid::now_v7(),
                    current_vault_key_id: Uuid::now_v7(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        vault_service
            .transaction
            .repository
            .trn_challenge
            .expect_consume()
            .once()
            .returning(|_| Ok(Vec::new()));

        vault_service
            .transaction
            .repository
            .vault_key
            .expect_verify_sign()
            .once()
            .returning(|_, _, _| {
                Err(UsecaseError::Verification(
                    VerificationError::FailedToVerifySignature,
                ))
            });

        vault_service
            .transaction
            .repository
            .trn_node
            .expect_delete_revision()
            .never();

        // テスト実行
        let is_verification_error = vault_service
            .delete_revision(
                node_id,
                serial_number,
                Uuid::now_v7(),
                b"0123456789012345678901234567890123456789012345678901234567890123".clone(),
            )
            .await
            .is_err_and(|err| {
                err == UsecaseError::Verification(VerificationError::FailedToVerifySignature)
            });
        assert!(is_verification_error);
    });
}
