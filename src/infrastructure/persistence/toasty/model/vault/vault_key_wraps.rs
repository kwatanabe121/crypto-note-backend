use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::{
            jiff_to_chrono, passkeys::PasskeysRecord, user_master_keys::UserMasterKeysRecord,
        },
        vault::vault_keys::VaultKeysRecord,
    },
    usecase::{
        error::{ApplicationError, UsecaseError},
        port::persistence::vault::dto::vault_key_dto::{VaultKeyWrap, VaultKeyWrapper},
    },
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
    #[default(None)]
    wrapper_passkey_id: Option<Uuid>,

    #[index]
    #[default(None)]
    wrapper_user_master_key_id: Option<Uuid>,

    #[default(None)]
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

impl TryFrom<VaultKeyWrapsRecord> for VaultKeyWrap {
    type Error = UsecaseError;

    fn try_from(value: VaultKeyWrapsRecord) -> Result<Self, Self::Error> {
        let VaultKeyWrapsRecord {
            id,
            vault_key_id,
            wrapper_passkey_id,
            wrapper_user_master_key_id,
            key_wrap,
            created_at,
            ..
        } = value;

        let wrapper = match (wrapper_passkey_id, wrapper_user_master_key_id) {
            (Some(passkey_id), None) => VaultKeyWrapper::Passkey(passkey_id),
            (None, Some(user_master_key_id)) => VaultKeyWrapper::UserMasterKey(user_master_key_id),
            _ => {
                return Err(UsecaseError::Application(
                    ApplicationError::InconsistentData,
                ));
            }
        };

        Ok(Self {
            id,
            vault_key_id,
            wrapper,
            key_wrap,
            created_at: jiff_to_chrono(&created_at),
        })
    }
}
