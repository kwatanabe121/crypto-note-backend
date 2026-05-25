use chrono::{DateTime, Utc};
use diesel::{deserialize::Queryable, prelude::Insertable};
use uuid::Uuid;

use crate::schema::notes;

/// notesテーブルから読み込んだレコード
#[derive(Queryable)]
#[diesel(table_name = notes)]
pub struct NotesRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    pub body: Vec<u8>,
    pub encryption_version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// notesテーブルへの挿入データ
#[derive(Insertable)]
#[diesel(table_name = notes)]
pub struct NewNotesRecord {
    pub user_id: Uuid,
    pub body: Vec<u8>,
    pub encryption_version: i32,
}
