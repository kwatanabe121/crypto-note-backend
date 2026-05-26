use std::sync::Arc;

use axum::{Router, routing::get};

use crate::{
    presentation::notes::handler::create_notes_handler, usecase::notes_service::NotesUsecase,
};

pub fn create_handler<T: NotesUsecase>(notes_service: Arc<T>) -> Router
where
    T: Clone + Sync + Send + 'static,
{
    Router::new()
        .route("/healthcheck", get(health_check))
        .nest("/notes", create_notes_handler(notes_service))
}

async fn health_check() -> &'static str {
    "healthcheck ok"
}
