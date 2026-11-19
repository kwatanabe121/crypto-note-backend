use async_trait::async_trait;
use ed25519_dalek::SIGNATURE_LENGTH;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::{
        dto::ByteArray,
        vault::dto::{
            node_dto::{DirectoryTarget, LatestNodeRevision, Node, NodeKind, NodeRevision},
            vault_dto::Vault,
        },
    },
};

pub const CHALLENGE_SIZE_IN_BYTE: usize = 32;

#[mockall::automock]
#[async_trait]
pub trait VaultServiceInterface {
    async fn is_authorized_to_vault(&mut self, user_id: Uuid, vault_id: Uuid) -> Result<bool>;

    async fn is_authorized_to_node(&mut self, user_id: Uuid, node_id: Uuid) -> Result<bool>;

    async fn get_vault_list(&mut self, user_id: Uuid) -> Result<Vec<Vault>>;

    async fn get_vault(&mut self, vault_id: Uuid) -> Result<Vault>;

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
    ) -> Result<Vault>;

    async fn get_node_with_latest_revision(&mut self, node_id: Uuid) -> Result<LatestNodeRevision>;

    async fn get_node_revisions(&mut self, node_id: Uuid) -> Result<Vec<NodeRevision>>;

    async fn get_children_nodes_with_latest_revision(
        &mut self,
        directory: DirectoryTarget,
    ) -> Result<Vec<LatestNodeRevision>>;

    async fn get_content_payload(
        &mut self,
        node_id: Uuid,
        serial_number: u64,
        vault_key_id: Uuid,
    ) -> Result<ByteArray>;

    async fn delete_vault(
        &mut self,
        vault_id: Uuid,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<()>;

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
    ) -> Result<Node>;

    async fn add_new_revision(
        &mut self,
        node_id: Uuid,
        vault_key_id: Uuid,
        metadata: Option<ByteArray>,
        content: Option<ByteArray>,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<LatestNodeRevision>;

    async fn delete_node(
        &mut self,
        node_id: Uuid,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<()>;

    async fn delete_revision(
        &mut self,
        node_id: Uuid,
        serial_number: u64,
        challenge_id: Uuid,
        sign: [u8; SIGNATURE_LENGTH],
    ) -> Result<()>;

    async fn issue_challenge(&mut self) -> Result<(Uuid, ByteArray)>;
}
