use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    nodes::NodesRecord, vault_keys::VaultKeysRecord,
};

#[derive(Debug, toasty::Model)]
#[table = "node_revisions"]
pub struct NodeRevisionsRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[unique]
    content_hash: Vec<u8>,

    #[index]
    node_id: Uuid,

    serial_number: u64,

    #[index]
    content_encryption_vault_key_id: Uuid,

    #[auto]
    created_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = node_id, references = id)]
    node: toasty::Deferred<NodesRecord>,

    #[belongs_to(key = content_encryption_vault_key_id, references = id)]
    content_encryption_vault_key: toasty::Deferred<VaultKeysRecord>,
}
