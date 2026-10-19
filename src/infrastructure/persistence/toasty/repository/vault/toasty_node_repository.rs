use async_trait::async_trait;
use toasty::{Executor, Transaction};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        vault::nodes::NodesRecord, view::latest_node_revisions::LatestNodeRevisionsRecord,
    },
    usecase::{
        error::{DbError, Result, UsecaseError, ValidationError},
        port::persistence::vault::{
            dto::node_dto::{LatestNodeRevision, Node, NodeKind},
            node_repository::{NodeRepository, TransactionalNodeRepository},
        },
    },
};

pub struct ToastyNodeRepository<'a, E: Executor> {
    executor: &'a mut E,
}

impl<'a, E: Executor> ToastyNodeRepository<'a, E> {
    pub fn new(executor: &'a mut E) -> Self {
        Self { executor }
    }
}

#[async_trait]
impl<'a, E: Executor> NodeRepository for ToastyNodeRepository<'a, E> {
    async fn create_node(
        &mut self,
        vault_id: Uuid,
        kind: NodeKind,
        parent_id: Option<Uuid>,
    ) -> Result<Node> {
        let node_record = toasty::create!(NodesRecord {
            vault_id,
            kind: kind.to_string(),
            parent_id
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(node_record.into())
    }

    async fn get_latest_node_revision(&mut self, node_id: Uuid) -> Result<LatestNodeRevision> {
        let latest_node_revision_record =
            LatestNodeRevisionsRecord::get_by_node_id(self.executor, node_id)
                .await
                .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(latest_node_revision_record.try_into()?)
    }
}

#[async_trait]
impl<'a, 'tx> TransactionalNodeRepository for ToastyNodeRepository<'a, Transaction<'tx>> {
    async fn update_node(&mut self, node_id: Uuid, parent_id: Option<Uuid>) -> Result<()> {
        let mut node_record = NodesRecord::get_by_id(self.executor, node_id)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        if node_record.parent_id == parent_id {
            return Err(UsecaseError::Validation(ValidationError::NothingToUpdate));
        }

        node_record
            .update()
            .parent_id(parent_id)
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(())
    }

    async fn delete_node(&mut self, node_id: Uuid) -> Result<()> {
        let node_record = NodesRecord::get_by_id(self.executor, node_id)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        self.delete_node_record_rec(node_record).await?;

        Ok(())
    }
}

impl<'a, 'tx> ToastyNodeRepository<'a, Transaction<'tx>> {
    // nodesレコード削除時にtoastyが勝手に子ノードのparent_idにNoneを入れて
    // 外部キー制約を守ろうとするので、明示的に子ノードも削除する必要がある
    async fn delete_node_record_rec(&mut self, node_record: NodesRecord) -> Result<()> {
        let children = node_record
            .children()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        for child in children {
            Box::pin(self.delete_node_record_rec(child)).await?;
        }

        node_record
            .delete()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(())
    }
}
