use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::{
        persistence::{
            authentication::user_master_key_repository::UserMasterKeyRepository,
            dto::{ByteArray, user_master_key_dto::UserMasterKeyWrap},
            repository_interface::HasNonTransactionalRepository,
            vault::{
                dto::vault_key_dto::{VaultKey, VaultKeyWrap},
                vault_key_repository::VaultKeyRepository,
            },
        },
        service::key_service::KeyServiceInterface,
    },
};

#[derive(Clone)]
pub struct KeyService<R> {
    repository: R,
}

impl<R> KeyService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl<R> KeyServiceInterface for KeyService<R>
where
    R: HasNonTransactionalRepository + Send + Sync,
{
    async fn get_user_master_key_wrap(
        &mut self,
        user_id: Uuid,
        passkey_cred_id: ByteArray,
    ) -> Result<UserMasterKeyWrap> {
        self.repository
            .user_master_key()
            .get_user_master_key_wrap(user_id, passkey_cred_id)
            .await
    }

    async fn get_vault_key_wrap(
        &mut self,
        vault_key_id: Uuid,
        user_id: Uuid,
    ) -> Result<(VaultKey, VaultKeyWrap)> {
        self.repository
            .vault_key()
            .get_vault_key_wrap(vault_key_id, user_id)
            .await
    }
}
