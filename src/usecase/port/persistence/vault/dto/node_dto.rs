use uuid::Uuid;

use crate::usecase::{
    error::{ApplicationError, UsecaseError},
    port::persistence::dto::{AppDateTime, ByteArray},
};

#[derive(Debug, PartialEq)]
pub enum NodeKind {
    Directory,
    File,
}

impl ToString for NodeKind {
    fn to_string(&self) -> String {
        match self {
            NodeKind::Directory => "directory".to_string(),
            NodeKind::File => "file".to_string(),
        }
    }
}

impl TryFrom<String> for NodeKind {
    type Error = UsecaseError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match &value[..] {
            "directory" => Ok(NodeKind::Directory),
            "file" => Ok(NodeKind::File),
            _ => Err(UsecaseError::Application(
                ApplicationError::InconsistentData,
            )),
        }
    }
}

pub struct Node {
    pub id: Uuid,
    pub vault_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub kind: String,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
}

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
