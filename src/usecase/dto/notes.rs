use crate::usecase::dto::users::UserId;

/// バイト列の型
pub type ByteArray = Vec<u8>;

/// note作成リクエスト
pub struct CreateNoteInput {
    pub user_id: UserId,
    pub body: ByteArray,
    pub encryption_version: i32,
}

/// note更新リクエスト
pub struct UpdateNoteInput {
    pub body: Option<ByteArray>,
    pub encryption_version: Option<i32>,
}
