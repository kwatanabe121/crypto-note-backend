use async_trait::async_trait;
use aws_sdk_s3::primitives::ByteStream;
use toasty::{Executor, Transaction};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::{
        s3_client_service::S3ClientServiceInterface,
        s3_constants::CONTENT_PAYLOAD_BUCKET,
        toasty::model::{
            authentication::jiff_to_chrono,
            vault::{
                content_payloads::ContentPayloadsRecord, contents::ContentsRecord,
                metadata::MetadataRecord, metadata_payloads::MetadataPayloadsRecord,
                node_revisions::NodeRevisionsRecord, nodes::NodesRecord,
                s3_deletion_tasks::S3DeletionTasksRecord, s3_upload_tasks::S3UploadTasksRecord,
                vaults::VaultsRecord,
            },
            view::latest_node_revisions::LatestNodeRevisionsRecord,
        },
    },
    usecase::{
        error::{DbError, Result, UsecaseError, ValidationError},
        port::persistence::{
            dto::ByteArray,
            vault::{
                dto::node_dto::{
                    ContentPayload, DirectoryTarget, LatestNodeRevision, MetadataPayload, Node,
                    NodeKind, NodeRevision,
                },
                node_repository::{NodeRepository, TransactionalNodeRepository},
            },
        },
    },
};

pub struct ToastyNodeRepository<'a, E: Executor, S: S3ClientServiceInterface> {
    executor: &'a mut E,
    s3_client: S,
}

impl<'a, E: Executor, S: S3ClientServiceInterface> ToastyNodeRepository<'a, E, S> {
    pub fn new(executor: &'a mut E, s3_client: S) -> Self {
        Self {
            executor,
            s3_client,
        }
    }
}

