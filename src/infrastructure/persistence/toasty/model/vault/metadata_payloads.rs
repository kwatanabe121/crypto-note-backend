use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    metadata::MetadataRecord, vault_keys::VaultKeysRecord,
};

#[derive(Debug, toasty::Model)]
#[table = "metadata_payloads"]
pub struct MetadataPayloadsRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    metadata_id: Uuid,

    #[index]
    vault_key_id: Uuid,

    #[auto]
    created_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = metadata_id, references = id)]
    metadata: toasty::Deferred<MetadataRecord>,

    #[belongs_to(key = vault_key_id, references = id)]
    vault_key: toasty::Deferred<VaultKeysRecord>,
}
