use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::{
            jiff_to_chrono, user_master_key_wraps::UserMasterKeyWrapsRecord,
            user_sessions::UserSessionsRecord, users::UsersRecord,
        },
        vault::vault_key_wraps::VaultKeyWrapsRecord,
    },
    usecase::port::persistence::dto::passkey_dto::Passkey,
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

    pub passkey: String,

    #[auto]
    created_at: jiff::Timestamp,

    last_used_at: Option<jiff::Timestamp>,

    revoked_at: Option<jiff::Timestamp>,

    // relations
    #[belongs_to(key = user_id, references = id)]
    user: toasty::Deferred<UsersRecord>,

    #[has_many(pair = passkey)]
    user_master_key_wraps: toasty::Deferred<Vec<UserMasterKeyWrapsRecord>>,

    #[has_many(pair = source_passkey)]
    vault_key_wraps: toasty::Deferred<Vec<VaultKeyWrapsRecord>>,

    #[has_many(pair = passkey)]
    user_sessions: toasty::Deferred<Vec<UserSessionsRecord>>,
}

impl From<PasskeysRecord> for Passkey {
    fn from(value: PasskeysRecord) -> Self {
        let PasskeysRecord {
            id,
            user_id,
            encrypted_name,
            name_encryption_user_master_key_id,
            credential_id,
            passkey,
            created_at,
            last_used_at,
            revoked_at,
            ..
        } = value;

        Self {
            id,
            user_id,
            encrypted_name,
            name_encryption_user_master_key_id,
            credential_id,
            passkey,
            created_at: jiff_to_chrono(&created_at),
            last_used_at: last_used_at.map(|timestamp| jiff_to_chrono(&timestamp)),
            revoked_at: revoked_at.map(|timestamp| jiff_to_chrono(&timestamp)),
        }
    }
}

impl From<&PasskeysRecord> for Passkey {
    fn from(value: &PasskeysRecord) -> Self {
        let PasskeysRecord {
            id,
            user_id,
            encrypted_name,
            name_encryption_user_master_key_id,
            credential_id,
            passkey,
            created_at,
            last_used_at,
            revoked_at,
            ..
        } = value;

        Self {
            id: *id,
            user_id: *user_id,
            encrypted_name: encrypted_name.clone(),
            name_encryption_user_master_key_id: *name_encryption_user_master_key_id,
            credential_id: credential_id.clone(),
            passkey: passkey.clone(),
            created_at: jiff_to_chrono(created_at),
            last_used_at: last_used_at.map(|timestamp| jiff_to_chrono(&timestamp)),
            revoked_at: revoked_at.map(|timestamp| jiff_to_chrono(&timestamp)),
        }
    }
}
