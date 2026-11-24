use async_trait::async_trait;

use crate::usecase::{
    error::Result,
    port::persistence::dto::{ByteArray, webauthn_request::WebAuthnRequest},
    segments::webauthn_request::WebAuthnRequestKindAndStatus,
};

/// WebAuthnリクエストトークンの型
pub type WebAuthnRequestToken = Vec<u8>;

/// トークンのバイト数
pub const WEBAUTHN_TOKEN_SIZE_IN_BYTE: usize = 32;

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait WebAuthnRequestRepository {
    async fn create_request(
        &mut self,
        token: WebAuthnRequestToken,
        kind_status: WebAuthnRequestKindAndStatus,
        state: ByteArray,
        valid_duration: chrono::Duration,
    ) -> Result<()>;

    async fn get_by_token(&mut self, token: WebAuthnRequestToken) -> Result<WebAuthnRequest>;

    async fn get_valid_request_by_token(
        &mut self,
        token: WebAuthnRequestToken,
    ) -> Result<WebAuthnRequest>;

    async fn update_request(
        &mut self,
        token: WebAuthnRequestToken,
        kind_and_status: Option<WebAuthnRequestKindAndStatus>,
        state: Option<ByteArray>,
    ) -> Result<()>;
}

#[async_trait]
impl<T: WebAuthnRequestRepository + Send> WebAuthnRequestRepository for &mut T {
    async fn create_request(
        &mut self,
        token: WebAuthnRequestToken,
        kind_status: WebAuthnRequestKindAndStatus,
        state: ByteArray,
        valid_duration: chrono::Duration,
    ) -> Result<()> {
        <T as WebAuthnRequestRepository>::create_request(
            &mut **self,
            token,
            kind_status,
            state,
            valid_duration,
        )
        .await
    }

    async fn get_by_token(&mut self, token: WebAuthnRequestToken) -> Result<WebAuthnRequest> {
        <T as WebAuthnRequestRepository>::get_by_token(&mut **self, token).await
    }

    async fn get_valid_request_by_token(
        &mut self,
        token: WebAuthnRequestToken,
    ) -> Result<WebAuthnRequest> {
        <T as WebAuthnRequestRepository>::get_valid_request_by_token(&mut **self, token).await
    }

    async fn update_request(
        &mut self,
        token: WebAuthnRequestToken,
        kind_and_status: Option<WebAuthnRequestKindAndStatus>,
        state: Option<ByteArray>,
    ) -> Result<()> {
        <T as WebAuthnRequestRepository>::update_request(&mut **self, token, kind_and_status, state)
            .await
    }
}
