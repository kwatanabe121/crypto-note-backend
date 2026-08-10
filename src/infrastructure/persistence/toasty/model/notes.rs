use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::users::UsersRecord, usecase::dto::notes::Note,
};

#[derive(Debug, toasty::Model)]
#[table = "notes"]
pub struct NotesRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub user_id: Uuid,
    pub body: Vec<u8>,
    pub encryption_version: i32,

    #[auto]
    pub created_at: jiff::Timestamp,

    #[auto]
    pub updated_at: jiff::Timestamp,

    #[belongs_to(key = user_id, references = id)]
    user: toasty::Deferred<UsersRecord>,
}

fn jiff_to_chrono(timestamp: jiff::Timestamp) -> Option<DateTime<Utc>> {
    let nanos = timestamp.as_nanosecond();

    let seconds = nanos.div_euclid(1_000_000_000);
    let subsec_nanos = nanos.rem_euclid(1_000_000_000);

    DateTime::from_timestamp(i64::try_from(seconds).ok()?, subsec_nanos as u32)
}

impl From<NotesRecord> for Note {
    fn from(value: NotesRecord) -> Self {
        Note {
            id: value.id,
            user_id: value.user_id,
            body: value.body,
            encryption_version: value.encryption_version,
            created_at: jiff_to_chrono(value.created_at).unwrap(),
            updated_at: jiff_to_chrono(value.updated_at).unwrap(),
        }
    }
}
