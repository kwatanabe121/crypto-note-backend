use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::vault::dto::node_dto::{LatestNodeRevision, Node, NodeKind},
};

#[async_trait]
pub trait NodeRepository {
    async fn create_node(
        &mut self,
        vault_id: Uuid,
        kind: NodeKind,
        parent_id: Option<Uuid>,
    ) -> Result<Node>;

    async fn get_latest_node_revision(&mut self, node_id: Uuid) -> Result<LatestNodeRevision>;
}

#[async_trait]
pub trait TransactionalNodeRepository {
    async fn update_node(&mut self, node_id: Uuid, parent_id: Option<Uuid>) -> Result<()>;

    async fn delete_node(&mut self, node_id: Uuid) -> Result<()>;
}
