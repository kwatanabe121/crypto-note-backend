use async_trait::async_trait;
use toasty::{Executor, Transaction};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        vault::{
            content_payloads::ContentPayloadsRecord, contents::ContentsRecord,
            metadata::MetadataRecord, metadata_payloads::MetadataPayloadsRecord,
            node_revisions::NodeRevisionsRecord, nodes::NodesRecord,
        },
        view::latest_node_revisions::LatestNodeRevisionsRecord,
    },
    usecase::{
        error::{DbError, Result, UsecaseError, ValidationError},
        port::persistence::{
            dto::ByteArray,
            vault::{
                dto::node_dto::{LatestNodeRevision, Node, NodeKind},
                node_repository::{NodeRepository, TransactionalNodeRepository},
            },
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

    async fn add_new_revision(
        &mut self,
        node_id: Uuid,
        vault_key_id: Uuid,
        metadata: Option<ByteArray>,
        content: Option<Vec<ByteArray>>,
    ) -> Result<LatestNodeRevision> {
        if metadata.is_none() && content.is_none() {
            return Err(UsecaseError::Validation(ValidationError::NothingToUpdate));
        }

        let latest_revision = LatestNodeRevisionsRecord::filter_by_node_id(node_id)
            .first()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // メタデータの登録
        let metadata_id = if let Some(payload) = metadata {
            self.create_metadata(node_id, vault_key_id, payload).await?
        } else {
            if let Some(latest_revision) = &latest_revision {
                latest_revision.metadata_id
            } else {
                return Err(UsecaseError::Validation(ValidationError::NothingToUpdate));
            }
        };

        // コンテンツの登録
        let content_id = if let Some(chunks) = content {
            Some(self.create_content(node_id, vault_key_id, chunks).await?)
        } else {
            if let Some(latest_revision) = &latest_revision {
                latest_revision.content_id
            } else {
                None
            }
        };

        let serial_number = if let Some(latest_revision) = &latest_revision {
            latest_revision.serial_number + 1
        } else {
            0
        };

        // リビジョンの登録
        let _revision_record = toasty::create!(NodeRevisionsRecord {
            node_id,
            serial_number,
            metadata_id,
            content_id
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        self.get_latest_node_revision(node_id).await
    }

    async fn delete_revision(&mut self, node_id: Uuid, serial_number: u64) -> Result<()> {
        let revision_record =
            NodeRevisionsRecord::filter_by_node_id_and_serial_number(node_id, serial_number)
                .include(NodeRevisionsRecord::fields().metadata().payloads())
                .include(NodeRevisionsRecord::fields().content().paylods())
                .get(self.executor)
                .await
                .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // メタデータの削除
        for metadata_payload_record in revision_record.metadata.get().payloads.get().to_vec() {
            metadata_payload_record
                .delete()
                .exec(self.executor)
                .await
                .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        }
        revision_record
            .metadata
            .get()
            .clone()
            .delete()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // コンテンツの削除
        if let Some(content_record) = revision_record.content.get().clone() {
            for content_payload_record in content_record.paylods.get().to_vec() {
                content_payload_record
                    .delete()
                    .exec(self.executor)
                    .await
                    .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
            }
            content_record
                .delete()
                .exec(self.executor)
                .await
                .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        }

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

    async fn create_metadata(
        &mut self,
        node_id: Uuid,
        vault_key_id: Uuid,
        payload: ByteArray,
    ) -> Result<Uuid> {
        let metadata_record = toasty::create!(MetadataRecord { node_id })
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        let _metadata_payload_record = toasty::create!(MetadataPayloadsRecord {
            metadata_id: metadata_record.id,
            vault_key_id,
            payload
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(metadata_record.id)
    }

    async fn create_content(
        &mut self,
        node_id: Uuid,
        vault_key_id: Uuid,
        chunks: Vec<ByteArray>,
    ) -> Result<Uuid> {
        let num_of_chunks =
            u64::try_from(chunks.len()).map_err(|_| UsecaseError::InternalServerError)?;

        let content_record = toasty::create!(ContentsRecord { node_id })
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        let _content_payload_record = toasty::create!(ContentPayloadsRecord {
            content_id: content_record.id,
            vault_key_id,
            num_of_chunks
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // TODO: s3へのアップロード処理

        Ok(content_record.id)
    }
}
