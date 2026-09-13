use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::{
    authentication::{
        user_master_key_wraps::UserMasterKeyWrapsRecord, user_sessions::UserSessionsRecord,
        users::UsersRecord,
    },
    vault::vault_key_wraps::VaultKeyWrapsRecord,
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

    passkey: String,

    wrapped_user_key: Vec<u8>,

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
