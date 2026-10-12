use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::{
    authentication::{passkeys::PasskeysRecord, user_master_keys::UserMasterKeysRecord},
    vault::vault_keys::VaultKeysRecord,
};

#[derive(Debug, toasty::Model)]
#[table = "vault_key_wraps"]
pub struct VaultKeyWrapsRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    vault_key_id: Uuid,

    #[index]
    wrapper_passkey_id: Option<Uuid>,

    #[index]
    wrapper_user_master_key_id: Option<Uuid>,

    wrapper_pbkdf_params: Option<String>,

    key_wrap: Vec<u8>,

    #[auto]
    created_at: jiff::Timestamp,

    // relatioins
    #[belongs_to(key = vault_key_id, references = id)]
    vault_key: toasty::Deferred<VaultKeysRecord>,

    #[belongs_to(key = wrapper_passkey_id, references = id)]
    wrapper_passkey: toasty::Deferred<Option<PasskeysRecord>>,

    #[belongs_to(key = wrapper_user_master_key_id, references = id)]
    wrapper_user_master_key: toasty::Deferred<Option<UserMasterKeysRecord>>,
}
