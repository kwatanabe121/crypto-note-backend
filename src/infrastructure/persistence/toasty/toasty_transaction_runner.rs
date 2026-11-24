use async_trait::async_trait;
use futures::future::BoxFuture;
use toasty::Transaction;

use crate::{
    infrastructure::persistence::{
        s3_client_service::S3ClientServiceInterface, toasty::toasty_repository::ToastyRepository,
    },
    usecase::{
        error::{DbError, Result, UsecaseError},
        port::persistence::transaction_runner::TransactionRunner,
    },
};

#[derive(Clone)]
pub struct ToastyTransactionRunner<S: S3ClientServiceInterface> {
    db: toasty::Db,
    s3_client: S,
}

impl<S: S3ClientServiceInterface> ToastyTransactionRunner<S> {
    pub fn new(db: toasty::Db, s3_client: S) -> Self {
        Self { db, s3_client }
    }
}

#[async_trait]
impl<S: S3ClientServiceInterface + Clone + Send> TransactionRunner for ToastyTransactionRunner<S> {
    type R<'a> = ToastyRepository<Transaction<'a>, S>;

    async fn run<'s, 'tx, T, F>(&'s mut self, operation: F) -> Result<T>
    where
        T: Send,
        F: for<'r> FnOnce(&'r mut Self::R<'tx>) -> BoxFuture<'r, Result<T>> + Send,
        's: 'tx,
    {
        let tx = self.db.transaction().await.map_err(UsecaseError::from)?;
        let mut repository = ToastyRepository::new(tx, self.s3_client.clone());
        let result = operation(&mut repository).await;

        match result {
            Ok(_) => {
                repository
                    .executor
                    .commit()
                    .await
                    .map_err(UsecaseError::from)?;
            }
            Err(_) => {
                repository
                    .executor
                    .rollback()
                    .await
                    .map_err(UsecaseError::from)?;
            }
        }
        result
    }
}

impl From<toasty::Error> for UsecaseError {
    fn from(value: toasty::Error) -> Self {
        if value.is_record_not_found() {
            UsecaseError::Db(DbError::RecordNotFound)
        } else {
            UsecaseError::Db(DbError::QueryFailed)
        }
    }
}
