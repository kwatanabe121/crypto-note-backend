use async_trait::async_trait;

use crate::{
    infrastructure::persistence::s3_client_service::S3ClientServiceInterface,
    usecase::{
        error::Result,
        port::{
            persistence::{
                cleanup::cleanup_repository::{CleanupRepository, TransactionalCleanupRepository},
                repository_interface::{
                    HasAllRepository, HasNonTransactionalRepository,
                    HasTransactionalCleanupRepository,
                },
                transaction_runner::TransactionRunner,
            },
            service::cleanup_service::CleanupServiceInterface,
        },
    },
};

pub struct CleanupService<R, T, S> {
    repository: R,
    transaction: T,
    s3_client: S,
}

impl<R, T, S> CleanupService<R, T, S> {
    pub fn new(repository: R, transaction: T, s3_client: S) -> Self {
        Self {
            repository,
            transaction,
            s3_client,
        }
    }
}

#[async_trait]
impl<R, T, S> CleanupServiceInterface for CleanupService<R, T, S>
where
    R: HasNonTransactionalRepository + Send,
    T: TransactionRunner + Send,
    for<'a> T::R<'a>: HasAllRepository + Send,
    S: S3ClientServiceInterface + Send + Clone + 'static,
{
    async fn cleanup(&mut self) -> Result<()> {
        let upload_tasks = self.repository.cleanup().get_upload_tasks().await?;
        for task in upload_tasks {
            let task_clone = task.clone();

            let mut s3_client = self.s3_client.clone();
            let result = self
                .transaction
                .run(move |repository| {
                    Box::pin(async move {
                        let locked = repository.trn_cleanup().lock_upload_task(task.id).await?;
                        if !locked {
                            return Ok(false);
                        }

                        s3_client.delete(&task.bucket, &task.object_key).await?;

                        repository.trn_cleanup().delete_upload_task(task).await?;

                        Ok(true)
                    })
                })
                .await?;

            if result {
                tracing::info!("successfully deleted {task_clone:?}");
            }
        }

        let deletion_tasks = self.repository.cleanup().get_deletion_tasks().await?;
        for task in deletion_tasks {
            let task_clone = task.clone();

            let mut s3_client = self.s3_client.clone();
            let result = self
                .transaction
                .run(move |repository| {
                    Box::pin(async move {
                        let locked = repository.trn_cleanup().lock_deletion_task(task.id).await?;
                        if !locked {
                            return Ok(false);
                        }

                        s3_client.delete(&task.bucket, &task.object_key).await?;

                        repository.trn_cleanup().delete_deletion_task(task).await?;

                        Ok(true)
                    })
                })
                .await?;

            if result {
                tracing::info!("successfully deleted {task_clone:?}");
            }
        }

        Ok(())
    }
}
