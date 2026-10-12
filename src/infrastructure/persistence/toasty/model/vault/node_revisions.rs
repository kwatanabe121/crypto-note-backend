use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    contents::ContentsRecord, metadata::MetadataRecord, nodes::NodesRecord,
};

#[derive(Debug, toasty::Model)]
#[table = "node_revisions"]
#[unique(node_id, serial_number)]
#[unique(metadata_id, content_id)]
pub struct NodeRevisionsRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    node_id: Uuid,

    serial_number: u64,

    #[index]
    metadata_id: Uuid,

    #[index]
    content_id: Uuid,

    #[auto]
    created_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = node_id, references = id)]
    node: toasty::Deferred<NodesRecord>,

    #[belongs_to(key = metadata_id, references = id)]
    metadata: toasty::Deferred<MetadataRecord>,

    #[belongs_to(key = content_id, references = id)]
    content: toasty::Deferred<ContentsRecord>,
}
