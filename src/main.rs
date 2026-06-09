use std::{env, sync::Arc};

use axum::Router;
use crypto_note::{
    infrastructure::{DbConnection, repository::notes_repository::NotesRepository},
    presentation::handler::create_handler,
    usecase::notes_service::NotesService,
};
use diesel::r2d2::ConnectionManager;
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
    let manager = ConnectionManager::<DbConnection>::new(url);
    let pool = r2d2::Pool::builder()
        .build(manager)
        .expect("failed to establish db connection pool");

    // notes repository
    let notes_repository = Arc::new(NotesRepository::new(pool.clone()));

    // notes service
    let notes_service = Arc::new(NotesService::new(notes_repository.clone()));

    // run server
    let app = Router::new().nest(
        "/api",
        create_handler(notes_service.clone()).layer(TraceLayer::new_for_http()),
    );

    let addr = "0.0.0.0:8080";
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind port 8080");
    info!("server is listening on {addr}");

    axum::serve(listener, app).await.expect("server failed");
}
