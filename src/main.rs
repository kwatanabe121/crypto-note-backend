use axum::Router;
use crypto_note::presentation::handler::create_handler;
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

    // run server
    let app = Router::new().nest("/api", create_handler().layer(TraceLayer::new_for_http()));

    let addr = "0.0.0.0:8080";
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind port 8080");
    info!("server is listening on {addr}");

    axum::serve(listener, app).await.expect("server failed");
}
