use uuid::Uuid;

use crate::usecase::port::persistence::dto::{AppDateTime, ByteArray};

#[derive(Debug, Clone, PartialEq)]
pub struct UserMasterKeyWrap {
    pub id: Uuid,
    pub user_master_key_id: Uuid,
    pub wrapper_passkey_id: Uuid,
    pub key_wrap: ByteArray,
    pub created_at: AppDateTime,
    pub revoked_at: Option<AppDateTime>,
}

#[derive(Debug, Clone)]
pub struct UserMasterKey {
    pub id: Uuid,
    pub user_id: Uuid,
    pub created_at: AppDateTime,
}
