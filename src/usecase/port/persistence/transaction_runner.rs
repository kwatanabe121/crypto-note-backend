use async_trait::async_trait;
use futures::future::BoxFuture;

use crate::usecase::{error::Result, port::persistence::repository_interface::HasAllRepository};

#[async_trait]
pub trait TransactionRunner<'s, R: HasAllRepository> {
    async fn run<T, F>(&'s mut self, operation: F) -> Result<T>
    where
        T: Send,
        F: for<'r> FnOnce(&'r mut R) -> BoxFuture<'r, Result<T>> + Send;
}
