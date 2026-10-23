use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::vault::dto::vault_dto::{Vault, VaultStructure},
};

#[async_trait]
pub trait VaultRepository {
    async fn create_vault(
        &mut self,
        owner_user_id: Uuid,
        current_vault_key_id: Uuid,
    ) -> Result<Vault>;

    async fn get_vault_structure(&mut self, vault_id: Uuid) -> Result<VaultStructure>;
}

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
