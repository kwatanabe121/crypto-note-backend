use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    node_revisions::NodeRevisionsRecord, vault_key_wraps::VaultKeyWrapsRecord, vaults::VaultsRecord,
};

#[derive(Debug, toasty::Model)]
#[table = "vault_keys"]
pub struct VaultKeysRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    vault_id: Uuid,

    #[auto]
    created_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = vault_id, references = id)]
    vault: toasty::Deferred<VaultsRecord>,

    #[has_many(pair = source_vault_key)]
    vault_key_wraps: toasty::Deferred<Vec<VaultKeyWrapsRecord>>,

    #[has_many(pair = content_encryption_vault_key)]
    node_revisions: toasty::Deferred<Vec<NodeRevisionsRecord>>,
}
