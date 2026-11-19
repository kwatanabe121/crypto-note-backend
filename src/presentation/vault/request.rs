use serde::Deserialize;
use uuid::Uuid;

use crate::{
    presentation::vault::request_parser::parse_body_into_string_and_bytes,
    usecase::{
        error::{UsecaseError, ValidationError},
        port::persistence::{dto::ByteArray, vault::dto::node_dto::NodeKind},
    },
};

#[derive(Deserialize)]
pub struct PostCreateVaultRequest {
    #[serde(rename = "vaultNameBase64")]
    pub vault_name_base64: String,

    #[serde(rename = "signKeySeedWrapBase64")]
    pub sign_key_seed_wrap_base64: String,

    #[serde(rename = "signPublicKeyBase64")]
    pub sign_public_key_base64: String,

    #[serde(rename = "challengeId")]
    pub challenge_id: Uuid,

    #[serde(rename = "signBase64")]
    pub sign_base64: String,

    #[serde(rename = "vaultKeyWrapBase64")]
    pub vault_key_wrap_base64: String,

    #[serde(rename = "wrapperUserMasterKeyId")]
    pub wrapper_user_master_key_id: Uuid,
}

#[derive(Deserialize)]
pub struct GetVaultRequest {
    pub vault_id: Uuid,
}

#[derive(Deserialize)]
pub struct GetVaultContentRequest {
    pub vault_id: Uuid,
}

#[derive(Deserialize)]
pub struct GetDirectoryNodeContentRequest {
    pub node_id: Uuid,
}

#[derive(Deserialize)]
pub struct GetNodeRequest {
    pub node_id: Uuid,
}

pub struct PostCreateNodeRequest {
    pub vault_id: Uuid,
    pub kind: NodeKind,
    pub parent_id: Option<Uuid>,
    pub vault_key_id: Uuid,
    pub metadata_base64: String,
    pub content: Option<ByteArray>,
    pub challenge_id: Uuid,
    pub sign_base64: String,
}

#[derive(Deserialize)]
struct PostCreateNodeRequestWithoutContent {
    #[serde(rename = "vaultId")]
    pub vault_id: Uuid,

    pub kind: NodeKind,

    #[serde(rename = "parentId")]
    pub parent_id: Option<Uuid>,

    #[serde(rename = "vaultKeyId")]
    pub vault_key_id: Uuid,

    #[serde(rename = "metadataBase64")]
    pub metadata_base64: String,

    #[serde(rename = "challengeId")]
    pub challenge_id: Uuid,

    #[serde(rename = "signBase64")]
    pub sign_base64: String,
}

impl TryFrom<&[u8]> for PostCreateNodeRequest {
    type Error = UsecaseError;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        let (json, content) = parse_body_into_string_and_bytes(value)?;

        let json = serde_json::from_str::<PostCreateNodeRequestWithoutContent>(json)
            .map_err(|_| UsecaseError::Validation(ValidationError::InvalidJsonFormat))?;

        Ok(PostCreateNodeRequest {
            vault_id: json.vault_id,
            kind: json.kind,
            parent_id: json.parent_id,
            vault_key_id: json.vault_key_id,
            metadata_base64: json.metadata_base64,
            content: content.map(|bytes| bytes.to_vec()),
            challenge_id: json.challenge_id,
            sign_base64: json.sign_base64,
        })
    }
}

#[derive(Deserialize)]
pub struct GetNodeRevisionRequest {
    pub node_id: Uuid,
}

pub struct PostAddNewRevisionRequest {
    pub node_id: Uuid,
    pub vault_key_id: Uuid,
    pub metadata_base64: Option<String>,
    pub content: Option<ByteArray>,
    pub challenge_id: Uuid,
    pub sign_base64: String,
}

#[derive(Deserialize)]
struct PostAddNewRevisionRequestWithoutContent {
    #[serde(rename = "nodeId")]
    pub node_id: Uuid,

    #[serde(rename = "vaultKeyId")]
    pub vault_key_id: Uuid,

    #[serde(rename = "metadataBase64")]
    pub metadata_base64: Option<String>,

    #[serde(rename = "challengeId")]
    pub challenge_id: Uuid,

    #[serde(rename = "signBase64")]
    pub sign_base64: String,
}

impl TryFrom<&[u8]> for PostAddNewRevisionRequest {
    type Error = UsecaseError;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        let (json, content) = parse_body_into_string_and_bytes(value)?;

        let json = serde_json::from_str::<PostAddNewRevisionRequestWithoutContent>(json)
            .map_err(|_| UsecaseError::Validation(ValidationError::InvalidJsonFormat))?;

        Ok(Self {
            node_id: json.node_id,
            vault_key_id: json.vault_key_id,
            metadata_base64: json.metadata_base64,
            content: content.map(|bytes| bytes.to_vec()),
            challenge_id: json.challenge_id,
            sign_base64: json.sign_base64,
        })
    }
}

#[derive(Deserialize)]
pub struct GetNodePayloadRequest {
    pub node_id: Uuid,
    pub serial_number: u64,
    pub vault_key_id: Uuid,
}

#[derive(Deserialize)]
pub struct DeleteNodeRequestParameter {
    #[serde(rename = "nodeId")]
    pub node_id: Uuid,

    #[serde(rename = "challengeId")]
    pub challenge_id: Uuid,

    #[serde(rename = "signBase64")]
    pub sign_base64: String,
}

#[derive(Deserialize)]
pub struct DeleteRevisionRequestParameter {
    #[serde(rename = "nodeId")]
    pub node_id: Uuid,

    #[serde(rename = "serialNumber")]
    pub serial_number: u64,

    #[serde(rename = "challengeId")]
    pub challenge_id: Uuid,

    #[serde(rename = "signBase64")]
    pub sign_base64: String,
}

#[derive(Deserialize)]
pub struct DeleteVaultRequestParameter {
    #[serde(rename = "vaultId")]
    pub vault_id: Uuid,

    #[serde(rename = "challengeId")]
    pub challenge_id: Uuid,

    #[serde(rename = "signBase64")]
    pub sign_base64: String,
}
