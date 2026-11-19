use axum::{
    Extension, Json, Router,
    extract::{Query, State},
    routing::get,
};

use crate::{
    presentation::key::{
        request::{GetUserMasterKeyRequestParameter, GetVaultKeyRequestParameter},
        response::{GetUserMasterKeyResponseParameter, GetVaultKeyResponseParameter},
    },
    usecase::{
        error::{UsecaseError, ValidationError},
        port::service::key_service::KeyServiceInterface,
        service::dto::user_session::SessionInfo,
    },
    utility::base64::{base64decode, base64encode},
};

#[derive(Clone)]
struct KeyHandlerState<K: KeyServiceInterface> {
    key_service: K,
}

pub fn create_key_handler<K: KeyServiceInterface + Clone + Send + Sync + 'static>(
    key_service: K,
) -> Router {
    Router::new()
        .route("/vault_key", get(get_vault_key_wrap::<K>))
        .route("/user_master_key", get(get_user_master_key_wrap))
        .with_state(KeyHandlerState { key_service })
}

async fn get_user_master_key_wrap<K: KeyServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<KeyHandlerState<K>>,
    Query(req): Query<GetUserMasterKeyRequestParameter>,
) -> Result<Json<GetUserMasterKeyResponseParameter>, UsecaseError> {
    let GetUserMasterKeyRequestParameter { passkey_cred_id } = req;

    let passkey_cred_id = base64decode(passkey_cred_id)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    let key_wrap = state
        .key_service
        .get_user_master_key_wrap(session_info.user_id, passkey_cred_id)
        .await?;

    Ok(Json(GetUserMasterKeyResponseParameter {
        user_master_key_id: key_wrap.user_master_key_id,
        key_wrap: base64encode(key_wrap.key_wrap),
    }))
}

async fn get_vault_key_wrap<K: KeyServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<KeyHandlerState<K>>,
    Query(req): Query<GetVaultKeyRequestParameter>,
) -> Result<Json<GetVaultKeyResponseParameter>, UsecaseError> {
    let (vault_key, key_wrap) = state
        .key_service
        .get_vault_key_wrap(req.vault_key_id, session_info.user_id)
        .await?;

    Ok(Json(GetVaultKeyResponseParameter {
        vault_key_id: vault_key.id,
        wrapper_user_master_key_id: key_wrap.wrapper_user_master_key_id,
        key_wrap: base64encode(key_wrap.key_wrap),
        vault_name: base64encode(vault_key.vault_name),
        sign_key_seed_wrap: base64encode(vault_key.sign_key_seed_wrap),
    }))
}
