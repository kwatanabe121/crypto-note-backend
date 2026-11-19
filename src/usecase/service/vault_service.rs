use async_trait::async_trait;
use ed25519_dalek::SIGNATURE_LENGTH;
use uuid::Uuid;

use crate::{
    usecase::{
        error::{Result, UsecaseError},
        port::{
            persistence::{
                dto::ByteArray,
                repository_interface::{
                    HasAllRepository, HasNodeRepository, HasNonTransactionalRepository,
                    HasTransactionalChallengeRepository, HasTransactionalNodeRepository,
                    HasTransactionalVaultKeyRepository, HasTransactionalVaultRepository,
                    HasVaultKeyRepository, HasVaultRepository,
                },
                transaction_runner::TransactionRunner,
                vault::{
                    challenge_repository::{ChallengeRepository, TransactionalChallengeRepository},
                    dto::{
                        node_dto::{
                            DirectoryTarget, LatestNodeRevision, Node, NodeKind, NodeRevision,
                        },
                        vault_dto::Vault,
                    },
                    node_repository::{NodeRepository, TransactionalNodeRepository},
                    vault_key_repository::{TransactionalVaultKeyRepository, VaultKeyRepository},
                    vault_repository::{TransactionalVaultRepository, VaultRepository},
                },
            },
            service::vault_service::{CHALLENGE_SIZE_IN_BYTE, VaultServiceInterface},
        },
    },
    utility::rand::{generate_random_bytes, generate_uuid, hash},
};

