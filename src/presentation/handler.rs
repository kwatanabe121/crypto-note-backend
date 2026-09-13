use axum::{Router, routing::get};

pub fn create_handler<T>(_notes_service: T) -> Router
where
    T: Clone + Sync + Send + 'static,
{
    Router::new().route("/healthcheck", get(health_check))
}

async fn health_check() -> &'static str {
    "healthcheck ok"
}
