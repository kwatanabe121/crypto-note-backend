use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::{
        dto::ByteArray,
        vault::dto::vault_key_dto::{VaultKey, VaultKeyWrap},
    },
};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait VaultKeyRepository {
    async fn get_vault_key_wrap(
        &mut self,
        vault_key_id: Uuid,
        user_id: Uuid,
    ) -> Result<(VaultKey, VaultKeyWrap)>;
}

#[async_trait]
impl<T: VaultKeyRepository + Send> VaultKeyRepository for &mut T {
    async fn get_vault_key_wrap(
        &mut self,
        vault_key_id: Uuid,
        user_id: Uuid,
    ) -> Result<(VaultKey, VaultKeyWrap)> {
        T::get_vault_key_wrap(&mut **self, vault_key_id, user_id).await
    }
}

#[cfg_attr(test, mockall::automock)]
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

#[async_trait]
impl<T: TransactionalVaultKeyRepository + Send> TransactionalVaultKeyRepository for &mut T {
    async fn create_vault_key(
        &mut self,
        vault_id: Uuid,
        vault_name: ByteArray,
        wrapper_user_master_key_id: Uuid,
        key_wrap: ByteArray,
    ) -> Result<(VaultKey, VaultKeyWrap)> {
        T::create_vault_key(
            &mut **self,
            vault_id,
            vault_name,
            wrapper_user_master_key_id,
            key_wrap,
        )
        .await
    }
}
