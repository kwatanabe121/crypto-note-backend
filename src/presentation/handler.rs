use std::time::Duration;

use axum::{Router, http::StatusCode, middleware, routing::get};
use tower_http::{
    timeout::TimeoutLayer,
    trace::{DefaultMakeSpan, DefaultOnRequest, DefaultOnResponse, TraceLayer},
};
use tracing::Level;

use crate::{
    presentation::middleware::authentication_middleware::{
        AuthMiddlewareState, require_authenticated,
    },
    usecase::port::service::authentication_service::AuthenticationServiceInterface,
};

pub fn create_handler<A: AuthenticationServiceInterface + Clone + Send + Sync + 'static>(
    auth_handler: Router,
    key_handler: Router,
    vault_handler: Router,
    session_handler: Router,
    auth_middleware_state: AuthMiddlewareState<A>,
) -> Router {
    // ログ設定
    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(DefaultMakeSpan::new())
        .on_request(DefaultOnRequest::new().level(Level::INFO))
        .on_response(DefaultOnResponse::new().level(Level::INFO))
        .make_span_with(DefaultMakeSpan::new().level(Level::INFO));

    // ログイン認証ミドルウェア
    let require_authenticated_middleware =
        middleware::from_fn_with_state(auth_middleware_state, require_authenticated);

    Router::new()
        .nest("/vault", vault_handler)
        .nest("/session", session_handler)
        .nest("/key", key_handler)
        .route_layer(require_authenticated_middleware)
        .nest("/auth", auth_handler)
        .route("/healthcheck", get(health_check))
        .layer(trace_layer)
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_mins(5),
        ))
}

async fn health_check() -> &'static str {
    "healthcheck ok"
}

#[cfg(test)]
pub mod tests;
