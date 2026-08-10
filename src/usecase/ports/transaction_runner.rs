use std::pin::Pin;

use crate::usecase::{error::Result, ports::repositories_interface::RepositoriesInterface};

pub trait TransactionRunner {
    fn run<'a, T, F>(
        &'a self,
        operation: F,
    ) -> Pin<Box<dyn Future<Output = Result<T>> + Send + 'a>>
    where
        T: Send + 'a,
        F: for<'tx> FnOnce(
                &'tx mut dyn RepositoriesInterface,
            ) -> Pin<Box<dyn Future<Output = Result<T>> + Send + 'tx>>
            + Send
            + 'a;
}
