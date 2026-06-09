use std::sync::Arc;

use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{Multipart, Path, State},
    response::IntoResponse,
    routing::{get, post},
};
use serde::Serialize;
use uuid::Uuid;

use crate::{
    presentation::notes::request::UpdateNoteMetadata,
    usecase::{
        dto::{
            AppDateTime,
            notes::{CreateNoteInput, Note, NoteId, UpdateNoteInput},
            users::UserId,
        },
        error::{UsecaseError, ValidationError},
        notes_service::NotesUsecase,
    },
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
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut input = UpdateNoteInput {
        id: note_id,
        body: None,
        encryption_version: None,
    };

    // parse multipart
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_e| UsecaseError::Validation(ValidationError::MultipartParseFailed))?
    {
        match field.name() {
            Some("body") => {
                let body = field
                    .bytes()
                    .await
                    .map_err(|_e| UsecaseError::Validation(ValidationError::MultipartParseFailed))?
                    .to_vec();
                input.body = Some(body);
            }
            Some("metadata") => {
                let metadata = serde_json::from_str::<UpdateNoteMetadata>(
                    &field.text().await.map_err(|_e| {
                        UsecaseError::Validation(ValidationError::MultipartParseFailed)
                    })?,
                )
                .map_err(|_e| UsecaseError::Validation(ValidationError::MultipartParseFailed))?;
                input.encryption_version = metadata.encryption_version;
            }
            None | Some(_) => {}
        }
    }

    if input.body.is_none() && input.encryption_version.is_none() {
        return Err(UsecaseError::Validation(ValidationError::NothingToUpdate));
    }

    state
        .notes_service
        .update(input)
        .await
        .map(|note| Json::<NoteResponse>(note.into()))
}

async fn delete_note<T: NotesUsecase>(
    State(state): State<NotesHandlerState<T>>,
    Path(note_id): Path<Uuid>,
) -> impl IntoResponse {
    state.notes_service.delete(note_id).await
}

