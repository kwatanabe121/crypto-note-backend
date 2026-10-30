use serde::Serialize;
use uuid::Uuid;

use crate::usecase::port::persistence::{
    dto::{AppDateTime, ByteArray},
    vault::dto::node_dto::NodeKind,
};

#[derive(Clone, Serialize)]
pub struct Vault {
    pub id: Uuid,
    pub owner_user_id: Uuid,
    pub current_vault_key_id: Uuid,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct VaultStructure {
    pub vault_id: Uuid,
    pub nodes: Vec<NodeStructure>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NodeStructure {
    pub node_id: Uuid,
    pub kind: NodeKind,
    pub current_revision_id: Uuid,
    pub current_revision_serial_number: u64,
    pub metadata_payload: Option<ByteArray>,
    pub current_vault_key_id: Uuid,
    pub children: Vec<NodeStructure>,
    pub created_at: AppDateTime,
    pub updated_at: Option<AppDateTime>,
}
