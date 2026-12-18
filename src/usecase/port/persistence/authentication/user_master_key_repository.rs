use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::dto::{
        ByteArray,
        user_master_key_dto::{UserMasterKey, UserMasterKeyWrap},
    },
};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait UserMasterKeyRepository {
    async fn get_user_master_key_wrap(
        &mut self,
        user_id: Uuid,
        passkey_cred_id: ByteArray,
    ) -> Result<UserMasterKeyWrap>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait TransactionalUserMasterKeyRepository {
    async fn create_user_master_key(
        &mut self,
        id: Uuid,
        user_id: Uuid,
        passkey_id: Uuid,
        key_wrap: ByteArray,
    ) -> Result<(UserMasterKey, UserMasterKeyWrap)>;

    async fn add_user_master_key_wrap(
        &mut self,
        user_master_key_id: Uuid,
        passkey_id: Uuid,
        key_wrap: ByteArray,
    ) -> Result<UserMasterKeyWrap>;
}

#[async_trait]
impl<T: UserMasterKeyRepository + Send> UserMasterKeyRepository for &mut T {
    async fn get_user_master_key_wrap(
        &mut self,
        user_id: Uuid,
        passkey_cred_id: ByteArray,
    ) -> Result<UserMasterKeyWrap> {
        <T as UserMasterKeyRepository>::get_user_master_key_wrap(
            &mut **self,
            user_id,
            passkey_cred_id,
        )
        .await
    }
}

#[async_trait]
impl<T: TransactionalUserMasterKeyRepository + Send> TransactionalUserMasterKeyRepository
    for &mut T
{
    async fn create_user_master_key(
        &mut self,
        id: Uuid,
        user_id: Uuid,
        passkey_id: Uuid,
        key_wrap: ByteArray,
    ) -> Result<(UserMasterKey, UserMasterKeyWrap)> {
        <T as TransactionalUserMasterKeyRepository>::create_user_master_key(
            &mut **self,
            id,
            user_id,
            passkey_id,
            key_wrap,
        )
        .await
    }

    async fn add_user_master_key_wrap(
        &mut self,
        user_master_key_id: Uuid,
        passkey_id: Uuid,
        key_wrap: ByteArray,
    ) -> Result<UserMasterKeyWrap> {
        <T as TransactionalUserMasterKeyRepository>::add_user_master_key_wrap(
            &mut **self,
            user_master_key_id,
            passkey_id,
            key_wrap,
        )
        .await
    }
}
