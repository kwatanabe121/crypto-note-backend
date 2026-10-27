use serde::Serialize;
use uuid::Uuid;

use crate::usecase::{
    error::{ApplicationError, UsecaseError},
    port::persistence::dto::{AppDateTime, ByteArray},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NodeKind {
    Directory,
    File,
}

impl Serialize for NodeKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

pub enum DirectoryTarget {
    VaultRoot(Uuid),
    DirectoryNode(Uuid),
}

impl ToString for NodeKind {
    fn to_string(&self) -> String {
        match self {
            NodeKind::Directory => "directory".to_string(),
            NodeKind::File => "file".to_string(),
        }
    }
}

impl TryFrom<&str> for NodeKind {
    type Error = UsecaseError;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match &value[..] {
            "directory" => Ok(NodeKind::Directory),
            "file" => Ok(NodeKind::File),
            _ => Err(UsecaseError::Application(
                ApplicationError::InconsistentData,
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: Uuid,
    pub vault_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub kind: String,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LatestNodeRevision {
    pub node_id: Uuid,
    pub vault_id: Uuid,
    pub vault_key_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub kind: NodeKind,
    pub created_at: AppDateTime,
    pub updated_at: Option<AppDateTime>,
    pub revision_id: Uuid,
    pub serial_number: u64,
    pub metadata_id: Uuid,
    pub content_id: Option<Uuid>,
    pub metadata_payload_id: Option<Uuid>,
    pub metadata_payload: Option<ByteArray>,
    pub content_payload_id: Option<Uuid>,
}

pub struct MetadataPayload {
    pub metadata_payload_id: Uuid,
    pub vault_key_id: Uuid,
    pub payload: ByteArray,
}

pub struct ContentPayload {
    pub content_payload_id: Uuid,
    pub vault_key_id: Uuid,
}

pub struct NodeRevision {
    pub node_id: Uuid,
    pub serial_number: u64,
    pub revision_id: Uuid,
    pub revised_at: AppDateTime,
    pub metadata_id: Uuid,
    pub content_id: Option<Uuid>,
    pub metadata_payloads: Vec<MetadataPayload>,
    pub content_payloads: Vec<ContentPayload>,
}
