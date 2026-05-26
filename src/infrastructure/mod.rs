use diesel::{PgConnection, r2d2::ConnectionManager};
use r2d2::Pool;

pub mod model;
pub mod repository;

pub type DbConnection = PgConnection;
pub type DbConnPool = Pool<ConnectionManager<DbConnection>>;
