use axum::{Router, routing::get};

pub fn create_handler(auth_handler: Router, vault_handler: Router) -> Router {
    Router::new()
        .route("/healthcheck", get(health_check))
        .nest("/auth", auth_handler)
        .nest("/vault", vault_handler)
}

async fn health_check() -> &'static str {
    "healthcheck ok"
}
