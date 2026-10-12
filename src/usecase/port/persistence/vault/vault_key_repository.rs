use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::{
        dto::ByteArray,
        vault::dto::vault_key_dto::{VaultKey, VaultKeyWrap, VaultKeyWrapper},
    },
};

#[async_trait]
pub trait VaultKeyRepository {
    async fn create_vault_key(
        &mut self,
        vault_id: Uuid,
        vault_name: ByteArray,
        wrapper: VaultKeyWrapper,
        key_wrap: ByteArray,
    ) -> Result<(VaultKey, VaultKeyWrap)>;
}
