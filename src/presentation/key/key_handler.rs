use axum::{
    Extension, Json, Router,
    extract::{Query, State},
    routing::get,
};

use crate::{
    presentation::key::request::GetUserMasterKeyRequestParameter,
    usecase::{
        error::{UsecaseError, ValidationError},
        port::{
            persistence::dto::user_master_key_dto::UserMasterKeyWrap,
            service::key_service::KeyServiceInterface,
        },
        service::dto::user_session::SessionInfo,
    },
    utility::base64::base64decode,
};

#[derive(Clone)]
struct KeyHandlerState<K: KeyServiceInterface> {
    key_service: K,
}

pub fn create_key_handler<K: KeyServiceInterface + Clone + Send + Sync + 'static>(
    key_service: K,
) -> Router {
    Router::new()
        .route("/user_master_key", get(get_user_master_key_wrap))
        .with_state(KeyHandlerState { key_service })
}

async fn get_user_master_key_wrap<K: KeyServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<KeyHandlerState<K>>,
    Query(req): Query<GetUserMasterKeyRequestParameter>,
) -> Result<Json<UserMasterKeyWrap>, UsecaseError> {
    let GetUserMasterKeyRequestParameter { passkey_cred_id } = req;

    let passkey_cred_id = base64decode(passkey_cred_id)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    let key_wrap = state
        .key_service
        .get_user_master_key_wrap(session_info.user_id, passkey_cred_id)
        .await?;

    Ok(Json(key_wrap))
}
