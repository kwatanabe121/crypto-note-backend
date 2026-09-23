use std::env;

use async_trait::async_trait;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use resend_rs::{Resend, types::CreateEmailBaseOptions};

use crate::usecase::{
    error::{Result, UsecaseError},
    port::{
        persistence::authentication::webauthn_request_repository::WebAuthnRequestToken,
        service::mail_service::MailServiceInterface,
    },
};

#[derive(Clone)]
pub struct ResendMailService {
    base_url: String,
    mail_address: String,
    resend: Resend,
}

impl ResendMailService {
    pub fn new() -> Result<Self> {
        let base_url = env::var("URL").map_err(|_| UsecaseError::InternalServerError)?;
        let mail_address =
            env::var("MAIL_ADDRESS").map_err(|_| UsecaseError::InternalServerError)?;
        let resend_api_key =
            env::var("RESEND_API_KEY").map_err(|_| UsecaseError::InternalServerError)?;
        let resend = Resend::new(&resend_api_key);

        Ok(Self {
            base_url,
            mail_address,
            resend,
        })
    }
}

#[async_trait]
impl MailServiceInterface for ResendMailService {
    async fn send_signup_mail(&self, to: String, token: &WebAuthnRequestToken) -> Result<()> {
        let token_str = URL_SAFE_NO_PAD.encode(token);
        let signup_url = format!("{}/auth/signup/form?token={}", self.base_url, token_str);
        let html = format!("<a href=\"{}\">サインアップ</a>", signup_url);

        let email = CreateEmailBaseOptions::new(
            self.mail_address.clone(),
            vec![to],
            "minoboxにサインアップ",
        )
        .with_html(&html);

        let _email = self
            .resend
            .emails
            .send(email)
            .await
            .map_err(|_| UsecaseError::InternalServerError)?;

        Ok(())
    }
}
