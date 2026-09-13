use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    node_revisions::NodeRevisionsRecord, vault_keys::VaultKeysRecord, vaults::VaultsRecord,
};

#[derive(Debug, toasty::Model)]
#[table = "nodes"]
pub struct NodesRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    vault_id: Uuid,

    encrypted_metadata: Vec<u8>,

    #[index]
    metadata_encryption_vault_key_id: Uuid,

    #[index]
    current_revision_id: Uuid,

    #[auto]
    created_at: jiff::Timestamp,

    #[auto]
    updated_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = vault_id, references = id)]
    vault: toasty::Deferred<VaultsRecord>,

    #[belongs_to(key=metadata_encryption_vault_key_id, references = id)]
    metadata_encryption_vault_key: toasty::Deferred<VaultKeysRecord>,

    #[has_many(pair = node)]
    revisions: toasty::Deferred<Vec<NodeRevisionsRecord>>,
}
