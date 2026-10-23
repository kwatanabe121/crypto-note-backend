use async_trait::async_trait;
use toasty::Transaction;
use tracing::{error, info};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::authentication::{
        user_master_key_wraps::UserMasterKeyWrapsRecord, user_master_keys::UserMasterKeysRecord,
    },
    usecase::{
        error::{DbError, Result, UsecaseError},
        port::persistence::{
            authentication::user_master_key_repository::TransactionalUserMasterKeyRepository,
            dto::{
                ByteArray,
                user_master_key_dto::{UserMasterKey, UserMasterKeyWrap},
            },
        },
    },
};

pub struct ToastyUserMasterKeyRepository<'tx, 'a>
where
    'tx: 'a,
{
    executor: &'a mut Transaction<'tx>,
}

impl<'tx, 'a> ToastyUserMasterKeyRepository<'tx, 'a>
where
    'tx: 'a,
{
    pub fn new(executor: &'a mut Transaction<'tx>) -> Self {
        Self { executor }
    }
}

#[async_trait]
impl<'tx, 'a> TransactionalUserMasterKeyRepository for ToastyUserMasterKeyRepository<'tx, 'a>
where
    'tx: 'a,
{
    async fn create_user_master_key(
        &mut self,
        id: Uuid,
        user_id: Uuid,
        passkey_id: Uuid,
        key_wrap: ByteArray,
    ) -> Result<(UserMasterKey, UserMasterKeyWrap)> {
        let user_master_key = toasty::create!(UserMasterKeysRecord { id, user_id })
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        info!("debug: user_master_key inserted.");

        let now = jiff::Timestamp::now();
        let user_master_key_wrap = toasty::create!(UserMasterKeyWrapsRecord {
            user_master_key_id: id,
            wrapper_passkey_id: passkey_id,
            key_wrap,
            created_at: now,
            revoked_at: None,
        })
        .exec(self.executor)
        .await
        .map_err(|e| {
            error!("{e:?}");
            UsecaseError::Db(DbError::QueryFailed)
        })?;
        info!("debug: user_master_key_wrap inserted.");

        Ok((user_master_key.into(), user_master_key_wrap.into()))
    }
}
