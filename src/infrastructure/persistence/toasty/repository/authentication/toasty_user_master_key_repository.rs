use async_trait::async_trait;
use toasty::{Executor, Transaction};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::authentication::{
        user_master_key_wraps::UserMasterKeyWrapsRecord, user_master_keys::UserMasterKeysRecord,
    },
    usecase::{
        error::{DbError, Result, UsecaseError},
        port::persistence::{
            authentication::user_master_key_repository::{
                TransactionalUserMasterKeyRepository, UserMasterKeyRepository,
            },
            dto::{
                ByteArray,
                user_master_key_dto::{UserMasterKey, UserMasterKeyWrap},
            },
        },
    },
};

pub struct ToastyUserMasterKeyRepository<'a, E: Executor> {
    executor: &'a mut E,
}

impl<'a, E: Executor> ToastyUserMasterKeyRepository<'a, E> {
    pub fn new(executor: &'a mut E) -> Self {
        Self { executor }
    }
}

#[async_trait]
impl<'a, E: Executor> UserMasterKeyRepository for ToastyUserMasterKeyRepository<'a, E> {
    async fn get_user_master_key_wrap(
        &mut self,
        user_id: Uuid,
        passkey_cred_id: ByteArray,
    ) -> Result<UserMasterKeyWrap> {
        let key_wrap = UserMasterKeyWrapsRecord::all()
            .filter(UserMasterKeyWrapsRecord::fields().revoked_at().is_none())
            .filter(
                UserMasterKeyWrapsRecord::fields()
                    .user_master_key()
                    .user()
                    .id()
                    .eq(user_id),
            )
            .filter(
                UserMasterKeyWrapsRecord::fields()
                    .passkey()
                    .credential_id()
                    .eq(passkey_cred_id),
            )
            .first()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        let Some(key_wrap) = key_wrap else {
            return Err(UsecaseError::Db(DbError::RecordNotFound));
        };

        Ok(key_wrap.into())
    }
}

#[async_trait]
impl<'tx, 'a> TransactionalUserMasterKeyRepository
    for ToastyUserMasterKeyRepository<'a, Transaction<'tx>>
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
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok((user_master_key.into(), user_master_key_wrap.into()))
    }

    async fn add_user_master_key_wrap(
        &mut self,
        user_master_key_id: Uuid,
        passkey_id: Uuid,
        key_wrap: ByteArray,
    ) -> Result<UserMasterKeyWrap> {
        let user_master_key_wrap = toasty::create!(UserMasterKeyWrapsRecord {
            user_master_key_id,
            wrapper_passkey_id: passkey_id,
            key_wrap,
            revoked_at: None
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(user_master_key_wrap.into())
    }
}
