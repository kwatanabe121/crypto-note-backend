use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::{
            jiff_to_chrono, user_master_key_wraps::UserMasterKeyWrapsRecord,
            user_sessions::UserSessionsRecord, users::UsersRecord,
        },
        vault::vault_key_wraps::VaultKeyWrapsRecord,
    },
    usecase::{
        error::{ApplicationError, Result, UsecaseError},
        port::persistence::{
            authentication::passkey_repository::PasskeyCredData, dto::passkey_dto::Passkey,
        },
    },
};

#[derive(Debug, toasty::Model)]
#[table = "passkeys"]
pub struct PasskeysRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    user_id: Uuid,

    encrypted_name: Vec<u8>,

    #[index]
    name_encryption_user_master_key_id: Uuid,

    #[unique]
    #[index]
    credential_id: Vec<u8>,

    pub cred_data: String,

    #[auto]
    created_at: jiff::Timestamp,

    #[default(None)]
    last_used_at: Option<jiff::Timestamp>,

    #[default(None)]
    revoked_at: Option<jiff::Timestamp>,

    // relations
    #[belongs_to(key = user_id, references = id)]
    user: toasty::Deferred<UsersRecord>,

    #[has_many(pair = passkey)]
    user_master_key_wraps: toasty::Deferred<Vec<UserMasterKeyWrapsRecord>>,

    #[has_many(pair = wrapper_passkey)]
    vault_key_wraps: toasty::Deferred<Vec<VaultKeyWrapsRecord>>,

    #[has_many(pair = passkey)]
    user_sessions: toasty::Deferred<Vec<UserSessionsRecord>>,
}

impl TryFrom<PasskeysRecord> for Passkey {
    type Error = UsecaseError;

    fn try_from(value: PasskeysRecord) -> Result<Self> {
        let PasskeysRecord {
            id,
            user_id,
            encrypted_name,
            name_encryption_user_master_key_id,
            credential_id,
            cred_data,
            created_at,
            last_used_at,
            revoked_at,
            ..
        } = value;

        let cred_data = serde_json::from_str::<PasskeyCredData>(&cred_data).map_err(|err| {
            tracing::error!(passkey_id = %id, error = ?err, "failed to convert PasskeysRecord to Passkey");
            UsecaseError::Application(ApplicationError::InconsistentData)
        })?;

        Ok(Self {
            id,
            user_id,
            encrypted_name,
            name_encryption_user_master_key_id,
            credential_id,
            cred_data,
            created_at: jiff_to_chrono(&created_at),
            last_used_at: last_used_at.map(|timestamp| jiff_to_chrono(&timestamp)),
            revoked_at: revoked_at.map(|timestamp| jiff_to_chrono(&timestamp)),
        })
    }
}

impl TryFrom<&PasskeysRecord> for Passkey {
    type Error = UsecaseError;

    fn try_from(value: &PasskeysRecord) -> Result<Self> {
        let cred_data =
            serde_json::from_str::<PasskeyCredData>(&value.cred_data).map_err(|err| {
                tracing::error!(passkey_id = %value.id, error = ?err, "failed to convert PasskeysRecord to Passkey");
                UsecaseError::Application(ApplicationError::InconsistentData)
            })?;

        Ok(Self {
            id: value.id,
            user_id: value.user_id,
            encrypted_name: value.encrypted_name.clone(),
            name_encryption_user_master_key_id: value.name_encryption_user_master_key_id,
            credential_id: value.credential_id.clone(),
            cred_data,
            created_at: jiff_to_chrono(&value.created_at),
            last_used_at: value
                .last_used_at
                .map(|timestamp| jiff_to_chrono(&timestamp)),
            revoked_at: value.revoked_at.map(|timestamp| jiff_to_chrono(&timestamp)),
        })
    }
}
