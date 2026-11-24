use async_trait::async_trait;
use futures::future::BoxFuture;

use crate::usecase::{error::Result, port::persistence::repository_interface::HasAllRepository};

#[async_trait]
pub trait TransactionRunner {
    type R<'a>: HasAllRepository;

    async fn run<'s, 'tx, T, F>(&'s mut self, operation: F) -> Result<T>
    where
        T: Send,
        F: for<'r> FnOnce(&'r mut Self::R<'tx>) -> BoxFuture<'r, Result<T>> + Send,
        's: 'tx;
}
