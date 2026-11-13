use async_trait::async_trait;
use toasty::{Executor, Transaction};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::users::UsersRecord,
        vault::{vault_key_wraps::VaultKeyWrapsRecord, vault_keys::VaultKeysRecord},
    },
    usecase::{
        error::{DbError, Result, UsecaseError},
        port::persistence::{
            dto::ByteArray,
            vault::{
                dto::vault_key_dto::{VaultKey, VaultKeyWrap},
                vault_key_repository::{TransactionalVaultKeyRepository, VaultKeyRepository},
            },
        },
    },
};

pub struct ToastyVaultKeyRepository<'a, E: Executor> {
    executor: &'a mut E,
}

impl<'a, E: Executor> ToastyVaultKeyRepository<'a, E> {
    pub fn new(executor: &'a mut E) -> Self {
        Self { executor }
    }
}

#[async_trait]
impl<'a, E: Executor> VaultKeyRepository for ToastyVaultKeyRepository<'a, E> {
    async fn get_vault_key_wrap(
        &mut self,
        vault_key_id: Uuid,
        user_id: Uuid,
    ) -> Result<(VaultKey, VaultKeyWrap)> {
        let user_record = UsersRecord::get_by_id(self.executor, user_id)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        let key_wrap_record = VaultKeyWrapsRecord::filter_by_vault_key_id(vault_key_id)
            .filter(VaultKeyWrapsRecord::fields().revoked_at().is_none())
            .filter(
                VaultKeyWrapsRecord::fields()
                    .wrapper_user_master_key()
                    .id()
                    .eq(user_record.current_user_master_key_id),
            )
            .include(VaultKeyWrapsRecord::fields().vault_key())
            .first()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?
            .ok_or(UsecaseError::Db(DbError::RecordNotFound))?;

        Ok((
            key_wrap_record.vault_key.get().clone().into(),
            key_wrap_record.try_into()?,
        ))
    }
}

#[async_trait]
impl<'tx, 'a> TransactionalVaultKeyRepository for ToastyVaultKeyRepository<'a, Transaction<'tx>> {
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
