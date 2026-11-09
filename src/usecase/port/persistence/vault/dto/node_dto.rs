use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::usecase::{
    error::{ApplicationError, UsecaseError},
    port::persistence::dto::{AppDateTime, ByteArray},
};

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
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

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Node {
    pub id: Uuid,

    #[serde(rename = "vaultId")]
    pub vault_id: Uuid,

    #[serde(rename = "parentId")]
    pub parent_id: Option<Uuid>,

    pub kind: String,

    #[serde(rename = "createdAt")]
    pub created_at: AppDateTime,

    #[serde(rename = "updatedAt")]
    pub updated_at: AppDateTime,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LatestNodeRevision {
    #[serde(rename = "nodeId")]
    pub node_id: Uuid,

    #[serde(rename = "vaultId")]
    pub vault_id: Uuid,

    #[serde(rename = "vaultKeyId")]
    pub vault_key_id: Uuid,

    #[serde(rename = "parentId")]
    pub parent_id: Option<Uuid>,

    pub kind: NodeKind,

    #[serde(rename = "createdAt")]
    pub created_at: AppDateTime,

    #[serde(rename = "updatedAt")]
    pub updated_at: Option<AppDateTime>,

    #[serde(rename = "serialNumber")]
    pub serial_number: u64,

    #[serde(rename = "metadataPayload")]
    #[serde(serialize_with = "crate::presentation::serde::option_bytearray_base64::serialize")]
    pub metadata_payload: Option<ByteArray>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct MetadataPayload {
    #[serde(rename = "vaultKeyId")]
    pub vault_key_id: Uuid,

    pub payload: ByteArray,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ContentPayload {
    #[serde(rename = "vaultKeyId")]
    pub vault_key_id: Uuid,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NodeRevision {
    #[serde(rename = "nodeId")]
    pub node_id: Uuid,

    #[serde(rename = "serialNumber")]
    pub serial_number: u64,

    #[serde(rename = "revisedAt")]
    pub revised_at: AppDateTime,

    #[serde(rename = "metadataPayloads")]
    pub metadata_payloads: Vec<MetadataPayload>,

    #[serde(rename = "contentPayloads")]
    pub content_payloads: Vec<ContentPayload>,
}
