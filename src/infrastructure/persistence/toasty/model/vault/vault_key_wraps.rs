use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::{jiff_to_chrono, user_master_keys::UserMasterKeysRecord},
        vault::vault_keys::VaultKeysRecord,
    },
    usecase::{error::UsecaseError, port::persistence::vault::dto::vault_key_dto::VaultKeyWrap},
};

#[derive(Debug, Clone, toasty::Model)]
#[table = "vault_key_wraps"]
pub struct VaultKeyWrapsRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    vault_key_id: Uuid,

    #[index]
    wrapper_user_master_key_id: Uuid,

    key_wrap: Vec<u8>,

    #[auto]
    created_at: jiff::Timestamp,

    #[default(None)]
    revoked_at: Option<jiff::Timestamp>,

    // relatioins
    #[belongs_to(key = vault_key_id, references = id)]
    pub vault_key: toasty::Deferred<VaultKeysRecord>,

    #[belongs_to(key = wrapper_user_master_key_id, references = id)]
    wrapper_user_master_key: toasty::Deferred<Option<UserMasterKeysRecord>>,
}

impl TryFrom<VaultKeyWrapsRecord> for VaultKeyWrap {
    type Error = UsecaseError;

    fn try_from(value: VaultKeyWrapsRecord) -> Result<Self, Self::Error> {
        let VaultKeyWrapsRecord {
            id,
            vault_key_id,
            wrapper_user_master_key_id,
            key_wrap,
            created_at,
            ..
        } = value;

        Ok(Self {
            id,
            vault_key_id,
            wrapper_user_master_key_id,
            key_wrap,
            created_at: jiff_to_chrono(&created_at),
        })
    }
}
