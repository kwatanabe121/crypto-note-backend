use axum::{http::StatusCode, response::IntoResponse};

/// usecase層におけるResult型
pub type Result<T> = std::result::Result<T, UsecaseError>;

/// エラー型
#[derive(Debug, PartialEq)]
pub enum UsecaseError {
    Db(DbError),
    Validation(ValidationError),
    Application(ApplicationError),
    Verification(VerificationError),
    Session(SessionError),
    RequestSession(RequestSessionError),
    InternalServerError,
    Forbidden,
}

#[derive(Debug, PartialEq)]
pub enum DbError {
    ConnectionFailed,
    RecordNotFound,
    QueryFailed,
    NotModified,
}

#[derive(Debug, PartialEq)]
pub enum ValidationError {
    OctetStreamParseError,
    NothingToUpdate,
    EmailUnmatched,
    Bas64DecodeFailed,
    InvalidJsonFormat,
    UserAlreadyExists,
    InvalidRequestParameter,
    NoMetadata,
    ParentNodeIsNotInSameVault,
    ParentNodeIsNotDirectory,
    VaultKeyIdUnmatched,
    NoContent,
    ContentIsUnnecessary,
}

#[derive(Debug, PartialEq)]
pub enum ApplicationError {
    InconsistentData,
    StorageQuotaExceeded,
    CannotDeleteLastRevision,
}

#[derive(Debug, PartialEq)]
pub enum VerificationError {
    ChallengeVerificationFailed,
    PasskeyNotFound,
    FailedToVerifySignature,
}

#[derive(Debug, PartialEq)]
pub enum SessionError {
    Expired,
    Revoked,
    ConfirmationFailed,
}

#[derive(Debug, PartialEq)]
pub enum RequestSessionError {
    Expired,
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
                DbError::RecordNotFound => {
                    (StatusCode::NOT_FOUND, "record not found").into_response()
                }
                DbError::QueryFailed => {
                    (StatusCode::INTERNAL_SERVER_ERROR, "query failed").into_response()
                }
                DbError::NotModified => (StatusCode::BAD_REQUEST, "not modified").into_response(),
            },
            UsecaseError::Validation(e) => match e {
                ValidationError::OctetStreamParseError => {
                    (StatusCode::BAD_REQUEST, "failed to parse octet-stream").into_response()
                }
                ValidationError::NothingToUpdate => {
                    (StatusCode::BAD_REQUEST, "nothing to update").into_response()
                }
                ValidationError::EmailUnmatched => {
                    (StatusCode::BAD_REQUEST, "email unmatched").into_response()
                }
                ValidationError::Bas64DecodeFailed => {
                    (StatusCode::BAD_REQUEST, "base64 decode failed").into_response()
                }
                ValidationError::InvalidJsonFormat => {
                    (StatusCode::BAD_REQUEST, "invalid json format").into_response()
                }
                ValidationError::UserAlreadyExists => {
                    (StatusCode::BAD_REQUEST, "user already exists").into_response()
                }
                ValidationError::InvalidRequestParameter => {
                    (StatusCode::BAD_REQUEST, "invalid request parameter").into_response()
                }
                ValidationError::NoMetadata => {
                    (StatusCode::BAD_REQUEST, "no metadata").into_response()
                }
                ValidationError::ParentNodeIsNotInSameVault => {
                    (StatusCode::BAD_REQUEST, "parent node is not in same vault").into_response()
                }
                ValidationError::ParentNodeIsNotDirectory => {
                    (StatusCode::BAD_REQUEST, "parent node is not directory").into_response()
                }
                ValidationError::VaultKeyIdUnmatched => {
                    (StatusCode::BAD_REQUEST, "vault key id unmatched").into_response()
                }
                ValidationError::NoContent => {
                    (StatusCode::BAD_REQUEST, "no content").into_response()
                }
                ValidationError::ContentIsUnnecessary => {
                    (StatusCode::BAD_REQUEST, "content is unnecessary").into_response()
                }
            },
            UsecaseError::Application(e) => match e {
                ApplicationError::InconsistentData => {
                    (StatusCode::INTERNAL_SERVER_ERROR, "inconsistent data").into_response()
                }
                ApplicationError::StorageQuotaExceeded => {
                    (StatusCode::BAD_REQUEST, "storage quota exceeded").into_response()
                }
                ApplicationError::CannotDeleteLastRevision => {
                    (StatusCode::BAD_REQUEST, "cannot delete last revision").into_response()
                }
            },
            UsecaseError::Verification(e) => match e {
                VerificationError::ChallengeVerificationFailed => {
                    (StatusCode::UNAUTHORIZED, "failed to verify challenge").into_response()
                }
                VerificationError::PasskeyNotFound => {
                    (StatusCode::UNAUTHORIZED, "passkey not found").into_response()
                }
                VerificationError::FailedToVerifySignature => {
                    (StatusCode::BAD_REQUEST, "failed to verify signature").into_response()
                }
            },
            UsecaseError::Session(e) => match e {
                SessionError::Expired => {
                    (StatusCode::UNAUTHORIZED, "session expired").into_response()
                }
                SessionError::Revoked => {
                    (StatusCode::UNAUTHORIZED, "session revoked").into_response()
                }
                SessionError::ConfirmationFailed => {
                    (StatusCode::UNAUTHORIZED, "session confirmation failed").into_response()
                }
            },
            UsecaseError::RequestSession(e) => match e {
                RequestSessionError::Expired => {
                    (StatusCode::UNAUTHORIZED, "request session expired").into_response()
                }
            },
            UsecaseError::InternalServerError => {
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error").into_response()
            }
            UsecaseError::Forbidden => (StatusCode::FORBIDDEN, "forbidden").into_response(),
        }
    }
}
