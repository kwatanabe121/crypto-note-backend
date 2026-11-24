use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    metadata::MetadataRecord, vault_keys::VaultKeysRecord,
};

#[derive(Debug, Clone, toasty::Model)]
#[table = "metadata_payloads"]
pub struct MetadataPayloadsRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub metadata_id: Uuid,

    #[index]
    pub vault_key_id: Uuid,

    pub payload: Vec<u8>,

    pub payload_size: u64,

    #[auto]
    pub created_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = metadata_id, references = id)]
    pub metadata: toasty::Deferred<MetadataRecord>,

    #[belongs_to(key = vault_key_id, references = id)]
    pub vault_key: toasty::Deferred<VaultKeysRecord>,
}
