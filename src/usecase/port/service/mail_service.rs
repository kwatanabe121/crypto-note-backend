use async_trait::async_trait;

use crate::usecase::{
    error::Result,
    port::persistence::authentication::webauthn_request_repository::WebAuthnRequestToken,
};

#[mockall::automock]
#[async_trait]
pub trait MailServiceInterface {
    async fn send_signup_mail(&self, to: String, token: &WebAuthnRequestToken) -> Result<()>;
    async fn send_login_guide(&self, to: String) -> Result<()>;
}