#[cfg(test)]
mod tests {
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
    };

    use async_trait::async_trait;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use chrono::Utc;
    use serde_json::Value;
    use tower::ServiceExt;

    use super::*;
    use crate::usecase::{
        dto::notes::{CreateNoteInput, UpdateNoteInput},
        error::{NotesServiceError, Result, UsecaseError},
    };

    #[derive(Clone, Default)]
    struct TestNotesUsecase {
        notes: Arc<Mutex<HashMap<Uuid, Note>>>,
        create_inputs: Arc<Mutex<Vec<CreateNoteInput>>>,
        update_inputs: Arc<Mutex<Vec<UpdateNoteInput>>>,
        delete_inputs: Arc<Mutex<Vec<Uuid>>>,
    }

    #[async_trait]
    impl NotesUsecase for TestNotesUsecase {
        async fn get_from_id(&self, id: NoteId) -> Result<Note> {
            self.notes
                .lock()
                .expect("notes lock poisoned")
                .get(&id)
                .cloned()
                .ok_or(UsecaseError::Notes(NotesServiceError::NoteNotFound))
        }

        async fn create(&self, input: CreateNoteInput) -> Result<Note> {
            self.create_inputs
                .lock()
                .expect("create inputs lock poisoned")
                .push(CreateNoteInput {
                    user_id: input.user_id,
                    body: input.body.clone(),
                    encryption_version: input.encryption_version,
                });

            let note = build_note(
                Uuid::new_v4(),
                input.user_id,
                input.body,
                input.encryption_version,
            );
            self.notes
                .lock()
                .expect("notes lock poisoned")
                .insert(note.id, note.clone());
            Ok(note)
        }

        async fn update(&self, input: UpdateNoteInput) -> Result<Note> {
            self.update_inputs
                .lock()
                .expect("update inputs lock poisoned")
                .push(UpdateNoteInput {
                    id: input.id,
                    body: input.body.clone(),
                    encryption_version: input.encryption_version,
                });

            let mut notes = self.notes.lock().expect("notes lock poisoned");
            let note = notes
                .get_mut(&input.id)
                .ok_or(UsecaseError::Notes(NotesServiceError::NoteNotFound))?;
            if let Some(body) = input.body {
                note.body = body;
            }
            if let Some(encryption_version) = input.encryption_version {
                note.encryption_version = encryption_version;
            }
            note.updated_at = Utc::now();
            Ok(note.clone())
        }

        async fn delete(&self, id: NoteId) -> Result<()> {
            self.delete_inputs
                .lock()
                .expect("delete inputs lock poisoned")
                .push(id);

            self.notes
                .lock()
                .expect("notes lock poisoned")
                .remove(&id)
                .map(|_| ())
                .ok_or(UsecaseError::Notes(NotesServiceError::NoteNotFound))
        }
    }

    fn build_note(id: Uuid, user_id: Uuid, body: Vec<u8>, encryption_version: i32) -> Note {
        let now = Utc::now();
        Note {
            id,
            user_id,
            body,
            encryption_version,
            created_at: now,
            updated_at: now,
        }
    }

    fn build_app(service: Arc<TestNotesUsecase>) -> Router {
        create_notes_handler(service)
    }

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Runtime::new().expect("failed to create tokio runtime")
    }

    async fn read_json(response: axum::response::Response) -> Value {
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("failed to read response body");
        serde_json::from_slice(&body).expect("failed to parse response json")
    }

    #[test]
    fn get_note_metadata_returns_json_without_body() {
        runtime().block_on(async {
            let service = Arc::new(TestNotesUsecase::default());
            let note_id = Uuid::new_v4();
            let user_id = Uuid::new_v4();
            service.notes.lock().expect("notes lock poisoned").insert(
                note_id,
                build_note(note_id, user_id, b"secret body".to_vec(), 3),
            );

            let response = build_app(service)
                .oneshot(
                    Request::builder()
                        .uri(format!("/{note_id}"))
                        .body(Body::empty())
                        .expect("failed to build request"),
                )
                .await
                .expect("request failed");

            assert_eq!(response.status(), StatusCode::OK);
            let json = read_json(response).await;
            assert_eq!(json["id"], note_id.to_string());
            assert_eq!(json["user_id"], user_id.to_string());
            assert_eq!(json["encryption_version"], 3);
            assert!(json.get("body").is_none());
        });
    }

    #[test]
    fn get_note_body_returns_raw_body() {
        runtime().block_on(async {
            let service = Arc::new(TestNotesUsecase::default());
            let note_id = Uuid::new_v4();
            service.notes.lock().expect("notes lock poisoned").insert(
                note_id,
                build_note(note_id, Uuid::new_v4(), b"raw encrypted bytes".to_vec(), 1),
            );

            let response = build_app(service)
                .oneshot(
                    Request::builder()
                        .uri(format!("/{note_id}/body"))
                        .body(Body::empty())
                        .expect("failed to build request"),
                )
                .await
                .expect("request failed");

            assert_eq!(response.status(), StatusCode::OK);
            let body = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("failed to read response body");
            assert_eq!(&body[..], b"raw encrypted bytes");
        });
    }

    #[test]
    fn create_note_passes_request_body_to_usecase() {
        runtime().block_on(async {
            let service = Arc::new(TestNotesUsecase::default());
            let response = build_app(service.clone())
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/")
                        .body(Body::from("new encrypted body"))
                        .expect("failed to build request"),
                )
                .await
                .expect("request failed");

            assert_eq!(response.status(), StatusCode::OK);
            let json = read_json(response).await;
            assert_eq!(json["user_id"], Uuid::from_u128(0).to_string());
            assert_eq!(json["encryption_version"], 0);

            let inputs = service
                .create_inputs
                .lock()
                .expect("create inputs lock poisoned");
            assert_eq!(inputs.len(), 1);
            assert_eq!(inputs[0].user_id, Uuid::from_u128(0));
            assert_eq!(inputs[0].body, b"new encrypted body");
            assert_eq!(inputs[0].encryption_version, 0);
        });
    }

    #[test]
    fn update_note_passes_id_and_body_to_usecase() {
        runtime().block_on(async {
            let service = Arc::new(TestNotesUsecase::default());
            let note_id = Uuid::new_v4();
            service.notes.lock().expect("notes lock poisoned").insert(
                note_id,
                build_note(note_id, Uuid::new_v4(), b"before".to_vec(), 1),
            );

            let boundary = "----my-boundary";
            let body = format!("--{boundary}\r\nContent-Disposition: form-data; name=\"body\"\r\n\r\nafter\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"metadata\"\r\n\r\n{{\"encryption_version\": 2}}\r\n--{boundary}--");
            let response = build_app(service.clone())
                .oneshot(
                    Request::builder()
                        .method("PUT")
                        .uri(format!("/{note_id}"))
                        .header(
                            "Content-Type",
                            format!("multipart/form-data; boundary={boundary}"),
                        )
                        .body(body)
                        .expect("failed to build request"),
                )
                .await
                .expect("request failed");

            assert_eq!(response.status(), StatusCode::OK);
            // println!("{:?}", response.into_body().collect().await.expect("failed to get response body").to_bytes());
            let json = read_json(response).await;
            assert_eq!(json["id"], note_id.to_string());
            assert_eq!(json["encryption_version"], 2);

            let inputs = service
                .update_inputs
                .lock()
                .expect("update inputs lock poisoned");
            assert_eq!(inputs.len(), 1);
            assert_eq!(inputs[0].id, note_id);
            assert_eq!(inputs[0].body.as_deref(), Some(&b"after"[..]));
            assert_eq!(inputs[0].encryption_version, Some(2));
        });
    }

    #[test]
    fn delete_note_calls_usecase_and_returns_ok() {
        runtime().block_on(async {
            let service = Arc::new(TestNotesUsecase::default());
            let note_id = Uuid::new_v4();
            service.notes.lock().expect("notes lock poisoned").insert(
                note_id,
                build_note(note_id, Uuid::new_v4(), b"delete me".to_vec(), 1),
            );

            let response = build_app(service.clone())
                .oneshot(
                    Request::builder()
                        .method("DELETE")
                        .uri(format!("/{note_id}"))
                        .body(Body::empty())
                        .expect("failed to build request"),
                )
                .await
                .expect("request failed");

            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(
                service
                    .delete_inputs
                    .lock()
                    .expect("delete inputs lock poisoned")
                    .as_slice(),
                &[note_id]
            );
        });
    }

    #[test]
    fn missing_note_returns_not_found() {
        runtime().block_on(async {
            let service = Arc::new(TestNotesUsecase::default());
            let missing_id = Uuid::new_v4();

            let response = build_app(service)
                .oneshot(
                    Request::builder()
                        .uri(format!("/{missing_id}"))
                        .body(Body::empty())
                        .expect("failed to build request"),
                )
                .await
                .expect("request failed");

            assert_eq!(response.status(), StatusCode::NOT_FOUND);
            let body = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("failed to read response body");
            assert_eq!(&body[..], b"note not found");
        });
    }
}
