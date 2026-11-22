use async_trait::async_trait;
use chrono::{Duration, Utc};
use toasty::{Executor, Transaction};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::chrono_to_jiff,
        vault::{s3_deletion_tasks::S3DeletionTasksRecord, s3_upload_tasks::S3UploadTasksRecord},
    },
    usecase::{
        error::{DbError, Result, UsecaseError},
        port::persistence::cleanup::{
            cleanup_repository::{CleanupRepository, TransactionalCleanupRepository},
            dto::{S3DeletionTask, S3UploadTask},
        },
    },
};

pub struct ToastyCleanupRepository<'a, E: Executor> {
    executor: &'a mut E,
}

impl<'a, E: Executor> ToastyCleanupRepository<'a, E> {
    pub fn new(executor: &'a mut E) -> Self {
        Self { executor }
    }
}

#[async_trait]
impl<'a, E: Executor> CleanupRepository for ToastyCleanupRepository<'a, E> {
    async fn get_upload_tasks(&mut self) -> Result<Vec<S3UploadTask>> {
        let boundary = Utc::now() - Duration::minutes(10);
        let tasks = S3UploadTasksRecord::filter(
            S3UploadTasksRecord::fields()
                .created_at()
                .lt(chrono_to_jiff(&boundary)),
        )
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        let tasks = tasks
            .into_iter()
            .map(|task| S3UploadTask {
                id: task.id,
                bucket: task.bucket,
                object_key: task.object_key,
            })
            .collect::<Vec<S3UploadTask>>();

        Ok(tasks)
    }

    async fn get_deletion_tasks(&mut self) -> Result<Vec<S3DeletionTask>> {
        let tasks = S3DeletionTasksRecord::all()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        let tasks = tasks
            .into_iter()
            .map(|task| S3DeletionTask {
                id: task.id,
                bucket: task.bucket,
                object_key: task.object_key,
            })
            .collect::<Vec<S3DeletionTask>>();

        Ok(tasks)
    }
}

#[async_trait]
impl<'a, 'tx> TransactionalCleanupRepository for ToastyCleanupRepository<'a, Transaction<'tx>> {
    async fn lock_upload_task(&mut self, id: Uuid) -> Result<bool> {
        // ロック
        let rows = toasty::sql::query(
            "SELECT \"id\" FROM \"s3_upload_tasks\" WHERE \"id\" = $1 FOR UPDATE",
        )
        .bind(id)
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(rows.len() != 0)
    }

    async fn delete_upload_task(&mut self, task: S3UploadTask) -> Result<()> {
        // 削除実行
        S3UploadTasksRecord::delete_by_id(self.executor, task.id)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(())
    }

    async fn lock_deletion_task(&mut self, id: Uuid) -> Result<bool> {
        // ロック
        let rows = toasty::sql::query(
            "SELECT \"id\" FROM \"s3_deletion_tasks\" WHERE \"id\" = $1 FOR UPDATE",
        )
        .bind(id)
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(rows.len() != 0)
    }

    async fn delete_deletion_task(&mut self, task: S3DeletionTask) -> Result<()> {
        // 削除実行
        S3DeletionTasksRecord::delete_by_id(self.executor, task.id)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(())
    }
}
