use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::{
    authentication::{passkeys::PasskeysRecord, user_master_keys::UserMasterKeysRecord},
    vault::vaults::VaultsRecord,
};

#[derive(Debug, toasty::Model)]
#[table = "users"]
pub struct UsersRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[unique]
    #[column(type = varchar(256))]
    email: String,

    #[unique]
    #[column(type = varchar(256))]
    name: String,

    #[column(type = varchar(256))]
    display_name: String,

    #[index]
    current_user_master_key_id: Uuid,

    #[auto]
    created_at: jiff::Timestamp,

    #[auto]
    updated_at: jiff::Timestamp,

    // relations
    #[has_many(pair = user)]
    passkeys: toasty::Deferred<Vec<PasskeysRecord>>,

    #[has_many(pair = owner)]
    vaults: toasty::Deferred<Vec<VaultsRecord>>,

    #[has_one(pair = user)]
    current_user_master_key: toasty::Deferred<UserMasterKeysRecord>,
}
