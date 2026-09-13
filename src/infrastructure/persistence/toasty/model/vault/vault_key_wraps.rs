use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::{
    authentication::{passkeys::PasskeysRecord, user_master_keys::UserMasterKeysRecord},
    vault::{vault_keys::VaultKeysRecord, vaults::VaultsRecord},
};

#[derive(Debug, toasty::Model)]
#[table = "vault_key_wraps"]
pub struct VaultKeyWrapsRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    vault_id: Uuid,

    #[index]
    source_passkey_id: Option<Uuid>,

    #[index]
    source_user_master_key_id: Option<Uuid>,

    #[index]
    source_vault_key_id: Option<Uuid>,

    source_pbkdf_params: Option<String>,

    key_wrap: Vec<u8>,

    #[auto]
    created_at: jiff::Timestamp,

    // relatioins
    #[belongs_to(key = vault_id, references = id)]
    vault: toasty::Deferred<VaultsRecord>,

    #[belongs_to(key = source_passkey_id, references = id)]
    source_passkey: toasty::Deferred<Option<PasskeysRecord>>,

    #[belongs_to(key = source_user_master_key_id, references = id)]
    source_user_master_key: toasty::Deferred<Option<UserMasterKeysRecord>>,

    #[belongs_to(key = source_vault_key_id, references = id)]
    source_vault_key: toasty::Deferred<Option<VaultKeysRecord>>,
}
