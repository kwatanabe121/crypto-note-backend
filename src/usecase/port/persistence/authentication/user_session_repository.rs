use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::error::Result;

///  ユーザセッショントークンの型
pub type UserSessionToken = Vec<u8>;

/// ユーザセッションは32バイト
pub const USER_SESSION_TOKEN_SIZE_IN_BYTE: usize = 32;

#[async_trait]
pub trait UserSessionRepository {
    async fn issue_session(
        &mut self,
        passkey_id: Uuid,
        valid_duration: chrono::Duration,
    ) -> Result<UserSessionToken>;

    async fn confirm_session(&mut self, token: UserSessionToken) -> Result<()>;

    async fn revoke_session(&mut self, token: UserSessionToken) -> Result<()>;
}
