use axum::{
    Extension, Json, Router,
    body::Bytes,
    extract::{Path, State},
    routing::{delete, get, post},
};
use ed25519_dalek::SIGNATURE_LENGTH;

use crate::{
    presentation::vault::{
        request::{
            DeleteNodeRequestParameter, DeleteRevisionRequestParameter,
            DeleteVaultRequestParameter, GetDirectoryNodeContentRequest, GetNodePayloadRequest,
            GetNodeRequest, GetNodeRevisionRequest, GetVaultContentRequest, GetVaultRequest,
            PostAddNewRevisionRequest, PostCreateNodeRequest, PostCreateVaultRequest,
        },
        response::PostRequestChallengeResponseParameter,
    },
    usecase::{
        error::{UsecaseError, ValidationError},
        port::{
            persistence::{
                dto::ByteArray,
                vault::dto::{
                    node_dto::{DirectoryTarget, LatestNodeRevision, Node, NodeKind, NodeRevision},
                    vault_dto::Vault,
                },
            },
            service::vault_service::VaultServiceInterface,
        },
        service::dto::user_session::SessionInfo,
    },
    utility::base64::{base64decode, base64encode},
};

#[derive(Clone)]
struct VaultHandlerState<V: VaultServiceInterface> {
    pub vault_service: V,
}

pub fn create_vault_handler<V>(vault_service: V) -> Router
where
    V: VaultServiceInterface + Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/request_challenge", post(request_challenge::<V>))
        .route(
            "/node/{node_id}/{serial_number}/payload/{vault_key_id}",
            get(get_node_payload::<V>),
        )
        .route("/node/revisions", delete(delete_revision::<V>))
        .route("/node/revisions", post(add_new_revision::<V>))
        .route("/node/{node_id}/revisions", get(get_revisions::<V>))
        .route(
            "/node/{node_id}/children",
            get(get_directory_node_content::<V>),
        )
        .route("/node/{node_id}", get(get_node::<V>))
        .route("/node", delete(delete_node::<V>))
        .route("/node", post(create_node::<V>))
        .route("/{vault_id}/children", get(get_vault_content::<V>))
        .route("/{vault_id}", get(get_vault::<V>))
        .route("/", delete(delete_vault::<V>))
        .route("/", post(create_vault::<V>))
        .route("/", get(get_vault_list::<V>))
        .with_state(VaultHandlerState { vault_service })
}

async fn get_vault_list<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
) -> Result<Json<Vec<Vault>>, UsecaseError> {
    let vaults = state
        .vault_service
        .get_vault_list(session_info.user_id)
        .await?;

    Ok(Json(vaults))
}

async fn create_vault<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
    Json(req): Json<PostCreateVaultRequest>,
) -> Result<Json<Vault>, UsecaseError> {
    let PostCreateVaultRequest {
        vault_name_base64,
        sign_key_seed_wrap_base64,
        sign_public_key_base64,
        challenge_id,
        sign_base64,
        vault_key_wrap_base64,
        wrapper_user_master_key_id,
    } = req;

    // base64デコード
    let vault_name = base64decode(vault_name_base64)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;
    let sign_key_seed_wrap = base64decode(sign_key_seed_wrap_base64)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;
    let sign_public_key = base64decode(sign_public_key_base64)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;
    let sign = base64decode(sign_base64)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;
    let vault_key_wrap = base64decode(vault_key_wrap_base64)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    // 署名のバイト長チェック
    let sign: [u8; SIGNATURE_LENGTH] = sign
        .try_into()
        .map_err(|_| UsecaseError::Validation(ValidationError::InvalidRequestParameter))?;

    let vault = state
        .vault_service
        .create_vault(
            vault_name,
            sign_key_seed_wrap,
            sign_public_key,
            challenge_id,
            sign,
            vault_key_wrap,
            session_info.user_id,
            wrapper_user_master_key_id,
        )
        .await?;

    Ok(Json(vault))
}

async fn get_vault<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
    Path(req): Path<GetVaultRequest>,
) -> Result<Json<Vault>, UsecaseError> {
    // 権限チェック
    let is_authorized = state
        .vault_service
        .is_authorized_to_vault(session_info.user_id, req.vault_id)
        .await?;
    if !is_authorized {
        return Err(UsecaseError::Forbidden);
    }

    let vault = state.vault_service.get_vault(req.vault_id).await?;

    Ok(Json(vault))
}

