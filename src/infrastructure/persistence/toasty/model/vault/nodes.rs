use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    node_revisions::NodeRevisionsRecord, vaults::VaultsRecord,
};

#[derive(Debug, toasty::Model)]
#[table = "nodes"]
pub struct NodesRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub vault_id: Uuid,

    #[index]
    pub current_revision_id: Uuid,

    #[index]
    pub parent_id: Option<Uuid>,

    #[column(type = varchar(256))]
    pub kind: String,

    #[auto]
    pub created_at: jiff::Timestamp,

    #[auto]
    pub updated_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = vault_id, references = id)]
    pub vault: toasty::Deferred<VaultsRecord>,

    #[belongs_to(key = current_revision_id, references = id)]
    pub current_revision: toasty::Deferred<NodeRevisionsRecord>,

    #[has_many(pair = node)]
    pub revisions: toasty::Deferred<Vec<NodeRevisionsRecord>>,

    #[belongs_to(key = parent_id, references = id)]
    pub parent: toasty::Deferred<Option<NodesRecord>>,

    #[has_many(pair = parent)]
    pub children: toasty::Deferred<Vec<NodesRecord>>,
}
