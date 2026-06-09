use diesel::r2d2::ConnectionManager;
use r2d2::PooledConnection;

use crate::{
    infrastructure::{DbConnPool, DbConnection},
    usecase::error::{DbError, Result, UsecaseError},
};

pub mod notes_repository;

pub fn get_conn_from_pool(
    pool: DbConnPool,
) -> Result<PooledConnection<ConnectionManager<DbConnection>>> {
    pool.get().map_err(|e| {
        tracing::error!(error = %e);
        UsecaseError::Db(DbError::ConnectionFailed)
    })
}
