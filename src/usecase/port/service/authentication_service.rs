use async_trait::async_trait;
use uuid::Uuid;
use webauthn_rs::prelude::RequestChallengeResponse;

use crate::usecase::{
    error::Result,
    port::persistence::authentication::{
        user_repository::UserIdentifierOption, user_session_repository::UserSessionToken,
        webauthn_request_repository::WebAuthnRequestToken,
    },
    service::dto::{
        user_session::SessionInfo,
        webauthn_request::{
            AuthenticatePasskeyRegistrationRequest, AuthenticatePasskeyRegistrationResponse,
            FinishAuthenticationRequest, FinishPasskeyRegistrationRequest, FinishSignupRequest,
            StartPasskeyRegistrationResponse, VerifyEmailRequest, VerifyEmailResponse,
        },
    },
};

#[mockall::automock]
#[async_trait]
pub trait AuthenticationServiceInterface {
    async fn is_user_identifier_available(
        &mut self,
        user_info: UserIdentifierOption,
    ) -> Result<bool>;

    async fn start_signup(&mut self, email: String) -> Result<()>;

    async fn get_signup_email(&mut self, token: WebAuthnRequestToken) -> Result<String>;

    async fn verify_email(&mut self, req: VerifyEmailRequest) -> Result<VerifyEmailResponse>;

    async fn finish_signup(&mut self, req: FinishSignupRequest) -> Result<UserSessionToken>;

    async fn start_authentication(
        &mut self,
    ) -> Result<(WebAuthnRequestToken, RequestChallengeResponse)>;

    async fn finish_authentication(
        &mut self,
        req: FinishAuthenticationRequest,
    ) -> Result<UserSessionToken>;

    async fn get_session_info(&mut self, session_token: UserSessionToken) -> Result<SessionInfo>;

    async fn revoke_session(&mut self, session_token: UserSessionToken) -> Result<()>;

    async fn start_passkey_registration(
        &mut self,
        user_id: Uuid,
    ) -> Result<(WebAuthnRequestToken, StartPasskeyRegistrationResponse)>;

    async fn authenticate_passkey_registration(
        &mut self,
        req: AuthenticatePasskeyRegistrationRequest,
    ) -> Result<AuthenticatePasskeyRegistrationResponse>;

    async fn finish_passkey_registration(
        &mut self,
        req: FinishPasskeyRegistrationRequest,
    ) -> Result<UserSessionToken>;
}
