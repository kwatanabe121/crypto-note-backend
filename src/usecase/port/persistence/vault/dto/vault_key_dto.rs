use uuid::Uuid;

use crate::usecase::port::persistence::dto::{AppDateTime, ByteArray};

pub struct VaultKey {
    pub id: Uuid,
    pub vault_id: Uuid,
    pub vault_name: ByteArray,
    pub sign_key_seed_wrap: ByteArray,
    pub created_at: AppDateTime,
}

pub struct VaultKeyWrap {
    pub id: Uuid,
    pub vault_key_id: Uuid,
    pub wrapper_user_master_key_id: Uuid,
    pub key_wrap: ByteArray,
    pub created_at: AppDateTime,
}
