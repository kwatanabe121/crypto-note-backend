use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::{
            jiff_to_chrono, user_master_key_wraps::UserMasterKeyWrapsRecord, users::UsersRecord,
        },
        vault::vault_key_wraps::VaultKeyWrapsRecord,
    },
    usecase::port::persistence::dto::user_master_key_dto::UserMasterKey,
};

#[derive(Debug, Clone, toasty::Model)]
#[table = "user_master_keys"]
pub struct UserMasterKeysRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    user_id: Uuid,

    #[auto]
    created_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = user_id, references = id)]
    user: toasty::Deferred<UsersRecord>,

    #[has_many(pair = user_master_key)]
    user_master_key_wraps: toasty::Deferred<Vec<UserMasterKeyWrapsRecord>>,

    #[has_many(pair = wrapper_user_master_key)]
    vault_key_wraps: toasty::Deferred<Vec<VaultKeyWrapsRecord>>,
}

impl From<UserMasterKeysRecord> for UserMasterKey {
    fn from(value: UserMasterKeysRecord) -> Self {
        let UserMasterKeysRecord {
            id,
            user_id,
            created_at,
            ..
        } = value;

        UserMasterKey {
            id,
            user_id,
            created_at: jiff_to_chrono(&created_at),
        }
    }
}
