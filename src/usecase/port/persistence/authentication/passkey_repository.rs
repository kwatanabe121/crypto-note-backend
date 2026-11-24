use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::dto::{ByteArray, passkey_dto::Passkey},
};

pub type PasskeyCredData = webauthn_rs::prelude::Passkey;

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait PasskeyRepository {
    async fn create_passkey(
        &mut self,
        user_id: Uuid,
        encrypted_name: ByteArray,
        name_encryption_user_master_key_id: Uuid,
        cred_data: PasskeyCredData,
    ) -> Result<Passkey>;

    async fn get_active_by_credential_id_and_user_id(
        &mut self,
        credential_id: ByteArray,
        user_id: Uuid,
    ) -> Result<Passkey>;

    async fn update_credential(
        &mut self,
        result: &webauthn_rs::prelude::AuthenticationResult,
    ) -> Result<Passkey>;
}

#[async_trait]
impl<T: PasskeyRepository + Send> PasskeyRepository for &mut T {
    async fn create_passkey(
        &mut self,
        user_id: Uuid,
        encrypted_name: ByteArray,
        name_encryption_user_master_key_id: Uuid,
        cred_data: PasskeyCredData,
    ) -> Result<Passkey> {
        <T as PasskeyRepository>::create_passkey(
            &mut **self,
            user_id,
            encrypted_name,
            name_encryption_user_master_key_id,
            cred_data,
        )
        .await
    }

    async fn get_active_by_credential_id_and_user_id(
        &mut self,
        credential_id: ByteArray,
        user_id: Uuid,
    ) -> Result<Passkey> {
        <T as PasskeyRepository>::get_active_by_credential_id_and_user_id(
            &mut **self,
            credential_id,
            user_id,
        )
        .await
    }

    async fn update_credential(
        &mut self,
        result: &webauthn_rs::prelude::AuthenticationResult,
    ) -> Result<Passkey> {
        <T as PasskeyRepository>::update_credential(&mut **self, result).await
    }
}
