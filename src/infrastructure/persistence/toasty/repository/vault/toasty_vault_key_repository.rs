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
                dto::vault_key_dto::{VaultKey, VaultKeyWrap, VaultKeyWrapper},
                vault_key_repository::VaultKeyRepository,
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
impl<'tx, 'a> VaultKeyRepository for ToastyVaultKeyRepository<'tx, 'a> {
    async fn create_vault_key(
        &mut self,
        vault_id: Uuid,
        vault_name: ByteArray,
        wrapper: VaultKeyWrapper,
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
        let create = toasty::create!(VaultKeyWrapsRecord {
            vault_key_id: vault_key_record.id,
            key_wrap
        });
        let create = match wrapper {
            VaultKeyWrapper::Passkey(passkey_id) => create.wrapper_passkey_id(Some(passkey_id)),
            VaultKeyWrapper::UserMasterKey(user_master_key_id) => {
                create.wrapper_user_master_key_id(user_master_key_id)
            }
        };
        let vault_key_wrap_record = create
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok((vault_key_record.into(), vault_key_wrap_record.try_into()?))
    }
}
