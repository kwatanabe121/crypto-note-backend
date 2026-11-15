use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    content_payloads::ContentPayloadsRecord, node_revisions::NodeRevisionsRecord,
    nodes::NodesRecord,
};

#[derive(Debug, Clone, toasty::Model)]
#[table = "contents"]
pub struct ContentsRecord {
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

    #[has_many(pair = content)]
    pub payloads: toasty::Deferred<Vec<ContentPayloadsRecord>>,

    #[has_many(pair = content)]
    pub revisions: toasty::Deferred<Vec<NodeRevisionsRecord>>,
}
