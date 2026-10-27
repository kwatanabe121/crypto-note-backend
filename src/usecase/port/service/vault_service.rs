use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::{
        dto::ByteArray,
        vault::dto::{
            node_dto::{DirectoryTarget, LatestNodeRevision, Node, NodeKind},
            vault_dto::{Vault, VaultStructure},
        },
    },
};

#[async_trait]
pub trait VaultServiceInterface {
    async fn create_vault(
        &mut self,
        vault_name: ByteArray,
        vault_key_wrap: ByteArray,
        user_id: Uuid,
        wrapper_user_master_key_id: Uuid,
    ) -> Result<Vault>;

    async fn get_vault_structure(&mut self, vault_id: Uuid) -> Result<VaultStructure>;

    async fn get_directory_content(
        &mut self,
        directory: DirectoryTarget,
    ) -> Result<Vec<LatestNodeRevision>>;

    async fn get_content_payload(&mut self, content_payload_id: Uuid) -> Result<ByteArray>;

    async fn delete_vault(&mut self, vault_id: Uuid) -> Result<()>;

    async fn create_node(
        &mut self,
        vault_id: Uuid,
        kind: NodeKind,
        parent_id: Option<Uuid>,
        vault_key_id: Uuid,
        metadata: ByteArray,
        content: Option<ByteArray>,
    ) -> Result<Node>;

    async fn add_new_revision(
        &mut self,
        node_id: Uuid,
        vault_key_id: Uuid,
        metadata: Option<ByteArray>,
        content: Option<ByteArray>,
    ) -> Result<LatestNodeRevision>;
}