async fn get_vault_content<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
    Path(req): Path<GetVaultContentRequest>,
) -> Result<Json<Vec<LatestNodeRevision>>, UsecaseError> {
    // 権限チェック
    let is_authorized = state
        .vault_service
        .is_authorized_to_vault(session_info.user_id, req.vault_id)
        .await?;
    if !is_authorized {
        return Err(UsecaseError::Forbidden);
    }

    let children = state
        .vault_service
        .get_children_nodes_with_latest_revision(DirectoryTarget::VaultRoot(req.vault_id))
        .await?;

    Ok(Json(children))
}

async fn get_directory_node_content<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
    Path(req): Path<GetDirectoryNodeContentRequest>,
) -> Result<Json<Vec<LatestNodeRevision>>, UsecaseError> {
    // 権限チェック
    let is_authorized = state
        .vault_service
        .is_authorized_to_node(session_info.user_id, req.node_id)
        .await?;
    if !is_authorized {
        return Err(UsecaseError::Forbidden);
    }

    let children = state
        .vault_service
        .get_children_nodes_with_latest_revision(DirectoryTarget::DirectoryNode(req.node_id))
        .await?;

    Ok(Json(children))
}
async fn get_node<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
    Path(req): Path<GetNodeRequest>,
) -> Result<Json<LatestNodeRevision>, UsecaseError> {
    // 権限チェック
    let is_authorized = state
        .vault_service
        .is_authorized_to_node(session_info.user_id, req.node_id)
        .await?;
    if !is_authorized {
        return Err(UsecaseError::Forbidden);
    }

    let latest_node_revision = state
        .vault_service
        .get_node_with_latest_revision(req.node_id)
        .await?;

    Ok(Json(latest_node_revision))
}

async fn create_node<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
    body: Bytes,
) -> Result<Json<Node>, UsecaseError> {
    let PostCreateNodeRequest {
        vault_id,
        kind,
        parent_id,
        vault_key_id,
        metadata_base64,
        content,
        challenge_id,
        sign_base64,
    } = PostCreateNodeRequest::try_from(body.as_ref())?;

    // メモリ節約のためドロップ
    drop(body);

    // バリデーション
    if kind == NodeKind::File && content.is_none() {
        return Err(UsecaseError::Validation(ValidationError::NoContent));
    } else if kind == NodeKind::Directory && content.is_some() {
        return Err(UsecaseError::Validation(
            ValidationError::ContentIsUnnecessary,
        ));
    }

    let metadata = base64decode(metadata_base64)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    let sign: [u8; SIGNATURE_LENGTH] = base64decode(sign_base64)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?
        .try_into()
        .map_err(|_| UsecaseError::Validation(ValidationError::InvalidRequestParameter))?;

    // 権限チェック
    let is_authorized = state
        .vault_service
        .is_authorized_to_vault(session_info.user_id, vault_id)
        .await?;
    if !is_authorized {
        return Err(UsecaseError::Forbidden);
    }

    let node = state
        .vault_service
        .create_node(
            vault_id,
            kind,
            parent_id,
            vault_key_id,
            metadata,
            content,
            challenge_id,
            sign,
        )
        .await?;

    Ok(Json(node))
}

async fn get_revisions<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
    Path(req): Path<GetNodeRevisionRequest>,
) -> Result<Json<Vec<NodeRevision>>, UsecaseError> {
    // 権限チェック
    let is_authorized = state
        .vault_service
        .is_authorized_to_node(session_info.user_id, req.node_id)
        .await?;
    if !is_authorized {
        return Err(UsecaseError::Forbidden);
    }

    let revisions = state.vault_service.get_node_revisions(req.node_id).await?;

    Ok(Json(revisions))
}

