use std::env;

use aws_config::BehaviorVersion;
use crypto_note::{
    infrastructure::persistence::{
        s3_client_service::S3ClientService,
        s3_constants::content_payload_bucket,
        toasty::{
            toasty_repository::ToastyRepository, toasty_transaction_runner::ToastyTransactionRunner,
        },
    },
    usecase::{
        port::service::cleanup_service::CleanupServiceInterface,
        service::cleanup_service::CleanupService,
    },
};
#[cfg(debug_assertions)]
use dotenvy::dotenv;
use lambda_runtime::{Error, LambdaEvent, service_fn};

async fn handler(_: LambdaEvent<serde_json::Value>) -> Result<(), Error> {
    // s3 client
    let builder = aws_config::defaults(BehaviorVersion::latest());

    #[cfg(debug_assertions)]
    let builder = builder
        .endpoint_url("http://localstack:4566")
        .profile_name("localstack");

    let config = builder.load().await;
    let s3_builder = aws_sdk_s3::config::Builder::from(&config);

    #[cfg(debug_assertions)]
    let s3_builder = s3_builder.force_path_style(true);

    let s3_config = s3_builder.build();
    let client = aws_sdk_s3::Client::from_conf(s3_config);
    let s3_client = S3ClientService::new(client);

    // DB connection
    let url = env::var("DATABASE_URL").expect("DATABASE_URL is missing in env");
    let db = toasty::Db::builder()
        .models(crypto_note::models())
        .connect(&url)
        .await
        .expect("failed to establish connection to db");

    // repositories
    let repository = ToastyRepository::new(db.clone(), s3_client.clone());

    // transaction runner
    let transaction_runner = ToastyTransactionRunner::new(db.clone(), s3_client.clone());

    // cleanup service
    let mut cleanup_service = CleanupService::new(repository, transaction_runner, s3_client);

    // cleanup
    cleanup_service.cleanup().await.expect("cleanup failed");

    tracing::info!("cleanup completed");

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    #[cfg(debug_assertions)]
    dotenv().ok();

    content_payload_bucket();

    // log setting
    tracing_subscriber::fmt::init();

    lambda_runtime::run(service_fn(handler)).await
}
