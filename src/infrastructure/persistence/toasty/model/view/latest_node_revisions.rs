use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::authentication::jiff_to_chrono,
    usecase::{
        error::UsecaseError,
        port::persistence::vault::dto::{
            node_dto::{LatestNodeRevision, NodeKind},
            vault_dto::NodeStructure,
        },
    },
};

#[derive(Debug, toasty::Model)]
#[table = "latest_node_revisions"]
pub struct LatestNodeRevisionsRecord {
    // from nodes table
    #[key]
    pub node_id: Uuid,
    pub vault_key_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub kind: String,
    pub created_at: jiff::Timestamp, // nodes.created_at

    // from vaults table
    pub vault_id: Uuid,

    // from node_revisions table
    pub revision_id: Uuid,
    pub serial_number: u64,

    // from metadata table
    pub metadata_id: Uuid,

    // from contents table
    pub updated_at: Option<jiff::Timestamp>, // contents.created_at
    pub content_id: Option<Uuid>,

    // from metadata payloads table
    pub metadata_payload_id: Option<Uuid>,
    pub metadata_payload: Option<Vec<u8>>,

    // from content_paylods table
    pub content_payload_id: Option<Uuid>,
}

pub struct LatestNodeRevisionsRecordCollection(pub Vec<LatestNodeRevisionsRecord>);

impl LatestNodeRevisionsRecordCollection {
    pub fn get_children_of(&self, id: Option<Uuid>) -> Vec<NodeStructure> {
        self.0
            .iter()
            .filter(|node| node.parent_id == id)
            .map(|node| NodeStructure {
                node_id: node.node_id,
                kind: node.kind.clone(),
                current_revision_id: node.revision_id,
                current_revision_serial_number: node.serial_number,
                metadata_payload: node.metadata_payload.clone(),
                current_vault_key_id: node.vault_key_id,
                created_at: jiff_to_chrono(&node.created_at),
                updated_at: node
                    .updated_at
                    .map(|updated_at| jiff_to_chrono(&updated_at)),
                children: self.get_children_of(Some(node.node_id)),
            })
            .collect()
    }
}

impl TryFrom<LatestNodeRevisionsRecord> for LatestNodeRevision {
    type Error = UsecaseError;
    fn try_from(value: LatestNodeRevisionsRecord) -> Result<Self, Self::Error> {
        let kind = NodeKind::try_from(value.kind)?;
        Ok(Self {
            node_id: value.node_id,
            vault_id: value.vault_id,
            vault_key_id: value.vault_key_id,
            parent_id: value.parent_id,
            kind,
            created_at: jiff_to_chrono(&value.created_at),
            updated_at: value
                .updated_at
                .map(|updated_at| jiff_to_chrono(&updated_at)),
            revision_id: value.revision_id,
            serial_number: value.serial_number,
            metadata_id: value.metadata_id,
            content_id: value.content_id,
            metadata_payload_id: value.metadata_payload_id,
            metadata_payload: value.metadata_payload,
            content_payload_id: value.content_payload_id,
        })
    }
}
