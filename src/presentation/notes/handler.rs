use std::sync::Arc;

use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{Path, State},
    response::IntoResponse,
    routing::{get, post},
};
use serde::Serialize;
use uuid::Uuid;

use crate::usecase::{
    dto::{
        AppDateTime,
        notes::{CreateNoteInput, Note, NoteId, UpdateNoteInput},
        users::UserId,
    },
    notes_service::NotesUsecase,
};

// create Router for endpoints associated with notes
pub fn create_notes_handler<T>(notes_service: Arc<T>) -> Router
where
    T: NotesUsecase + Clone + Sync + Send + 'static,
{
    let state = NotesHandlerState { notes_service };
    Router::new()
        .route("/", post(create_note))
        .route(
            "/{id}",
            get(get_note_metadata_by_id)
                .put(update_note)
                .delete(delete_note),
        )
        .route("/{id}/body", get(get_note_body_by_id))
        .with_state(state)
}

#[derive(Clone)]
struct NotesHandlerState<T: NotesUsecase> {
    notes_service: Arc<T>,
}

#[derive(Serialize)]
struct NoteResponse {
    id: NoteId,
    user_id: UserId,
    encryption_version: i32,
    created_at: AppDateTime,
    updated_at: AppDateTime,
}

impl From<Note> for NoteResponse {
    fn from(value: Note) -> Self {
        NoteResponse {
            id: value.id,
            user_id: value.user_id,
            encryption_version: value.encryption_version,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

async fn get_note_metadata_by_id<T: NotesUsecase>(
    State(state): State<NotesHandlerState<T>>,
    Path(note_id): Path<Uuid>,
) -> impl IntoResponse {
    state
        .notes_service
        .get_from_id(note_id)
        .await
        .map(|note| Json::<NoteResponse>(note.into()))
}

async fn get_note_body_by_id<T: NotesUsecase>(
    State(state): State<NotesHandlerState<T>>,
    Path(note_id): Path<Uuid>,
) -> impl IntoResponse {
    state
        .notes_service
        .get_from_id(note_id)
        .await
        .map(|note| Body::from(note.body).into_response())
}
async fn create_note<T: NotesUsecase>(
    State(state): State<NotesHandlerState<T>>,
    body: Bytes,
) -> impl IntoResponse {
    state
        .notes_service
        .create(CreateNoteInput {
            user_id: Uuid::from_u128(0), // TODO
            body: body.to_vec(),
            encryption_version: 0,
        })
        .await
        .map(|note| Json::<NoteResponse>(note.into()))
}

async fn update_note<T: NotesUsecase>(
    State(state): State<NotesHandlerState<T>>,
    Path(note_id): Path<Uuid>,
    body: Bytes,
) -> impl IntoResponse {
    state
        .notes_service
        .update(UpdateNoteInput {
            id: note_id,
            body: Some(body.to_vec()),
            encryption_version: None, // TODO
        })
        .await
        .map(|note| Json::<NoteResponse>(note.into()))
}

async fn delete_note<T: NotesUsecase>(
    State(state): State<NotesHandlerState<T>>,
    Path(note_id): Path<Uuid>,
) -> impl IntoResponse {
    state.notes_service.delete(note_id).await
}
