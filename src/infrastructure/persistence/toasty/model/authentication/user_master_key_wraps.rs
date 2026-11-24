use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::authentication::{
        jiff_to_chrono, passkeys::PasskeysRecord, user_master_keys::UserMasterKeysRecord,
    },
    usecase::port::persistence::dto::user_master_key_dto::UserMasterKeyWrap,
};

#[derive(Debug, Clone, toasty::Model)]
#[table = "user_master_key_wraps"]
pub struct UserMasterKeyWrapsRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    user_master_key_id: Uuid,

    #[index]
    wrapper_passkey_id: Uuid,

    key_wrap: Vec<u8>,

    #[auto]
    created_at: jiff::Timestamp,

    #[default(None)]
    revoked_at: Option<jiff::Timestamp>,

    // relations
    #[belongs_to(key = user_master_key_id, references = id)]
    user_master_key: toasty::Deferred<UserMasterKeysRecord>,

    #[belongs_to(key = wrapper_passkey_id, references = id)]
    passkey: toasty::Deferred<PasskeysRecord>,
}

impl From<UserMasterKeyWrapsRecord> for UserMasterKeyWrap {
    fn from(value: UserMasterKeyWrapsRecord) -> Self {
        let UserMasterKeyWrapsRecord {
            id,
            user_master_key_id,
            wrapper_passkey_id,
            key_wrap,
            created_at,
            revoked_at,
            ..
        } = value;

        UserMasterKeyWrap {
            id,
            user_master_key_id,
            wrapper_passkey_id,
            key_wrap,
            created_at: jiff_to_chrono(&created_at),
            revoked_at: revoked_at.map(|timestamp| jiff_to_chrono(&timestamp)),
        }
    }
}
