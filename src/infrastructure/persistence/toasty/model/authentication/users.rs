use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::{
            jiff_to_chrono, passkeys::PasskeysRecord, user_master_keys::UserMasterKeysRecord,
        },
        vault::vaults::VaultsRecord,
    },
    usecase::port::persistence::dto::user_dto::User,
};

#[derive(Debug, Clone, toasty::Model)]
#[table = "users"]
pub struct UsersRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[unique]
    #[column(type = varchar(256))]
    pub email: String,

    #[unique]
    #[column(type = varchar(256))]
    pub name: String,

    #[column(type = varchar(256))]
    pub display_name: String,

    #[index]
    pub current_user_master_key_id: Uuid,

    #[default(10485760)] // 10MB
    pub data_limit: u64,

    #[auto]
    created_at: jiff::Timestamp,

    #[auto]
    updated_at: jiff::Timestamp,

    // relations
    #[has_many(pair = user)]
    pub passkeys: toasty::Deferred<Vec<PasskeysRecord>>,

    #[has_many(pair = owner)]
    pub vaults: toasty::Deferred<Vec<VaultsRecord>>,

    #[has_one(pair = user)]
    current_user_master_key: toasty::Deferred<Option<UserMasterKeysRecord>>,
}

impl From<UsersRecord> for User {
    fn from(value: UsersRecord) -> Self {
        let UsersRecord {
            id,
            email,
            name,
            display_name,
            current_user_master_key_id,
            created_at,
            updated_at,
            ..
        } = value;

        Self {
            id,
            email,
            name,
            display_name,
            current_user_master_key_id,
            created_at: jiff_to_chrono(&created_at),
            updated_at: jiff_to_chrono(&updated_at),
        }
    }
}
