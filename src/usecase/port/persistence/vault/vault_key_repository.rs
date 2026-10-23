use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::{
        dto::ByteArray,
        vault::dto::vault_key_dto::{VaultKey, VaultKeyWrap},
    },
};

#[async_trait]
pub trait TransactionalVaultKeyRepository {
    async fn create_vault_key(
        &mut self,
        vault_id: Uuid,
        vault_name: ByteArray,
        wrapper_user_master_key_id: Uuid,
        key_wrap: ByteArray,
    ) -> Result<(VaultKey, VaultKeyWrap)>;
}