async fn add_new_revision<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
    body: Bytes,
) -> Result<Json<LatestNodeRevision>, UsecaseError> {
    let PostAddNewRevisionRequest {
        node_id,
        vault_key_id,
        metadata_base64,
        content,
        challenge_id,
        sign_base64,
    } = PostAddNewRevisionRequest::try_from(body.as_ref())?;

    // バリデーション
    if metadata_base64.is_none() && content.is_none() {
        return Err(UsecaseError::Validation(ValidationError::NothingToUpdate));
    }

    // base64デコード
    let metadata = if let Some(metadata_base64) = metadata_base64 {
        Some(
            base64decode(metadata_base64)
                .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?,
        )
    } else {
        None
    };
    let sign: [u8; SIGNATURE_LENGTH] = base64decode(sign_base64)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?
        .try_into()
        .map_err(|_| UsecaseError::Validation(ValidationError::InvalidRequestParameter))?;

    // 権限チェック
    let is_authorized = state
        .vault_service
        .is_authorized_to_node(session_info.user_id, node_id)
        .await?;
    if !is_authorized {
        return Err(UsecaseError::Forbidden);
    }

    let latest_node_revision = state
        .vault_service
        .add_new_revision(node_id, vault_key_id, metadata, content, challenge_id, sign)
        .await?;

    Ok(Json(latest_node_revision))
}

async fn get_node_payload<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
    Path(req): Path<GetNodePayloadRequest>,
) -> Result<ByteArray, UsecaseError> {
    // 権限チェック
    let is_authorized = state
        .vault_service
        .is_authorized_to_node(session_info.user_id, req.node_id)
        .await?;
    if !is_authorized {
        return Err(UsecaseError::Forbidden);
    }

    state
        .vault_service
        .get_content_payload(req.node_id, req.serial_number, req.vault_key_id)
        .await
}

async fn delete_node<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
    Json(req): Json<DeleteNodeRequestParameter>,
) -> Result<(), UsecaseError> {
    // 権限チェック
    let is_authorized = state
        .vault_service
        .is_authorized_to_node(session_info.user_id, req.node_id)
        .await?;
    if !is_authorized {
        return Err(UsecaseError::Forbidden);
    }

    // base64デコード
    let sign = base64decode(req.sign_base64)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;
    let sign: [u8; SIGNATURE_LENGTH] = sign
        .try_into()
        .map_err(|_| UsecaseError::Validation(ValidationError::InvalidRequestParameter))?;

    state
        .vault_service
        .delete_node(req.node_id, req.challenge_id, sign)
        .await
}

async fn delete_revision<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
    Json(req): Json<DeleteRevisionRequestParameter>,
) -> Result<(), UsecaseError> {
    // 権限チェック
    let is_authorized = state
        .vault_service
        .is_authorized_to_node(session_info.user_id, req.node_id)
        .await?;
    if !is_authorized {
        return Err(UsecaseError::Forbidden);
    }

    // base64デコード
    let sign = base64decode(req.sign_base64)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;
    let sign: [u8; SIGNATURE_LENGTH] = sign
        .try_into()
        .map_err(|_| UsecaseError::Validation(ValidationError::InvalidRequestParameter))?;

    state
        .vault_service
        .delete_revision(req.node_id, req.serial_number, req.challenge_id, sign)
        .await
}

async fn delete_vault<V: VaultServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<VaultHandlerState<V>>,
    Json(req): Json<DeleteVaultRequestParameter>,
) -> Result<(), UsecaseError> {
    // base64デコード
    let sign: [u8; SIGNATURE_LENGTH] = base64decode(req.sign_base64)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?
        .try_into()
        .map_err(|_| UsecaseError::Validation(ValidationError::InvalidRequestParameter))?;

    // 権限チェック
    let is_authorized = state
        .vault_service
        .is_authorized_to_vault(session_info.user_id, req.vault_id)
        .await?;
    if !is_authorized {
        return Err(UsecaseError::Forbidden);
    }

    state
        .vault_service
        .delete_vault(req.vault_id, req.challenge_id, sign)
        .await
}

async fn request_challenge<V: VaultServiceInterface>(
    State(mut state): State<VaultHandlerState<V>>,
) -> Result<Json<PostRequestChallengeResponseParameter>, UsecaseError> {
    let (id, challenge) = state.vault_service.issue_challenge().await?;

    Ok(Json(PostRequestChallengeResponseParameter {
        challenge_id: id,
        challenge_base64: base64encode(challenge),
    }))
}

#[cfg(test)]
pub mod tests;
