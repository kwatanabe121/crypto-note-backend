use async_trait::async_trait;
use chrono::Utc;
use toasty::Executor;

use crate::{
    infrastructure::persistence::toasty::model::authentication::{
        chrono_to_jiff, jiff_to_chrono, webauthn_requests::WebAuthnRequestsRecord,
    },
    usecase::{
        error::{DbError, RequestSessionError, Result, UsecaseError},
        port::persistence::{
            authentication::webauthn_request_repository::{
                WebAuthnRequestRepository, WebAuthnRequestToken,
            },
            dto::{ByteArray, webauthn_request::WebAuthnRequest},
        },
        segments::webauthn_request::WebAuthnRequestKindAndStatus,
    },
    utility::rand::hash,
};

pub struct ToastyWebAuthnRequestRepository<'tx, E: Executor> {
    executor: &'tx mut E,
}

impl<'tx, E: Executor> ToastyWebAuthnRequestRepository<'tx, E> {
    pub fn new(executor: &'tx mut E) -> Self {
        Self { executor }
    }
}

#[async_trait]
impl<'tx, E: Executor> WebAuthnRequestRepository for ToastyWebAuthnRequestRepository<'tx, E> {
    async fn create_request(
        &mut self,
        token: WebAuthnRequestToken,
        kind_status: WebAuthnRequestKindAndStatus,
        state: ByteArray,
        valid_duration: chrono::Duration,
    ) -> Result<()> {
        let token_hash = hash(&token).to_vec();
        let (kind, status) = kind_status.to_string();
        let expires_at = chrono_to_jiff(&(Utc::now() + valid_duration));

        toasty::create!(WebAuthnRequestsRecord {
            token_hash,
            kind,
            status,
            state,
            expires_at
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(())
    }

    async fn get_by_token(&mut self, token: WebAuthnRequestToken) -> Result<WebAuthnRequest> {
        let token_hash = hash(&token).to_vec();
        let webauthn_request = WebAuthnRequestsRecord::get_by_token_hash(self.executor, token_hash)
            .await
            .map_err(|_| UsecaseError::Db(DbError::RecordNotFound))?;

        let WebAuthnRequestsRecord {
            id,
            kind,
            status,
            state,
            expires_at,
            created_at,
            updated_at,
            ..
        } = webauthn_request;

        let expires_at = jiff_to_chrono(&expires_at);
        let created_at = jiff_to_chrono(&created_at);
        let updated_at = jiff_to_chrono(&updated_at);
        let kind_and_status = WebAuthnRequestKindAndStatus::from(kind, status)?;

        Ok(WebAuthnRequest {
            id,
            token,
            kind_and_status,
            state,
            expires_at,
            created_at,
            updated_at,
        })
    }

    async fn get_valid_request_by_token(
        &mut self,
        token: WebAuthnRequestToken,
    ) -> Result<WebAuthnRequest> {
        let request = self.get_by_token(token).await?;

        // 期限切れチェック
        if request.expires_at <= Utc::now() {
            return Err(UsecaseError::RequestSession(RequestSessionError::Expired));
        }

        Ok(request)
    }

    async fn update_request(
        &mut self,
        token: WebAuthnRequestToken,
        kind_and_status: Option<WebAuthnRequestKindAndStatus>,
        state: Option<ByteArray>,
    ) -> Result<()> {
        let token_hash = hash(&token).to_vec();
        let mut webauthn_request =
            WebAuthnRequestsRecord::get_by_token_hash(self.executor, token_hash)
                .await
                .map_err(|_| UsecaseError::Db(DbError::RecordNotFound))?;

        let current_kind = webauthn_request.kind.clone();
        let current_status = webauthn_request.status.clone();

        let mut update = webauthn_request.update();
        if let Some(kind_and_status) = kind_and_status {
            let (kind, status) = kind_and_status.to_string();
            if kind != current_kind {
                update.set_kind(kind);
            }
            if status != current_status {
                update.set_status(status);
            }
        }
        if let Some(state) = state {
            update.set_state(state);
        }

        update
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(())
    }
}
