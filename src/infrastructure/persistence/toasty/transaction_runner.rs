use crate::{
    infrastructure::persistence::toasty::repositories::ToastyRepositories,
    usecase::{
        error::{DbError, UsecaseError},
        ports::transaction_runner::TransactionRunner,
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

impl TransactionRunner for ToastyTransactionRunner {
    fn run<'a, T, F>(
        &'a self,
        operation: F,
    ) -> std::pin::Pin<Box<dyn Future<Output = crate::usecase::error::Result<T>> + Send + 'a>>
    where
        T: Send + 'a,
        F: for<'tx> FnOnce(
                &'tx mut dyn crate::usecase::ports::repositories_interface::RepositoriesInterface,
            ) -> std::pin::Pin<
                Box<dyn Future<Output = crate::usecase::error::Result<T>> + Send + 'tx>,
            > + Send
            + 'a,
    {
        let mut db = self.db.clone();

        Box::pin(async move {
            let tx = db.transaction().await.map_err(UsecaseError::from)?;
            let mut ctx = ToastyRepositories::new(tx);
            let result = operation(&mut ctx).await;

            match result {
                Ok(_) => {
                    ctx.executor.commit().await.map_err(UsecaseError::from)?;
                }
                Err(_) => {
                    ctx.executor.rollback().await.map_err(UsecaseError::from)?;
                }
            }

            result
        })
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
