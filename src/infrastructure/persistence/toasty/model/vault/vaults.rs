use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::{
    authentication::users::UsersRecord,
    vault::{
        nodes::NodesRecord, vault_key_wraps::VaultKeyWrapsRecord, vault_keys::VaultKeysRecord,
    },
};

#[derive(Debug, toasty::Model)]
#[table = "vaults"]
pub struct VaultsRecord {
    #[key]
    #[auto]
    id: Uuid,

    encrypted_name: Vec<u8>,

    #[index]
    name_encryption_vault_key_id: Uuid,

    #[index]
    owner_user_id: Uuid,

    #[index]
    current_vault_key_id: Uuid,

    #[auto]
    created_at: jiff::Timestamp,

    #[auto]
    updated_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = owner_user_id, references = id)]
    owner: toasty::Deferred<UsersRecord>,

    #[belongs_to(key = current_vault_key_id, references = id)]
    vault_key: toasty::Deferred<VaultKeysRecord>,

    #[has_many(pair = vault)]
    wrapped_vault_keys: toasty::Deferred<Vec<VaultKeyWrapsRecord>>,

    #[has_many(pair = vault)]
    nodes: toasty::Deferred<Vec<NodesRecord>>,
}
