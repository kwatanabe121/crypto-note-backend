use axum::{
    Extension, Json, Router,
    extract::State,
    http::StatusCode,
    routing::{delete, get},
};
use axum_extra::extract::{CookieJar, cookie::Cookie};

use crate::{
    presentation::session::response::GetSessionResponse,
    usecase::{
        error::UsecaseError, port::service::authentication_service::AuthenticationServiceInterface,
        service::dto::user_session::SessionInfo,
    },
    utility::base64::base64encode,
};

#[derive(Clone)]
struct SessionHandlerState<A: AuthenticationServiceInterface> {
    auth_service: A,
}

pub fn create_session_handler<A: AuthenticationServiceInterface + Clone + Send + Sync + 'static>(
    auth_service: A,
) -> Router {
    Router::new()
        .route("/", get(get_session))
        .route("/revoke", delete(revoke_session::<A>))
        .with_state(SessionHandlerState { auth_service })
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

async fn revoke_session<A: AuthenticationServiceInterface>(
    session_info: Extension<SessionInfo>,
    jar: CookieJar,
    State(mut state): State<SessionHandlerState<A>>,
) -> Result<(CookieJar, StatusCode), UsecaseError> {
    state
        .auth_service
        .revoke_session(session_info.session_token.clone())
        .await?;

    let jar = jar.remove(Cookie::build("session_token").path("/"));

    Ok((jar, StatusCode::NO_CONTENT))
}

#[cfg(test)]
pub mod tests;
