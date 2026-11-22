use async_trait::async_trait;

use crate::{
    usecase::{
        error::Result,
        port::{
            persistence::authentication::webauthn_request_repository::WebAuthnRequestToken,
            service::mail_service::MailServiceInterface,
        },
    },
    utility::base64::base64encode,
};

#[derive(Clone)]
pub struct StdoutMailService {
    base_url: String,
}

impl StdoutMailService {
    pub fn new(base_url: String) -> Self {
        Self { base_url }
    }
}

#[async_trait]
impl MailServiceInterface for StdoutMailService {
    async fn send_signup_mail(&self, to: String, token: &WebAuthnRequestToken) -> Result<()> {
        let token_str = base64encode(token.clone());
        let signup_url = format!("{}/auth/signup/form?token={}", self.base_url, token_str);

        println!("");
        println!("StdoutMailService::send_signup_mail is called.");
        println!("to: {to}");
        println!("signup_url: {signup_url}");
        println!("");

        Ok(())
    }

    async fn send_login_guide(&self, to: String) -> Result<()> {
        let login_url = format!("{}/vault", self.base_url);

        println!("");
        println!("StdoutMailService::send_login_guide is called.");
        println!("to: {to}");
        println!("login_url: {login_url}");
        println!("");

        Ok(())
    }
}
