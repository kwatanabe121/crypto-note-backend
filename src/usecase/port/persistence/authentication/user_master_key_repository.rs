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
pub trait TransactionalUserMasterKeyRepository {
    async fn create_user_master_key(
        &mut self,
        id: Uuid,
        user_id: Uuid,
        passkey_id: Uuid,
        key_wrap: ByteArray,
    ) -> Result<(UserMasterKey, UserMasterKeyWrap)>;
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
}
