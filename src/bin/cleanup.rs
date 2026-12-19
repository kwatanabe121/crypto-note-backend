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
    run_cleanup().await
}

async fn run_cleanup() -> Result<(), Error> {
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

    // secrets manager
    let secrets = aws_sdk_secretsmanager::Client::new(&config);

    // DB connection
    let arn = env::var("SECRET_ARN_DATABASE_URL").expect("SECRET_ARN_DATABASE_URL not set");
    let url_secret = secrets
        .get_secret_value()
        .secret_id(arn)
        .send()
        .await
        .expect("failed to get database url secret");
    let url = url_secret.secret_string().unwrap().to_string();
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
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_ansi(false)
        .init();

    match env::args().nth(1).as_deref() {
        Some("--once") => run_cleanup().await,
        None => lambda_runtime::run(service_fn(handler)).await,
        Some(_) => Err("expected --once or no argument for Lambda".into()),
    }
}
