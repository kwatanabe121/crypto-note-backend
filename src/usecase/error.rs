use axum::{http::StatusCode, response::IntoResponse};

/// usecase層におけるResult型
pub type Result<T> = std::result::Result<T, UsecaseError>;

/// エラー型
#[derive(Debug)]
pub enum UsecaseError {
    Db(DbError),
    Notes(NotesServiceError),
}

#[derive(Debug)]
pub enum DbError {
    ConnectionFailed,
    QueryFailed,
}

#[derive(Debug)]
pub enum NotesServiceError {
    NoteNotFound,
}

// conversion to http error response
impl IntoResponse for UsecaseError {
    fn into_response(self) -> axum::response::Response {
        match self {
            UsecaseError::Db(e) => match e {
                DbError::ConnectionFailed => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "failed to establish database connection",
                )
                    .into_response(),
                DbError::QueryFailed => {
                    (StatusCode::INTERNAL_SERVER_ERROR, "query failed").into_response()
                }
            },
            UsecaseError::Notes(e) => match e {
                NotesServiceError::NoteNotFound => {
                    (StatusCode::NOT_FOUND, "note not found").into_response()
                }
            },
        }
    }
}
