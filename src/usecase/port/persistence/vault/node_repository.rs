use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::{
        dto::ByteArray,
        vault::dto::node_dto::{DirectoryTarget, LatestNodeRevision, Node, NodeKind, NodeRevision},
    },
};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait NodeRepository {
    async fn get_node_with_latest_revision(&mut self, node_id: Uuid) -> Result<LatestNodeRevision>;

    async fn get_revisions(&mut self, node_id: Uuid) -> Result<Vec<NodeRevision>>;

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

    async fn issue_content_payload_id(
        &mut self,
        owner_user_id: Uuid,
        payload_size: u64,
    ) -> Result<Uuid>;
}

#[async_trait]
impl<T: NodeRepository + Send> NodeRepository for &mut T {
    async fn get_node_with_latest_revision(&mut self, node_id: Uuid) -> Result<LatestNodeRevision> {
        T::get_node_with_latest_revision(&mut **self, node_id).await
    }

    async fn get_revisions(&mut self, node_id: Uuid) -> Result<Vec<NodeRevision>> {
        T::get_revisions(&mut **self, node_id).await
    }

    async fn get_children_nodes_with_latest_revision(
        &mut self,
        directory: DirectoryTarget,
    ) -> Result<Vec<LatestNodeRevision>> {
        T::get_children_nodes_with_latest_revision(&mut **self, directory).await
    }

    async fn get_content_payload(
        &mut self,
        node_id: Uuid,
        serial_number: u64,
        vault_key_id: Uuid,
    ) -> Result<ByteArray> {
        T::get_content_payload(&mut **self, node_id, serial_number, vault_key_id).await
    }

    async fn issue_content_payload_id(
        &mut self,
        owner_user_id: Uuid,
        payload_size: u64,
    ) -> Result<Uuid> {
        T::issue_content_payload_id(&mut **self, owner_user_id, payload_size).await
    }
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait TransactionalNodeRepository {
    async fn create_node(
        &mut self,
        vault_id: Uuid,
        kind: NodeKind,
        parent_id: Option<Uuid>,
        vault_key_id: Uuid,
        metadata: ByteArray,
        content: Option<(Uuid, ByteArray)>,
    ) -> Result<Node>;

    async fn update_node(&mut self, node_id: Uuid, parent_id: Option<Uuid>) -> Result<()>;

    async fn delete_node(&mut self, node_id: Uuid) -> Result<()>;

    async fn delete_all_node_in_vault(&mut self, vault_id: Uuid) -> Result<()>;

    async fn add_new_revision(
        &mut self,
        node_id: Uuid,
        vault_key_id: Uuid,
        metadata: Option<ByteArray>,
        content: Option<(Uuid, ByteArray)>, // content_payload_idとデータの中身のタプル
    ) -> Result<LatestNodeRevision>;

    async fn delete_revision(&mut self, node_id: Uuid, serial_number: u64) -> Result<()>;
}

#[async_trait]
impl<T: TransactionalNodeRepository + Send> TransactionalNodeRepository for &mut T {
    async fn create_node(
        &mut self,
        vault_id: Uuid,
        kind: NodeKind,
        parent_id: Option<Uuid>,
        vault_key_id: Uuid,
        metadata: ByteArray,
        content: Option<(Uuid, ByteArray)>,
    ) -> Result<Node> {
        T::create_node(
            &mut **self,
            vault_id,
            kind,
            parent_id,
            vault_key_id,
            metadata,
            content,
        )
        .await
    }

    async fn update_node(&mut self, node_id: Uuid, parent_id: Option<Uuid>) -> Result<()> {
        T::update_node(&mut **self, node_id, parent_id).await
    }

    async fn delete_node(&mut self, node_id: Uuid) -> Result<()> {
        T::delete_node(&mut **self, node_id).await
    }

    async fn delete_all_node_in_vault(&mut self, vault_id: Uuid) -> Result<()> {
        T::delete_all_node_in_vault(&mut **self, vault_id).await
    }

    async fn add_new_revision(
        &mut self,
        node_id: Uuid,
        vault_key_id: Uuid,
        metadata: Option<ByteArray>,
        content: Option<(Uuid, ByteArray)>, // content_payload_idとデータの中身のタプル
    ) -> Result<LatestNodeRevision> {
        T::add_new_revision(&mut **self, node_id, vault_key_id, metadata, content).await
    }

    async fn delete_revision(&mut self, node_id: Uuid, serial_number: u64) -> Result<()> {
        T::delete_revision(&mut **self, node_id, serial_number).await
    }
}
