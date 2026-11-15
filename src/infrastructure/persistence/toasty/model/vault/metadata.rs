use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    metadata_payloads::MetadataPayloadsRecord, node_revisions::NodeRevisionsRecord,
    nodes::NodesRecord,
};

#[derive(Debug, Clone, toasty::Model)]
#[table = "metadata"]
pub struct MetadataRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub node_id: Uuid,

    #[auto]
    pub created_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = node_id, references = id)]
    pub node: toasty::Deferred<NodesRecord>,

    #[has_many(pair = metadata)]
    pub payloads: toasty::Deferred<Vec<MetadataPayloadsRecord>>,

    #[has_many(pair = metadata)]
    pub revisions: toasty::Deferred<Vec<NodeRevisionsRecord>>,
}
