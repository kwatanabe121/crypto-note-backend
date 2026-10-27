use std::collections::HashMap;

use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::authentication::jiff_to_chrono,
    usecase::{
        error::{Result, UsecaseError},
        port::persistence::vault::dto::{
            node_dto::{LatestNodeRevision, NodeKind},
            vault_dto::NodeStructure,
        },
    },
};

#[derive(Debug, Clone, toasty::Model)]
#[table = "latest_node_revisions"]
pub struct LatestNodeRevisionsRecord {
    // from nodes table
    #[key]
    pub node_id: Uuid,
    pub vault_key_id: Uuid,
    #[index]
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

    // relations
    #[belongs_to(key = parent_id, references = node_id)]
    pub parent: toasty::Deferred<Option<LatestNodeRevisionsRecord>>,

    #[has_many(pair = parent)]
    pub children: toasty::Deferred<Vec<LatestNodeRevisionsRecord>>,
}

pub struct LatestNodeRevisionsRecordCollection {
    map: HashMap<Uuid, HashMap<Option<Uuid>, Vec<LatestNodeRevisionsRecord>>>,
}

impl LatestNodeRevisionsRecordCollection {
    pub fn new(records: Vec<LatestNodeRevisionsRecord>) -> Self {
        let mut map: HashMap<Uuid, HashMap<Option<Uuid>, Vec<LatestNodeRevisionsRecord>>> =
            HashMap::new();

        for record in &records {
            let vault_id = record.vault_id;

            if let Some(vault_map) = map.get_mut(&vault_id) {
                if let Some(children) = vault_map.get_mut(&record.parent_id) {
                    children.push(record.clone());
                } else {
                    vault_map.insert(record.parent_id, vec![record.clone()].to_vec());
                }
            } else {
                let mut vault_map = HashMap::new();
                vault_map.insert(record.parent_id, vec![record.clone()]);
                map.insert(vault_id, vault_map);
            }
        }

        Self { map }
    }
}

impl LatestNodeRevisionsRecordCollection {
    pub fn get_children_of(&self, vault_id: Uuid, id: Option<Uuid>) -> Result<Vec<NodeStructure>> {
        if let Some(vault_map) = self.map.get(&vault_id) {
            if let Some(children) = vault_map.get(&id) {
                children
                    .iter()
                    .map(|child| {
                        let children = self.get_children_of(vault_id, Some(child.node_id))?;
                        let kind = NodeKind::try_from(child.kind.as_str())?;
                        Ok(NodeStructure {
                            node_id: child.node_id,
                            kind,
                            current_revision_id: child.revision_id,
                            current_revision_serial_number: child.serial_number,
                            metadata_payload: child.metadata_payload.clone(),
                            current_vault_key_id: child.vault_key_id,
                            created_at: jiff_to_chrono(&child.created_at),
                            updated_at: child
                                .updated_at
                                .map(|updated_at| jiff_to_chrono(&updated_at)),
                            children,
                        })
                    })
                    .collect::<Result<Vec<NodeStructure>>>()
            } else {
                Ok(Vec::new())
            }
        } else {
            Ok(Vec::new())
        }
    }
}

impl TryFrom<LatestNodeRevisionsRecord> for LatestNodeRevision {
    type Error = UsecaseError;
    fn try_from(value: LatestNodeRevisionsRecord) -> std::result::Result<Self, Self::Error> {
        let kind = NodeKind::try_from(value.kind.as_str())?;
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
