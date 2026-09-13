use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::authentication::{
    passkeys::PasskeysRecord, user_master_keys::UserMasterKeysRecord,
};

#[derive(Debug, toasty::Model)]
#[table = "user_master_key_wraps"]
pub struct UserMasterKeyWrapsRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    user_master_key_id: Uuid,

    #[index]
    passkey_id: Uuid,

    key_wraps: Vec<u8>,

    created_at: jiff::Timestamp,

    revoked_at: Option<jiff::Timestamp>,

    // relations
    #[belongs_to(key = user_master_key_id, references = id)]
    user_master_key: toasty::Deferred<UserMasterKeysRecord>,

    #[belongs_to(key = passkey_id, references = id)]
    passkey: toasty::Deferred<PasskeysRecord>,
}
