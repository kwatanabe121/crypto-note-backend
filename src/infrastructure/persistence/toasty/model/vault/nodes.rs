use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::jiff_to_chrono,
        vault::{
            contents::ContentsRecord, metadata::MetadataRecord,
            node_revisions::NodeRevisionsRecord, vaults::VaultsRecord,
        },
    },
    usecase::port::persistence::vault::dto::node_dto::Node,
};

#[derive(Debug, Clone, toasty::Model)]
#[table = "nodes"]
pub struct NodesRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub vault_id: Uuid,

    #[index]
    pub parent_id: Option<Uuid>,

    #[column(type = varchar(256))]
    pub kind: String,

    #[auto]
    pub created_at: jiff::Timestamp,

    #[auto]
    pub updated_at: jiff::Timestamp,

    // relations
    #[has_many(pair = node)]
    pub metadata: toasty::Deferred<Vec<MetadataRecord>>,

    #[has_many(pair = node)]
    pub contents: toasty::Deferred<Vec<ContentsRecord>>,

    #[belongs_to(key = vault_id, references = id)]
    pub vault: toasty::Deferred<VaultsRecord>,

    #[has_many(pair = node)]
    pub revisions: toasty::Deferred<Vec<NodeRevisionsRecord>>,

    #[belongs_to(key = parent_id, references = id)]
    pub parent: toasty::Deferred<Option<NodesRecord>>,

    #[has_many(pair = parent)]
    pub children: toasty::Deferred<Vec<NodesRecord>>,
}

impl From<NodesRecord> for Node {
    fn from(value: NodesRecord) -> Self {
        Node {
            id: value.id,
            vault_id: value.vault_id,
            parent_id: value.parent_id,
            kind: value.kind,
            created_at: jiff_to_chrono(&value.created_at),
            updated_at: jiff_to_chrono(&value.updated_at),
        }
    }
}
