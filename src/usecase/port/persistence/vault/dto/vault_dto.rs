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
    pub vault_id: Uuid,
    pub nodes: Vec<NodeStructure>,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
}

#[derive(Clone, Serialize)]
pub struct MetadataPayload {
    pub vault_key_id: Uuid,
    #[serde(with = "crate::presentation::serde::bytearray_base64")]
    pub payload: ByteArray,
}

#[derive(Clone, Serialize)]
pub struct NodeStructure {
    pub node_id: Uuid,
    pub kind: String,
    pub current_revision_id: Uuid,
    pub current_revision_serial_number: u64,
    pub metadata: Vec<MetadataPayload>,
    pub content_encryption_vault_key_ids: Vec<Uuid>,
    pub children: Vec<NodeStructure>,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
}
