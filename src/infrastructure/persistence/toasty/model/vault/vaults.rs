use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::{jiff_to_chrono, users::UsersRecord},
        vault::{nodes::NodesRecord, vault_keys::VaultKeysRecord},
    },
    usecase::port::persistence::vault::dto::vault_dto::Vault,
};

#[derive(Debug, Clone, toasty::Model)]
#[table = "vaults"]
pub struct VaultsRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub owner_user_id: Uuid,

    #[index]
    pub current_vault_key_id: Uuid,

    #[auto]
    pub created_at: jiff::Timestamp,

    #[auto]
    pub updated_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = owner_user_id, references = id)]
    pub owner: toasty::Deferred<UsersRecord>,

    #[belongs_to(key = current_vault_key_id, references = id)]
    pub vault_key: toasty::Deferred<VaultKeysRecord>,

    #[has_many(pair = vault)]
    pub nodes: toasty::Deferred<Vec<NodesRecord>>,
}

impl From<VaultsRecord> for Vault {
    fn from(value: VaultsRecord) -> Self {
        let VaultsRecord {
            id,
            owner_user_id,
            current_vault_key_id,
            created_at,
            updated_at,
            ..
        } = value;

        Self {
            id,
            owner_user_id,
            current_vault_key_id,
            created_at: jiff_to_chrono(&created_at),
            updated_at: jiff_to_chrono(&updated_at),
        }
    }
}
