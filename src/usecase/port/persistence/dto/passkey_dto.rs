use uuid::Uuid;

use crate::usecase::port::persistence::{
    authentication::passkey_repository::PasskeyCredData,
    dto::{AppDateTime, ByteArray},
};

#[derive(Debug, Clone)]
pub struct Passkey {
    pub id: Uuid,
    pub user_id: Uuid,
    pub encrypted_name: ByteArray,
    pub name_encryption_user_master_key_id: Uuid,
    pub credential_id: ByteArray,
    pub cred_data: PasskeyCredData,
    pub created_at: AppDateTime,
    pub last_used_at: Option<AppDateTime>,
    pub revoked_at: Option<AppDateTime>,
}
