use uuid::Uuid;

use crate::usecase::port::persistence::dto::{AppDateTime, ByteArray};

pub struct VaultKey {
    pub id: Uuid,
    pub vault_id: Uuid,
    pub vault_name: ByteArray,
    pub created_at: AppDateTime,
}

/// 保管庫鍵のラッパーの識別子
pub enum VaultKeyWrapper {
    UserMasterKey(Uuid),
    Passkey(Uuid),
}

pub struct VaultKeyWrap {
    pub id: Uuid,
    pub vault_key_id: Uuid,
    pub wrapper: VaultKeyWrapper,
    pub key_wrap: ByteArray,
    pub created_at: AppDateTime,
}
