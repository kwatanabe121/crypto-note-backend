use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::vault::dto::vault_dto::{Vault, VaultStructure},
};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait VaultRepository {
    async fn create_vault(
        &mut self,
        vault_id: Uuid,
        owner_user_id: Uuid,
        current_vault_key_id: Uuid,
    ) -> Result<Vault>;

    async fn get_vault_structure(&mut self, vault_id: Uuid) -> Result<VaultStructure>;
}

#[async_trait]
impl<T: VaultRepository + Send> VaultRepository for &mut T {
    async fn create_vault(
        &mut self,
        vault_id: Uuid,
        owner_user_id: Uuid,
        current_vault_key_id: Uuid,
    ) -> Result<Vault> {
        T::create_vault(&mut **self, vault_id, owner_user_id, current_vault_key_id).await
    }

    async fn get_vault_structure(&mut self, vault_id: Uuid) -> Result<VaultStructure> {
        T::get_vault_structure(&mut **self, vault_id).await
    }
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait TransactionalVaultRepository {
    async fn update_vault(
        &mut self,
        id: Uuid,
        owner_user_id: Option<Uuid>,
        current_vault_key_id: Option<Uuid>,
    ) -> Result<()>;

    async fn delete_vault(&mut self, id: Uuid) -> Result<()>;
}

#[async_trait]
impl<T: TransactionalVaultRepository + Send> TransactionalVaultRepository for &mut T {
    async fn update_vault(
        &mut self,
        id: Uuid,
        owner_user_id: Option<Uuid>,
        current_vault_key_id: Option<Uuid>,
    ) -> Result<()> {
        T::update_vault(&mut **self, id, owner_user_id, current_vault_key_id).await
    }

    async fn delete_vault(&mut self, id: Uuid) -> Result<()> {
        T::delete_vault(&mut **self, id).await
    }
}
