use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::{
        persistence::{
            dto::ByteArray,
            repository_interface::{
                HasAllRepository, HasNonTransactionalRepository, HasTransactionalNodeRepository,
                HasTransactionalVaultKeyRepository, HasTransactionalVaultRepository,
                HasVaultRepository,
            },
            transaction_runner::TransactionRunner,
            vault::{
                dto::{
                    node_dto::{DirectoryTarget, LatestNodeRevision, Node, NodeKind},
                    vault_dto::{Vault, VaultStructure},
                },
                node_repository::{NodeRepository, TransactionalNodeRepository},
                vault_key_repository::TransactionalVaultKeyRepository,
                vault_repository::{TransactionalVaultRepository, VaultRepository},
            },
        },
        service::vault_service::VaultServiceInterface,
    },
};

pub struct VaultService<R, TR> {
    repository: R,
    transaction: TR,
}

impl<R, TR> VaultService<R, TR> {
    pub fn new(repository: R, transaction: TR) -> Self {
        Self {
            repository,
            transaction,
        }
    }
}

#[async_trait]
impl<R, TR> VaultServiceInterface for VaultService<R, TR>
where
    R: HasNonTransactionalRepository + Send + Sync,
    TR: TransactionRunner + Send + Sync,
    for<'a> TR::R<'a>: HasAllRepository + Send + Sync,
{
    async fn create_vault(
        &mut self,
        vault_name: ByteArray,
        vault_key_wrap: ByteArray,
        user_id: Uuid,
        wrapper_user_master_key_id: Uuid,
    ) -> Result<Vault> {
        self.transaction
            .run(move |repository| {
                Box::pin(async move {
                    // ID発行
                    let vault_id = Uuid::now_v7();

                    // 保管庫鍵作成
                    let (vault_key, _vault_key_wrap) = repository
                        .trn_vault_key()
                        .create_vault_key(
                            vault_id,
                            vault_name,
                            wrapper_user_master_key_id,
                            vault_key_wrap,
                        )
                        .await?;

                    // 保管庫作成
                    let vault = repository
                        .vault()
                        .create_vault(vault_id, user_id, vault_key.id)
                        .await?;

                    Ok(vault)
                })
            })
            .await
    }

    async fn get_vault_structure(&mut self, vault_id: Uuid) -> Result<VaultStructure> {
        self.repository.vault().get_vault_structure(vault_id).await
    }

    async fn get_directory_content(
        &mut self,
        directory: DirectoryTarget,
    ) -> Result<Vec<LatestNodeRevision>> {
        self.repository
            .node()
            .get_children_nodes_with_latest_revision(directory)
            .await
    }

    async fn get_content_payload(&mut self, content_payload_id: Uuid) -> Result<ByteArray> {
        self.repository
            .node()
            .get_content_payload(content_payload_id)
            .await
    }

    async fn delete_vault(&mut self, vault_id: Uuid) -> Result<()> {
        self.transaction
            .run(move |repository| {
                Box::pin(async move {
                    // 全ノード削除
                    repository
                        .trn_node()
                        .delete_all_node_in_vault(vault_id)
                        .await?;

                    // 保管庫削除
                    repository.trn_vault().delete_vault(vault_id).await?;

                    Ok(())
                })
            })
            .await
    }

    async fn create_node(
        &mut self,
        vault_id: Uuid,
        kind: NodeKind,
        parent_id: Option<Uuid>,
        vault_key_id: Uuid,
        metadata: ByteArray,
        content: Option<ByteArray>,
    ) -> Result<Node> {
        let content = match content {
            None => None,
            Some(content_payload) => {
                // S3アップロードタスク登録
                let content_payload_id = self.repository.node().issue_content_payload_id().await?;
                Some((content_payload_id, content_payload))
            }
        };

        self.transaction
            .run(move |repository| {
                Box::pin(async move {
                    repository
                        .trn_node()
                        .create_node(vault_id, kind, parent_id, vault_key_id, metadata, content)
                        .await
                })
            })
            .await
    }

    async fn add_new_revision(
        &mut self,
        node_id: Uuid,
        vault_key_id: Uuid,
        metadata: Option<ByteArray>,
        content: Option<ByteArray>,
    ) -> Result<LatestNodeRevision> {
        let content = match content {
            None => None,
            Some(content_payload) => {
                // S3アップロードタスク登録
                let content_payload_id = self.repository.node().issue_content_payload_id().await?;
                Some((content_payload_id, content_payload))
            }
        };

        self.transaction
            .run(move |repository| {
                Box::pin(async move {
                    repository
                        .trn_node()
                        .add_new_revision(node_id, vault_key_id, metadata, content)
                        .await
                })
            })
            .await
    }
}

#[cfg(test)]
pub mod tests;
