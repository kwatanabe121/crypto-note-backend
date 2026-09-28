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
