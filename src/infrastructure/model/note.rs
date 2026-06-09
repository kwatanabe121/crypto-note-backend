use chrono::{DateTime, Utc};
use diesel::{
    HasQuery, associations::Identifiable, prelude::Insertable, query_builder::AsChangeset,
};
use uuid::Uuid;

use crate::{schema::notes, usecase::dto::notes::Note};

/// notesテーブルから読み込んだレコード
#[derive(HasQuery)]
#[diesel(table_name = notes)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NotesRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    pub body: Vec<u8>,
    pub encryption_version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<NotesRecord> for Note {
    fn from(value: NotesRecord) -> Self {
        Note {
            id: value.id,
            user_id: value.user_id,
            body: value.body,
            encryption_version: value.encryption_version,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

/// notesテーブルへの挿入データ
#[derive(Insertable)]
#[diesel(table_name = notes)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NewNotesRecord {
    pub user_id: Uuid,
    pub body: Vec<u8>,
    pub encryption_version: i32,
}

/// notesテーブルのレコード更新用データ
#[derive(AsChangeset, Identifiable)]
#[diesel(table_name = notes)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct UpdateNotesRecord {
    pub id: Uuid,
    pub body: Option<Vec<u8>>,
    pub encryption_version: Option<i32>,
}
