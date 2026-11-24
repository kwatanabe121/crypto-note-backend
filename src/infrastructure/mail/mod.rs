use async_trait::async_trait;

#[cfg(debug_assertions)]
use crate::infrastructure::mail::stdout::stdout_mail_service::StdoutMailService;
use crate::{
    infrastructure::mail::resend::resend_mail_service::ResendMailService,
    usecase::{
        error::Result,
        port::{
            persistence::authentication::webauthn_request_repository::WebAuthnRequestToken,
            service::mail_service::MailServiceInterface,
        },
    },
};

pub mod resend;

#[cfg(debug_assertions)]
pub mod stdout;

#[derive(Clone)]
pub enum MailBackend {
    Resend(ResendMailService),

    #[cfg(debug_assertions)]
    Stdout(StdoutMailService),
}

#[async_trait]
impl MailServiceInterface for MailBackend {
    async fn send_signup_mail(&self, to: String, token: &WebAuthnRequestToken) -> Result<()> {
        match self {
            Self::Resend(service) => service.send_signup_mail(to, token).await,

            #[cfg(debug_assertions)]
            Self::Stdout(service) => service.send_signup_mail(to, token).await,
        }
    }

    async fn send_login_guide(&self, to: String) -> Result<()> {
        match self {
            Self::Resend(service) => service.send_login_guide(to).await,

            #[cfg(debug_assertions)]
            Self::Stdout(service) => service.send_login_guide(to).await,
        }
    }
}
