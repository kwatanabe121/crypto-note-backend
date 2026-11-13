pub mod model;
pub mod repository;
pub mod toasty_repository;
pub mod toasty_transaction_runner;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod test_db {
    use toasty::Db;
    use tokio_postgres::{NoTls, Row, error::SqlState, types::ToSql};
    use uuid::Uuid;

    use crate::models;

    pub struct TestDb {
        client: Option<tokio_postgres::Client>,
        db: Option<Db>,
        dbname: String,
    }

    impl TestDb {
        pub async fn new() -> Self {
            // DB接続
            let host = "db";
            let port = 5432;
            let user = "developer";
            let password = "developer";
            let dbname = "crypto_note_test";
            let connection_string = format!(
                "host={} port={} user={} password={} dbname={}",
                host, port, user, password, dbname
            );
            let (client, connection) = tokio_postgres::connect(&connection_string, NoTls)
                .await
                .expect("failed to initialize tokio_postgres");
            let handle = tokio::spawn(async move {
                connection.await.expect("failed to connect to db");
            });

            // データベース作成
            let dbname = Uuid::new_v4().to_string().replace("-", "_");
            let dbname = format!("testdb_{}", dbname);
            let create_db_sql = format!("CREATE DATABASE {};", dbname);
            client
                .batch_execute(&create_db_sql)
                .await
                .expect("failed to create database");

            drop(client);
            handle.await.unwrap();

            // 新規データベース接続
            let connection_string = format!(
                "host={} port={} user={} password={} dbname={}",
                host, port, user, password, dbname
            );
            let (client, connection) = tokio_postgres::connect(&connection_string, NoTls)
                .await
                .expect("failed to initialize tokio_postgres");
            tokio::spawn(async move {
                connection.await.expect("failed to connect to db");
            });

            // マイグレーション
            let ddl = include_str!("../../../../toasty/migrations/20261113_100405_migration.sql");
            client
                .batch_execute(&ddl)
                .await
                .expect("failed to create tables");

            // toasty
            let url = format!("postgres://developer:developer@db:5432/{}", dbname);
            let db = Db::builder()
                .models(models())
                .connect(&url)
                .await
                .expect("failed to create toasty db connection");

            Self {
                client: Some(client),
                db: Some(db),
                dbname,
            }
        }

        pub async fn execute_sql(&self, sql: &str) {
            if let Some(client) = &self.client {
                client.batch_execute(sql).await.unwrap();
            }
        }

        pub async fn query(
            &self,
            sql: &str,
            params: &[&(dyn ToSql + Sync)],
        ) -> Result<Vec<Row>, tokio_postgres::Error> {
            if let Some(client) = &self.client {
                client.query(sql, params).await
            } else {
                panic!("no client");
            }
        }

        pub async fn query_one(
            &self,
            sql: &str,
            params: &[&(dyn ToSql + Sync)],
        ) -> Result<Row, tokio_postgres::Error> {
            if let Some(client) = &self.client {
                client.query_one(sql, params).await
            } else {
                panic!("no client");
            }
        }

        pub async fn query_opt(
            &self,
            sql: &str,
            params: &[&(dyn ToSql + Sync)],
        ) -> Result<Option<Row>, tokio_postgres::Error> {
            if let Some(client) = &self.client {
                client.query_opt(sql, params).await
            } else {
                panic!("no client");
            }
        }

        pub async fn toasty_db(&mut self) -> &mut Db {
            if let Some(db) = &mut self.db {
                db
            } else {
                panic!("db is already dropped")
            }
        }
    }

    impl Drop for TestDb {
        fn drop(&mut self) {
            let host = "db";
            let port = 5432;
            let user = "developer";
            let password = "developer";
            let dbname = "crypto_note_test";
            let connection_string = format!(
                "host={} port={} user={} password={} dbname={}",
                host, port, user, password, dbname
            );
            let test_dbname = self.dbname.clone();

            if let Some(client) = self.client.take() {
                drop(client);
            }
            if let Some(db) = self.db.take() {
                drop(db);
            }

            let handle = tokio::spawn(async move {
                let (client, connection) = tokio_postgres::connect(&connection_string, NoTls)
                    .await
                    .expect("failed to initialize tokio_postgres");

                tokio::spawn(async move {
                    connection.await.expect("failed to connect to db");
                });

                let sql = format!("DROP DATABASE {}", test_dbname);
                client
                    .batch_execute(&sql)
                    .await
                    .expect("failed to drop test database");
            });

            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(handle).unwrap();
            });
        }
    }

    pub fn pg_error_code_check(
        mut err: Option<&(dyn std::error::Error + 'static)>,
        code: SqlState,
    ) -> bool {
        while let Some(e) = err {
            if let Some(pg_err) = e.downcast_ref::<tokio_postgres::Error>() {
                return pg_err
                    .as_db_error()
                    .is_some_and(|db_err| *db_err.code() == code); // foreign key violation error code: 23503
            }
            err = e.source()
        }
        false
    }
}
