use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::users::UsersRecord;

#[derive(Debug, toasty::Model)]
#[table = "devices"]
pub struct DevicesRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    user_id: Uuid,

    #[column(type = varchar(100))]
    name: String,

    credential_id: Vec<u8>,
    public_key: Vec<u8>,
    sign_count: u64,

    #[auto]
    created_at: jiff::Timestamp,

    #[default(None)]
    last_used_at: Option<jiff::Timestamp>,

    #[belongs_to(key = user_id, references = id)]
    user: toasty::Deferred<UsersRecord>,
}
