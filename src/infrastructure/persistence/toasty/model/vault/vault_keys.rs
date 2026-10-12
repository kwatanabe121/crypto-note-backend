use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::vaults::VaultsRecord;

#[derive(Debug, toasty::Model)]
#[table = "vault_keys"]
pub struct VaultKeysRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    vault_id: Uuid,

    vault_name: Vec<u8>,

    #[auto]
    created_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = vault_id, references = id)]
    vault: toasty::Deferred<VaultsRecord>,
}
