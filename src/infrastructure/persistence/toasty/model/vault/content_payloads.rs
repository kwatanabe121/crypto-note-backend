use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    contents::ContentsRecord, vault_keys::VaultKeysRecord,
};

#[derive(Debug, Clone, toasty::Model)]
#[table = "content_payloads"]
pub struct ContentPayloadsRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub content_id: Uuid,

    #[index]
    pub vault_key_id: Uuid,

    #[default(1)]
    pub num_of_chunks: u64,

    #[auto]
    pub created_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = content_id, references = id)]
    pub content: toasty::Deferred<ContentsRecord>,

    #[belongs_to(key = vault_key_id, references = id)]
    pub vault_key: toasty::Deferred<VaultKeysRecord>,
}
