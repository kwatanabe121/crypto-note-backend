use axum::{Router, routing::get};

pub fn create_handler() -> Router {
    Router::new().route("/healthcheck", get(health_check))
}

async fn health_check() -> &'static str {
    "healthcheck ok"
}
