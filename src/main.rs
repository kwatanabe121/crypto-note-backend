use axum::{Router, routing::get};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/healthcheck", get(health_check));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("failed to bind port 8080");

    axum::serve(listener, app).await.expect("server failed");
}

async fn health_check() -> &'static str {
    "healthcheck ok"
}
