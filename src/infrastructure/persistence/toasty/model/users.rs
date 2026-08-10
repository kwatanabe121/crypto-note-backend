use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::{
    devices::DevicesRecord, notes::NotesRecord,
};

#[derive(Debug, toasty::Model)]
#[table = "users"]
pub struct UsersRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[unique]
    #[column(type = varchar(255))]
    email: String,

    #[auto]
    created_at: jiff::Timestamp,

    #[auto]
    updated_at: jiff::Timestamp,

    #[has_many(pair = user)]
    notes: toasty::Deferred<Vec<NotesRecord>>,

    #[has_many(pair = user)]
    devices: toasty::Deferred<Vec<DevicesRecord>>,
}
