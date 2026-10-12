use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::jiff_to_chrono, vault::vaults::VaultsRecord,
    },
    usecase::port::persistence::vault::dto::vault_key_dto::VaultKey,
};

#[derive(Debug, toasty::Model)]
#[table = "vault_keys"]
pub struct VaultKeysRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    vault_id: Uuid,

    vault_name: Vec<u8>,

    #[auto]
    created_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = vault_id, references = id)]
    vault: toasty::Deferred<VaultsRecord>,
}

impl From<VaultKeysRecord> for VaultKey {
    fn from(value: VaultKeysRecord) -> Self {
        let VaultKeysRecord {
            id,
            vault_id,
            vault_name,
            created_at,
            ..
        } = value;

        Self {
            id,
            vault_id,
            vault_name,
            created_at: jiff_to_chrono(&created_at),
        }
    }
}
