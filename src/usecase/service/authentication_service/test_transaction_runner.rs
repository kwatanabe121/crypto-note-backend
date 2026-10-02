use async_trait::async_trait;
use futures::future::BoxFuture;

use crate::usecase::{
    error::Result,
    port::persistence::{
        repository_interface::HasAllRepository, transaction_runner::TransactionRunner,
    },
};

pub struct TestTransactionRunner<R> {
    pub(super) repository: R,
}

impl<R> TestTransactionRunner<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl<R: HasAllRepository + Send> TransactionRunner for TestTransactionRunner<R> {
    type R<'a> = R;

    async fn run<'s, 'tx, T, F>(&'s mut self, operation: F) -> Result<T>
    where
        T: Send,
        F: for<'r> FnOnce(&'r mut Self::R<'tx>) -> BoxFuture<'r, Result<T>> + Send,
        's: 'tx,
    {
        operation(&mut self.repository).await
    }
}
