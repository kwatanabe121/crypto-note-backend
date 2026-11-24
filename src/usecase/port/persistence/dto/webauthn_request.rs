use uuid::Uuid;

use crate::usecase::{
    port::persistence::{
        authentication::webauthn_request_repository::WebAuthnRequestToken, dto::AppDateTime,
    },
    segments::webauthn_request::WebAuthnRequestKindAndStatus,
};

#[derive(Debug, PartialEq)]
pub struct WebAuthnRequest {
    pub id: Uuid,
    pub token: WebAuthnRequestToken,
    pub kind_and_status: WebAuthnRequestKindAndStatus,
    pub state: Vec<u8>,
    pub expires_at: AppDateTime,
    pub created_at: AppDateTime,
    pub updated_at: AppDateTime,
}
