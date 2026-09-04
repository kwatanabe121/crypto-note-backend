use serde::Serialize;
use uuid::Uuid;

use crate::usecase::dto::{AppDateTime, users::UserId};

/// バイト列の型
pub type ByteArray = Vec<u8>;

/// noteのIDの型
pub type NoteId = Uuid;

/// noteのデータ
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Note {
    pub id: NoteId,
    pub user_id: UserId,
    pub body: ByteArray,
    pub encryption_version: i32,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
}

/// note作成リクエスト
pub struct CreateNoteInput {
    pub user_id: UserId,
    pub body: ByteArray,
    pub encryption_version: i32,
}

/// note更新リクエスト
pub struct UpdateNoteInput {
    pub id: NoteId,
    pub body: Option<ByteArray>,
    pub encryption_version: Option<i32>,
}
