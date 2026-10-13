use serde::Serialize;
use uuid::Uuid;

use crate::usecase::port::persistence::dto::{AppDateTime, ByteArray};

pub struct Vault {
    pub id: Uuid,
    pub owner_user_id: Uuid,
    pub current_vault_key_id: Uuid,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
}

pub struct VaultStructure {
    pub id: Uuid,
    pub nodes: Vec<NodeStructure>,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
}

#[derive(Serialize)]
pub struct MetadataPayload {
    pub id: Uuid,
    pub vault_key_id: Uuid,
    #[serde(with = "crate::presentation::serde::bytearray_base64")]
    pub payload: ByteArray,
    pub created_at: AppDateTime,
}

#[derive(Serialize)]
pub struct NodeStructure {
    pub id: Uuid,
    pub current_revision_id: Uuid,
    pub metadata: Vec<MetadataPayload>,
    pub children: Vec<NodeStructure>,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
}
