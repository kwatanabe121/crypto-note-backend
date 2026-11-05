use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::dto::{ByteArray, user_master_key_dto::UserMasterKeyWrap},
};

#[async_trait]
pub trait KeyServiceInterface {
    async fn get_user_master_key_wrap(
        &mut self,
        user_id: Uuid,
        passkey_cred_id: ByteArray,
    ) -> Result<UserMasterKeyWrap>;
}
