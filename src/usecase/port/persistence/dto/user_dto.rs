use uuid::Uuid;

use crate::usecase::port::persistence::dto::{AppDateTime, passkey_dto::Passkey};

#[derive(Debug, Clone)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub display_name: String,
    pub current_user_master_key_id: Uuid,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
}

#[derive(Debug, Clone)]
pub struct UserAuthData {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub display_name: String,
    pub passkeys: Vec<Passkey>,
}
