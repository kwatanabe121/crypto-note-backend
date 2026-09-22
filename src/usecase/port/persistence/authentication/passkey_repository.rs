use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::dto::{ByteArray, passkey_dto::Passkey},
};

pub type PasskeyCredData = webauthn_rs::prelude::Passkey;

#[async_trait]
pub trait PasskeyRepository {
    async fn create_passkey(
        &mut self,
        user_id: Uuid,
        encrypted_name: ByteArray,
        name_encryption_user_master_key_id: Uuid,
        cred_data: PasskeyCredData,
    ) -> Result<Passkey>;

    async fn get_by_credential_id(&mut self, credential_id: ByteArray) -> Result<Passkey>;

    async fn update_credential(&mut self, cred_data: PasskeyCredData) -> Result<()>;
}
