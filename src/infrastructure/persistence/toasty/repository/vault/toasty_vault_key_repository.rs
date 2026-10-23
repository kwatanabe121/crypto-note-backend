use async_trait::async_trait;
use toasty::Transaction;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::vault::{
        vault_key_wraps::VaultKeyWrapsRecord, vault_keys::VaultKeysRecord,
    },
    usecase::{
        error::{DbError, Result, UsecaseError},
        port::persistence::{
            dto::ByteArray,
            vault::{
                dto::vault_key_dto::{VaultKey, VaultKeyWrap},
                vault_key_repository::TransactionalVaultKeyRepository,
            },
        },
    },
};

pub struct ToastyVaultKeyRepository<'tx, 'a>
where
    'tx: 'a,
{
    executor: &'a mut Transaction<'tx>,
}

impl<'tx, 'a> ToastyVaultKeyRepository<'tx, 'a>
where
    'tx: 'a,
{
    pub fn new(executor: &'a mut Transaction<'tx>) -> Self {
        Self { executor }
    }
}

#[async_trait]
impl<'tx, 'a> TransactionalVaultKeyRepository for ToastyVaultKeyRepository<'tx, 'a> {
    async fn create_vault_key(
        &mut self,
        vault_id: Uuid,
        vault_name: ByteArray,
        wrapper_user_master_key_id: Uuid,
        key_wrap: ByteArray,
    ) -> Result<(VaultKey, VaultKeyWrap)> {
        // vault_keyレコード作成
        let vault_key_record = toasty::create!(VaultKeysRecord {
            vault_id,
            vault_name
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // vault_key_wrapレコード作成
        let vault_key_wrap_record = toasty::create!(VaultKeyWrapsRecord {
            vault_key_id: vault_key_record.id,
            wrapper_user_master_key_id,
            key_wrap
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok((vault_key_record.into(), vault_key_wrap_record.try_into()?))
    }
}