#[derive(Clone)]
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
    async fn is_authorized_to_vault(&mut self, user_id: Uuid, vault_id: Uuid) -> Result<bool> {
        let vault = self.repository.vault().get_vault(vault_id).await?;

        Ok(user_id == vault.owner_user_id)
    }

    async fn is_authorized_to_node(&mut self, user_id: Uuid, node_id: Uuid) -> Result<bool> {
        let node = self
            .repository
            .node()
            .get_node_with_latest_revision(node_id)
            .await?;

        self.is_authorized_to_vault(user_id, node.vault_id).await
    }

    async fn get_vault_list(&mut self, user_id: Uuid) -> Result<Vec<Vault>> {
        self.repository.vault().get_vault_list(user_id).await
    }

    async fn get_vault(&mut self, vault_id: Uuid) -> Result<Vault> {
        self.repository.vault().get_vault(vault_id).await
    }

    async fn create_vault(
        &mut self,
        vault_name: ByteArray,
        sign_key_seed_wrap: ByteArray,
        sign_public_key: ByteArray,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
        vault_key_wrap: ByteArray,
        user_id: Uuid,
        wrapper_user_master_key_id: Uuid,
    ) -> Result<Vault> {
        self.transaction
            .run(move |repository| {
                Box::pin(async move {
                    // ID発行
                    let vault_id = generate_uuid();

                    // 保管庫鍵作成
                    let (vault_key, _vault_key_wrap) = repository
                        .trn_vault_key()
                        .create_vault_key(
                            vault_id,
                            vault_name,
                            sign_key_seed_wrap,
                            sign_public_key,
                            wrapper_user_master_key_id,
                            vault_key_wrap,
                        )
                        .await?;

                    // 署名検証
                    let challenge = repository.trn_challenge().consume(challenge_id).await?;
                    let message = vec![challenge, vault_key.vault_name].concat();
                    repository
                        .vault_key()
                        .verify_sign(vault_key.id, message, &sign)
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

    async fn get_node_with_latest_revision(&mut self, node_id: Uuid) -> Result<LatestNodeRevision> {
        self.repository
            .node()
            .get_node_with_latest_revision(node_id)
            .await
    }

    async fn get_node_revisions(&mut self, node_id: Uuid) -> Result<Vec<NodeRevision>> {
        self.repository.node().get_revisions(node_id).await
    }

    async fn get_children_nodes_with_latest_revision(
        &mut self,
        directory: DirectoryTarget,
    ) -> Result<Vec<LatestNodeRevision>> {
        self.repository
            .node()
            .get_children_nodes_with_latest_revision(directory)
            .await
    }

    async fn get_content_payload(
        &mut self,
        node_id: Uuid,
        serial_number: u64,
        vault_key_id: Uuid,
    ) -> Result<ByteArray> {
        self.repository
            .node()
            .get_content_payload(node_id, serial_number, vault_key_id)
            .await
    }

    async fn delete_vault(
        &mut self,
        vault_id: Uuid,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<()> {
        let vault = self.repository.vault().get_vault(vault_id).await?;

        // 署名検証
        self.transaction
            .run(move |repository| {
                Box::pin(async move {
                    // 署名検証
                    let challenge = repository.trn_challenge().consume(challenge_id).await?;
                    let message = vec![challenge, vault_id.as_bytes().to_vec()].concat();
                    repository
                        .vault_key()
                        .verify_sign(vault.current_vault_key_id, message, &sign)
                        .await
                })
            })
            .await?;

        // 保管庫削除処理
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
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<Node> {
        // 署名検証
        let message_without_challenge = vec![
            vault_id.as_bytes().to_vec(),
            kind.to_string().as_bytes().to_vec(),
            match parent_id {
                Some(parent_id) => parent_id.as_bytes().to_vec(),
                None => Vec::new(),
            },
            vec![b"metadata".to_vec(), hash(&metadata).to_vec()].concat(),
            match &content {
                Some(payload) => vec![b"content".to_vec(), hash(payload).to_vec()].concat(),
                None => Vec::new(),
            },
        ]
        .concat();

        self.transaction
            .run(move |repository| {
                Box::pin(async move {
                    // 署名検証
                    let challenge = repository.trn_challenge().consume(challenge_id).await?;
                    let message = vec![challenge, message_without_challenge].concat();
                    repository
                        .vault_key()
                        .verify_sign(vault_key_id, message, &sign)
                        .await
                })
            })
            .await?;

        // ノード作成処理
        let vault = self.repository.vault().get_vault(vault_id).await?;
        let content = match content {
            None => None,
            Some(content_payload) => {
                // S3アップロードタスク登録
                let data_size = u64::try_from(content_payload.len())
                    .map_err(|_| UsecaseError::InternalServerError)?;
                let content_payload_id = self
                    .repository
                    .node()
                    .issue_content_payload_id(vault.owner_user_id, data_size)
                    .await?;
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
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<LatestNodeRevision> {
        // 署名検証
        let message_without_challenge = vec![
            node_id.as_bytes().to_vec(),
            match &metadata {
                Some(metadata) => vec![b"metadata".to_vec(), hash(metadata).to_vec()].concat(),
                None => Vec::new(),
            },
            match &content {
                Some(payload) => vec![b"content".to_vec(), hash(payload).to_vec()].concat(),
                None => Vec::new(),
            },
        ]
        .concat();

        self.transaction
            .run(move |repository| {
                Box::pin(async move {
                    // 署名検証
                    let challenge = repository.trn_challenge().consume(challenge_id).await?;
                    let message = vec![challenge, message_without_challenge].concat();
                    repository
                        .vault_key()
                        .verify_sign(vault_key_id, message, &sign)
                        .await
                })
            })
            .await?;

        // ノード更新処理
        let node = self
            .repository
            .node()
            .get_node_with_latest_revision(node_id)
            .await?;
        let vault = self.repository.vault().get_vault(node.vault_id).await?;
        let content = match content {
            None => None,
            Some(content_payload) => {
                // S3アップロードタスク登録
                let data_size = u64::try_from(content_payload.len())
                    .map_err(|_| UsecaseError::InternalServerError)?;
                let content_payload_id = self
                    .repository
                    .node()
                    .issue_content_payload_id(vault.owner_user_id, data_size)
                    .await?;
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

    async fn delete_node(
        &mut self,
        node_id: Uuid,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<()> {
        // 署名検証
        self.transaction
            .run(move |repository| {
                Box::pin(async move {
                    let node = repository
                        .node()
                        .get_node_with_latest_revision(node_id)
                        .await?;
                    let vault = repository.vault().get_vault(node.vault_id).await?;

                    // 署名検証
                    let challenge = repository.trn_challenge().consume(challenge_id).await?;
                    let message = vec![challenge, node_id.as_bytes().to_vec()].concat();
                    repository
                        .vault_key()
                        .verify_sign(vault.current_vault_key_id, message, &sign)
                        .await
                })
            })
            .await?;

        // ノード削除処理
        self.transaction
            .run(move |repository| {
                Box::pin(async move { repository.trn_node().delete_node(node_id).await })
            })
            .await
    }

    async fn delete_revision(
        &mut self,
        node_id: Uuid,
        serial_number: u64,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<()> {
        self.transaction
            .run(move |repository| {
                Box::pin(async move {
                    let node = repository
                        .node()
                        .get_node_with_latest_revision(node_id)
                        .await?;
                    let vault = repository.vault().get_vault(node.vault_id).await?;

                    // 署名検証
                    let challenge = repository.trn_challenge().consume(challenge_id).await?;
                    let message = vec![
                        challenge,
                        node_id.as_bytes().to_vec(),
                        serial_number.to_be_bytes().to_vec(),
                    ]
                    .concat();
                    repository
                        .vault_key()
                        .verify_sign(vault.current_vault_key_id, message, &sign)
                        .await
                })
            })
            .await?;

        // リビジョン削除処理
        self.transaction
            .run(move |repository| {
                Box::pin(async move {
                    repository
                        .trn_node()
                        .delete_revision(node_id, serial_number)
                        .await
                })
            })
            .await
    }

    async fn issue_challenge(&mut self) -> Result<(Uuid, ByteArray)> {
        let challenge = generate_random_bytes(CHALLENGE_SIZE_IN_BYTE)
            .map_err(|_| UsecaseError::InternalServerError)?;
        let id = self.repository.challenge().create(&challenge).await?;

        Ok((id, challenge))
    }
}

#[cfg(test)]
pub mod tests;
