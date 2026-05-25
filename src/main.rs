use axum::Router;
use crypto_note::presentation::handler::create_handler;
use dotenvy::dotenv;
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() {
    // load .env if exists
    #[cfg(debug_assertions)]
    dotenv().ok();

    // log setting
    tracing_subscriber::fmt::init();

    // run server
    let app = Router::new().nest("/api", create_handler().layer(TraceLayer::new_for_http()));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("failed to bind port 8080");

    axum::serve(listener, app).await.expect("server failed");
}
