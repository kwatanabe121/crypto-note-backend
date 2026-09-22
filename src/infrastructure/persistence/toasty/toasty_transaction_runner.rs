use async_trait::async_trait;
use futures::future::BoxFuture;
use toasty::Transaction;

use crate::{
    infrastructure::persistence::toasty::toasty_repository::ToastyRepository,
    usecase::{
        error::{DbError, Result, UsecaseError},
        port::persistence::transaction_runner::TransactionRunner,
    },
};

#[derive(Clone)]
pub struct ToastyTransactionRunner {
    db: toasty::Db,
}

impl ToastyTransactionRunner {
    pub fn new(db: toasty::Db) -> Self {
        Self { db }
    }
}

#[async_trait]
impl<'s, 'tx> TransactionRunner<'s, ToastyRepository<Transaction<'tx>>> for ToastyTransactionRunner
where
    's: 'tx,
{
    async fn run<T, F>(&'s mut self, operation: F) -> Result<T>
    where
        T: Send,
        F: for<'r> FnOnce(&'r mut ToastyRepository<Transaction<'tx>>) -> BoxFuture<'r, Result<T>>
            + Send,
    {
        let tx = self.db.transaction().await.map_err(UsecaseError::from)?;
        let mut repository = ToastyRepository::new(tx);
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
