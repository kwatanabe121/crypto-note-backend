use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{error::Result, service::dto::user_session::SessionInfo};

///  ユーザセッショントークンの型
pub type UserSessionToken = Vec<u8>;

/// ユーザセッションは32バイト
pub const USER_SESSION_TOKEN_SIZE_IN_BYTE: usize = 32;

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait UserSessionRepository {
    async fn issue_session(
        &mut self,
        passkey_id: Uuid,
        valid_duration: chrono::Duration,
    ) -> Result<UserSessionToken>;

    async fn confirm_session(&mut self, token: UserSessionToken) -> Result<SessionInfo>;

    async fn revoke_session(&mut self, token: UserSessionToken) -> Result<()>;
}

#[async_trait]
impl<T: UserSessionRepository + Send> UserSessionRepository for &mut T {
    async fn issue_session(
        &mut self,
        passkey_id: Uuid,
        valid_duration: chrono::Duration,
    ) -> Result<UserSessionToken> {
        <T as UserSessionRepository>::issue_session(&mut **self, passkey_id, valid_duration).await
    }

    async fn confirm_session(&mut self, token: UserSessionToken) -> Result<SessionInfo> {
        <T as UserSessionRepository>::confirm_session(&mut **self, token).await
    }

    async fn revoke_session(&mut self, token: UserSessionToken) -> Result<()> {
        <T as UserSessionRepository>::revoke_session(&mut **self, token).await
    }
}
