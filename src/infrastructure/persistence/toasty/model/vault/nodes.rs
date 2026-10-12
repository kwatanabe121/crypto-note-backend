use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    node_revisions::NodeRevisionsRecord, vaults::VaultsRecord,
};

#[derive(Debug, toasty::Model)]
#[table = "nodes"]
pub struct NodesRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    vault_id: Uuid,

    #[index]
    current_revision_id: Uuid,

    #[index]
    parent_id: Option<Uuid>,

    #[column(type = varchar(256))]
    kind: String,

    #[auto]
    created_at: jiff::Timestamp,

    #[auto]
    updated_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = vault_id, references = id)]
    vault: toasty::Deferred<VaultsRecord>,

    #[has_many(pair = node)]
    revisions: toasty::Deferred<Vec<NodeRevisionsRecord>>,

    #[belongs_to(key = parent_id, references = id)]
    parent: toasty::Deferred<Option<NodesRecord>>,

    #[has_many(pair = parent)]
    childs: toasty::Deferred<Vec<NodesRecord>>,
}
