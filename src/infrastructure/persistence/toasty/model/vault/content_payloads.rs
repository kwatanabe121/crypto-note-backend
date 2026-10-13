use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::{
    contents::ContentsRecord, vault_keys::VaultKeysRecord,
};

#[derive(Debug, toasty::Model)]
#[table = "content_payloads"]
pub struct ContentPayloadsRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    content_id: Uuid,

    #[index]
    vault_key_id: Uuid,

    #[default(1)]
    num_of_chunks: u64,

    #[auto]
    created_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = content_id, references = id)]
    content: toasty::Deferred<ContentsRecord>,

    #[belongs_to(key = vault_key_id, references = id)]
    vault_key: toasty::Deferred<VaultKeysRecord>,
}
