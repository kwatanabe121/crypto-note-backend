use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::cleanup::dto::{S3DeletionTask, S3UploadTask},
};

#[cfg_attr(debug_assertions, mockall::automock)]
#[async_trait]
pub trait CleanupRepository {
    async fn get_upload_tasks(&mut self) -> Result<Vec<S3UploadTask>>;

    async fn get_deletion_tasks(&mut self) -> Result<Vec<S3DeletionTask>>;
}

#[async_trait]
impl<T: CleanupRepository + Send> CleanupRepository for &mut T {
    async fn get_upload_tasks(&mut self) -> Result<Vec<S3UploadTask>> {
        T::get_upload_tasks(&mut **self).await
    }

    async fn get_deletion_tasks(&mut self) -> Result<Vec<S3DeletionTask>> {
        T::get_deletion_tasks(&mut **self).await
    }
}

#[cfg_attr(debug_assertions, mockall::automock)]
#[async_trait]
pub trait TransactionalCleanupRepository {
    async fn lock_upload_task(&mut self, id: Uuid) -> Result<bool>;

    async fn delete_upload_task(&mut self, task: S3UploadTask) -> Result<()>;

    async fn lock_deletion_task(&mut self, id: Uuid) -> Result<bool>;

    async fn delete_deletion_task(&mut self, task: S3DeletionTask) -> Result<()>;
}

#[async_trait]
impl<T: TransactionalCleanupRepository + Send> TransactionalCleanupRepository for &mut T {
    async fn lock_upload_task(&mut self, id: Uuid) -> Result<bool> {
        T::lock_upload_task(&mut **self, id).await
    }

    async fn delete_upload_task(&mut self, task: S3UploadTask) -> Result<()> {
        T::delete_upload_task(&mut **self, task).await
    }

    async fn lock_deletion_task(&mut self, id: Uuid) -> Result<bool> {
        T::lock_deletion_task(&mut **self, id).await
    }

    async fn delete_deletion_task(&mut self, task: S3DeletionTask) -> Result<()> {
        T::delete_deletion_task(&mut **self, task).await
    }
}
