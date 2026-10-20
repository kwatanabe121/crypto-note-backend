use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    contents::ContentsRecord, metadata::MetadataRecord, nodes::NodesRecord,
};

#[derive(Debug, Clone, toasty::Model)]
#[table = "node_revisions"]
#[unique(node_id, serial_number)]
#[unique(metadata_id, content_id)]
pub struct NodeRevisionsRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub node_id: Uuid,

    pub serial_number: u64,

    #[index]
    pub metadata_id: Uuid,

    #[index]
    #[default(None)]
    pub content_id: Option<Uuid>,

    #[auto]
    pub created_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = node_id, references = id)]
    pub node: toasty::Deferred<NodesRecord>,

    #[belongs_to(key = metadata_id, references = id)]
    pub metadata: toasty::Deferred<MetadataRecord>,

    #[belongs_to(key = content_id, references = id)]
    pub content: toasty::Deferred<Option<ContentsRecord>>,
}
