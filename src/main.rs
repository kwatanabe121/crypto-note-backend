use std::env;

use axum::Router;
use crypto_note::{
    infrastructure::{
        mail::resend::resend_mail_service::ResendMailService,
        persistence::toasty::{
            toasty_repository::ToastyRepository, toasty_transaction_runner::ToastyTransactionRunner,
        },
    },
    presentation::handler::create_handler,
    usecase::service::authentication_service::AuthenticationService,
};
use dotenvy::dotenv;
use tower_http::trace::TraceLayer;
use tracing::info;

#[tokio::main]
async fn main() {
    // load .env if exists
    #[cfg(debug_assertions)]
    dotenv().ok();

    // log setting
    tracing_subscriber::fmt::init();

    // DB connection
    let url = env::var("DATABASE_URL").expect("DATABASE_URL is missing in env");
    let db = toasty::Db::builder()
        .models(crypto_note::models())
        .connect(&url)
        .await
        .expect("failed to establish connection to db");

    // repositories
    let repository = ToastyRepository::new(db.clone());

    // transaction runner
    let transaction_runner = ToastyTransactionRunner::new(db.clone());

    // mail
    let mail_service = ResendMailService::new().expect("failed to initialize resend mail service");

    // authentication service
    let authentication_service =
        AuthenticationService::new(repository, mail_service, transaction_runner)
            .expect("failed to initialize authentication service");

    // run server
    let app = Router::new().nest(
        "/api",
        create_handler(authentication_service).layer(TraceLayer::new_for_http()),
    );

    let addr = "0.0.0.0:8080";
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind port 8080");
    info!("server is listening on {addr}");

    axum::serve(listener, app).await.expect("server failed");
}
