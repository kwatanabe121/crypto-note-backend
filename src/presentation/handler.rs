use axum::{Router, routing::get};

use crate::{
    presentation::authentication::auth_handler::create_auth_handler,
    usecase::port::service::authentication_service::AuthenticationServiceInterface,
};

pub fn create_handler<A>(authentication_service: A) -> Router
where
    A: AuthenticationServiceInterface + Clone + Sync + Send + 'static,
{
    Router::new()
        .route("/healthcheck", get(health_check))
        .nest("/auth", create_auth_handler(authentication_service))
}

async fn health_check() -> &'static str {
    "healthcheck ok"
}