#[async_trait]
impl<'a, E: Executor, S: S3ClientServiceInterface + Send> NodeRepository
    for ToastyNodeRepository<'a, E, S>
{
    async fn get_node_with_latest_revision(&mut self, node_id: Uuid) -> Result<LatestNodeRevision> {
        let latest_node_revision_record =
            LatestNodeRevisionsRecord::get_by_node_id(self.executor, node_id)
                .await
                .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(latest_node_revision_record.try_into()?)
    }

    async fn get_revisions(&mut self, node_id: Uuid) -> Result<Vec<NodeRevision>> {
        let node_revision_records =
            NodeRevisionsRecord::filter(NodeRevisionsRecord::fields().node_id().eq(node_id))
                .include(NodeRevisionsRecord::fields().metadata().payloads())
                .include(NodeRevisionsRecord::fields().content().paylods())
                .order_by(NodeRevisionsRecord::fields().serial_number().asc())
                .exec(self.executor)
                .await
                .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        let node_revisions = node_revision_records
            .iter()
            .map(|record| NodeRevision {
                node_id: record.node_id,
                serial_number: record.serial_number,
                revision_id: record.id,
                revised_at: jiff_to_chrono(&record.created_at),
                metadata_id: record.metadata_id,
                content_id: record.content_id,
                metadata_payloads: record
                    .metadata
                    .get()
                    .payloads
                    .get()
                    .iter()
                    .map(|payload| MetadataPayload {
                        metadata_payload_id: payload.id,
                        vault_key_id: payload.vault_key_id,
                        payload: payload.payload.clone(),
                    })
                    .collect(),
                content_payloads: record
                    .content
                    .get()
                    .as_ref()
                    .map(|content| {
                        content
                            .paylods
                            .get()
                            .iter()
                            .map(|payload| ContentPayload {
                                content_payload_id: payload.id,
                                vault_key_id: payload.vault_key_id,
                            })
                            .collect()
                    })
                    .unwrap_or(Vec::new()),
            })
            .collect();

        Ok(node_revisions)
    }

    async fn get_children_nodes_with_latest_revision(
        &mut self,
        directory: DirectoryTarget,
    ) -> Result<Vec<LatestNodeRevision>> {
        let query = match directory {
            DirectoryTarget::VaultRoot(vault_id) => LatestNodeRevisionsRecord::filter(
                LatestNodeRevisionsRecord::fields().vault_id().eq(vault_id),
            )
            .filter(LatestNodeRevisionsRecord::fields().parent_id().is_none()),

            DirectoryTarget::DirectoryNode(parent_id) => {
                // 親ノードがディレクトリかチェック
                let node = NodesRecord::get_by_id(self.executor, parent_id)
                    .await
                    .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
                if node.kind != NodeKind::Directory.to_string() {
                    return Err(UsecaseError::Validation(
                        ValidationError::ParentNodeIsNotDirectory,
                    ));
                }

                LatestNodeRevisionsRecord::filter(
                    LatestNodeRevisionsRecord::fields()
                        .parent_id()
                        .eq(parent_id),
                )
            }
        };

        let latest_node_revision_records = query
            .order_by(LatestNodeRevisionsRecord::fields().created_at().asc())
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        let latest_node_revisions = latest_node_revision_records
            .into_iter()
            .map(LatestNodeRevision::try_from)
            .collect::<Result<Vec<LatestNodeRevision>>>()?;

        Ok(latest_node_revisions)
    }

    async fn get_content_payload(
        &mut self,
        node_id: Uuid,
        serial_number: u64,
        vault_key_id: Uuid,
    ) -> Result<ByteArray> {
        let content_payload_record = ContentPayloadsRecord::all()
            .include(ContentPayloadsRecord::fields().content().revisions().node())
            .filter(
                ContentPayloadsRecord::fields()
                    .content()
                    .revisions()
                    .node()
                    .id()
                    .eq(vec![node_id]),
            )
            .filter(
                ContentPayloadsRecord::fields()
                    .content()
                    .revisions()
                    .serial_number()
                    .eq(vec![serial_number]),
            )
            .filter(
                ContentPayloadsRecord::fields()
                    .vault_key_id()
                    .eq(vault_key_id),
            )
            .get(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        let payload = self
            .s3_client
            .get(
                CONTENT_PAYLOAD_BUCKET,
                &content_payload_record.id.to_string(),
            )
            .await?
            .collect()
            .await
            .map_err(|_| UsecaseError::InternalServerError)?
            .to_vec();

        Ok(payload)
    }

    async fn issue_content_payload_id(&mut self) -> Result<Uuid> {
        let content_payload_id = Uuid::now_v7();

        let _ = toasty::create!(S3UploadTasksRecord {
            bucket: CONTENT_PAYLOAD_BUCKET,
            object_key: content_payload_id.to_string()
        })
        .exec(self.executor)
        .await
        .map_err(|err| {
            eprintln!("{err:?}");
            UsecaseError::Db(DbError::QueryFailed)
        })?;

        Ok(content_payload_id)
    }
}

#[async_trait]
impl<'a, 'tx, S: S3ClientServiceInterface + Send> TransactionalNodeRepository
    for ToastyNodeRepository<'a, Transaction<'tx>, S>
{
    async fn create_node(
        &mut self,
        vault_id: Uuid,
        kind: NodeKind,
        parent_id: Option<Uuid>,
        vault_key_id: Uuid,
        metadata: ByteArray,
        content: Option<(Uuid, ByteArray)>,
    ) -> Result<Node> {
        // 保管庫をロックする
        self.lock_vault_record(vault_id).await?;

        // 親ノードのロックを取得する
        if let Some(parent_id) = parent_id {
            self.validate_parent_node(parent_id, vault_id).await?;
            self.lock_node_record(parent_id).await?;
        }

        let node_record = toasty::create!(NodesRecord {
            vault_id,
            kind: kind.to_string(),
            parent_id
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // 初回リビジョン作成
        self.add_new_revision(node_record.id, vault_key_id, Some(metadata), content)
            .await?;

        Ok(node_record.into())
    }

    async fn update_node(&mut self, node_id: Uuid, parent_id: Option<Uuid>) -> Result<()> {
        let node_record = NodesRecord::get_by_id(self.executor, node_id)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // 保管庫をロック
        self.lock_vault_record(node_record.vault_id).await?;

        // 自分、現在/移動先の親のロックも取得
        self.lock_node_record(node_id).await?;
        if let Some(parent_id) = node_record.parent_id {
            self.lock_node_record(parent_id).await?;
        }
        if let Some(parent_id) = parent_id {
            self.validate_parent_node(parent_id, node_record.vault_id)
                .await?;
            self.lock_node_record(parent_id).await?;
        }

        // ロック後にノードを再取得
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

        // 保管庫のロックを取得
        self.lock_vault_record(node_record.vault_id).await?;

        // 再帰的にノードを削除
        self.delete_node_record_rec(node_record).await?;

        Ok(())
    }

    async fn delete_all_node_in_vault(&mut self, vault_id: Uuid) -> Result<()> {
        // 保管庫のロックを取得
        self.lock_vault_record(vault_id).await?;

        let root_nodes = NodesRecord::filter(NodesRecord::fields().vault_id().eq(vault_id))
            .filter(NodesRecord::fields().parent_id().is_none())
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        for root_node in root_nodes {
            self.delete_node(root_node.id).await?;
        }

        Ok(())
    }

    async fn add_new_revision(
        &mut self,
        node_id: Uuid,
        vault_key_id: Uuid,
        metadata: Option<ByteArray>,
        content: Option<(Uuid, ByteArray)>,
    ) -> Result<LatestNodeRevision> {
        if metadata.is_none() && content.is_none() {
            return Err(UsecaseError::Validation(ValidationError::NothingToUpdate));
        }

        let node_record = NodesRecord::get_by_id(self.executor, node_id)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // 保管庫とノードのロックを取得
        self.lock_vault_record(node_record.vault_id).await?;
        self.lock_node_record(node_id).await?;

        // 保管庫の鍵チェック
        let vault_record = VaultsRecord::get_by_id(self.executor, node_record.vault_id)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        if vault_record.current_vault_key_id != vault_key_id {
            return Err(UsecaseError::Validation(
                ValidationError::VaultKeyIdUnmatched,
            ));
        }

        // ノードの情報を取得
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
                return Err(UsecaseError::Validation(ValidationError::NoMetadata));
            }
        };

        // コンテンツの登録
        let content_id = if let Some((content_payload_id, payload)) = content {
            Some(
                self.create_content(node_id, vault_key_id, content_payload_id, payload)
                    .await?,
            )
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

        self.get_node_with_latest_revision(node_id).await
    }

    async fn delete_revision(&mut self, node_id: Uuid, serial_number: u64) -> Result<()> {
        let node_record = NodesRecord::get_by_id(self.executor, node_id)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // 保管庫とノードのロックを取得
        self.lock_vault_record(node_record.vault_id).await?;
        self.lock_node_record(node_id).await?;

        let revision_record =
            NodeRevisionsRecord::filter_by_node_id_and_serial_number(node_id, serial_number)
                .include(NodeRevisionsRecord::fields().metadata().payloads())
                .include(NodeRevisionsRecord::fields().metadata().revisions())
                .include(NodeRevisionsRecord::fields().content().paylods())
                .include(NodeRevisionsRecord::fields().content().revisions())
                .get(self.executor)
                .await
                .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // メタデータの削除
        let metadata_record = revision_record.metadata.get().clone();
        if metadata_record.revisions.get().len() == 1 {
            metadata_record
                .delete()
                .exec(self.executor)
                .await
                .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        }

        // コンテンツの削除
        if let Some(content_record) = revision_record.content.get().clone() {
            // content_recordを参照しているリビジョンがほかに存在しない場合のみS3のデータを削除
            if content_record.revisions.get().len() == 1 {
                for content_payload_record in content_record.paylods.get().to_vec() {
                    let _ = toasty::create!(S3DeletionTasksRecord {
                        bucket: CONTENT_PAYLOAD_BUCKET,
                        object_key: content_payload_record.id.to_string()
                    })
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
        }

        revision_record
            .delete()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // リビジョンがもう存在しない場合はノードも削除
        let node_record = NodesRecord::filter_by_id(node_id)
            .include(NodesRecord::fields().revisions())
            .get(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        if node_record.revisions.get().len() == 0 {
            node_record
                .delete()
                .exec(self.executor)
                .await
                .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        }

        Ok(())
    }
}

impl<'a, 'tx, S: S3ClientServiceInterface + Send> ToastyNodeRepository<'a, Transaction<'tx>, S> {
    // nodesレコード削除時にtoastyが勝手に子ノードのparent_idにNoneを入れて
    // 外部キー制約を守ろうとするので、明示的に子ノードも削除する必要がある
    async fn delete_node_record_rec(&mut self, node_record: NodesRecord) -> Result<()> {
        // ノードのロックを取得
        self.lock_node_record(node_record.id).await?;

        let children = node_record
            .children()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        for child in children {
            Box::pin(self.delete_node_record_rec(child)).await?;
        }

        // 紐づくリビジョンの削除
        let revision_records = node_record
            .revisions()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        for revision_record in revision_records {
            self.delete_revision(revision_record.node_id, revision_record.serial_number)
                .await
                .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        }

        // ノードの削除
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
        content_payload_id: Uuid,
        payload: ByteArray,
    ) -> Result<Uuid> {
        // s3へのアップロード
        let key = content_payload_id.to_string();
        let upload_task = self
            .lock_s3_upload_task(CONTENT_PAYLOAD_BUCKET.to_string(), key.clone())
            .await?;
        self.s3_client
            .put(CONTENT_PAYLOAD_BUCKET, &key, ByteStream::from(payload))
            .await?;
        upload_task
            .delete()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // DB登録
        let content_record = toasty::create!(ContentsRecord { node_id })
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        let _content_payload_record = toasty::create!(ContentPayloadsRecord {
            id: content_payload_id,
            content_id: content_record.id,
            vault_key_id,
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(content_record.id)
    }

    async fn lock_node_record(&mut self, node_id: Uuid) -> Result<()> {
        let rows = toasty::sql::query("SELECT id FROM \"nodes\" WHERE id = $1 FOR UPDATE")
            .bind(node_id)
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        if rows.len() == 0 {
            return Err(UsecaseError::Db(DbError::RecordNotFound));
        }

        Ok(())
    }

    async fn lock_vault_record(&mut self, vault_id: Uuid) -> Result<()> {
        let rows = toasty::sql::query("SELECT id FROM \"vaults\" WHERE id = $1 FOR UPDATE")
            .bind(vault_id)
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        if rows.len() == 0 {
            return Err(UsecaseError::Db(DbError::RecordNotFound));
        }

        Ok(())
    }

    async fn lock_s3_upload_task(
        &mut self,
        bucket: String,
        object_key: String,
    ) -> Result<S3UploadTasksRecord> {
        let _ = toasty::sql::query(
            "SELECT id FROM \"s3_upload_tasks\" WHERE bucket = $1 AND object_key = $2 FOR UPDATE",
        )
        .bind(&bucket)
        .bind(&object_key)
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        S3UploadTasksRecord::get_by_bucket_and_object_key(self.executor, bucket, object_key)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))
    }

    async fn validate_parent_node(&mut self, parent_id: Uuid, vault_id: Uuid) -> Result<()> {
        // 親ノードのチェック
        let parent_node = NodesRecord::get_by_id(self.executor, parent_id)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        if parent_node.vault_id != vault_id {
            return Err(UsecaseError::Validation(
                ValidationError::ParentNodeIsNotInSameVault,
            ));
        }
        if parent_node.kind != NodeKind::Directory.to_string() {
            return Err(UsecaseError::Validation(
                ValidationError::ParentNodeIsNotDirectory,
            ));
        }

        Ok(())
    }
}
