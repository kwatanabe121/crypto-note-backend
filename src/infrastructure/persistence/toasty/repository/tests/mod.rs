use toasty::Db;
use tokio_postgres::NoTls;
use uuid::Uuid;

use crate::models;

pub mod toasty_passkey_repository;

struct TestDb {
    client: Option<tokio_postgres::Client>,
    db: Option<Db>,
    dbname: String,
}

impl TestDb {
    async fn new() -> Self {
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
        let ddl = include_str!("../../../../../../toasty/migrations/20260924_101110_migration.sql");
        client
            .batch_execute(&ddl)
            .await
            .expect("failed to create tables");

        let add_fk = include_str!("../../../../../../toasty/custom_sql/add_fk.sql");
        client
            .batch_execute(&add_fk)
            .await
            .expect("failed to add foreign key constraints");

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

    async fn seed_user(&self) {
        if let Some(client) = &self.client {
            let sql = include_str!("seed_test_user.sql");
            client.batch_execute(&sql).await.expect("query failed");
        }
    }

    async fn toasty_db(&mut self) -> &mut Db {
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
