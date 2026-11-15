use async_trait::async_trait;
use resend_rs::{Resend, types::CreateEmailBaseOptions};

use crate::{
    usecase::{
        error::{Result, UsecaseError},
        port::{
            persistence::authentication::webauthn_request_repository::WebAuthnRequestToken,
            service::mail_service::MailServiceInterface,
        },
    },
    utility::base64::base64encode,
};

#[derive(Clone)]
pub struct ResendMailService {
    base_url: String,
    mail_address: String,
    resend: Resend,
}

impl ResendMailService {
    pub fn new(base_url: String, mail_address: String, resend: Resend) -> Result<Self> {
        Ok(Self {
            base_url,
            mail_address,
            resend,
        })
    }

    pub async fn send_test_mail(&self, to: String) -> Result<()> {
        let html = String::from("<p>minobox server restarted</p>");

        let email = CreateEmailBaseOptions::new(
            self.mail_address.clone(),
            vec![to],
            "minobox server restarted",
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

#[async_trait]
impl MailServiceInterface for ResendMailService {
    async fn send_signup_mail(&self, to: String, token: &WebAuthnRequestToken) -> Result<()> {
        let token_str = base64encode(token.clone());
        let signup_url = format!("{}/auth/signup/form?token={}", self.base_url, token_str);
        let html = format!(
            "<p>minoboxに招待されました。</p><p>minoboxにサインアップするには以下のリンクからパスキーを作成してください。</p><p>リンクの有効期限は1週間です。</p><a href=\"{}\">{}</a>",
            signup_url, signup_url
        );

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

    async fn send_login_guide(&self, to: String) -> Result<()> {
        let login_url = format!("{}/login", self.base_url);
        let html = format!("<a href={}>ログイン</a>", login_url);

        let email =
            CreateEmailBaseOptions::new(self.mail_address.clone(), vec![to], "minoboxにログイン")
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
