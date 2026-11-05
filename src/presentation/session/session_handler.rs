use axum::{Extension, Json, Router, routing::get};

use crate::{
    presentation::session::response::GetSessionResponse,
    usecase::{error::UsecaseError, service::dto::user_session::SessionInfo},
    utility::base64::base64encode,
};

pub fn create_session_handler() -> Router {
    Router::new().route("/", get(get_session))
}

async fn get_session(
    session_info: Extension<SessionInfo>,
) -> Result<Json<GetSessionResponse>, UsecaseError> {
    let response = Json(GetSessionResponse {
        user_id: session_info.user_id,
        passkey_id: session_info.passkey_id,
        passkey_cred_id: base64encode(session_info.passkey_cred_id.clone()),
    });

    Ok(response)
}

#[cfg(test)]
pub mod tests;
