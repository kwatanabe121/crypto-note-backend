use async_trait::async_trait;
use chrono::Utc;
use toasty::Executor;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::authentication::{
        chrono_to_jiff, user_sessions::UserSessionsRecord,
    },
    usecase::{
        error::{DbError, Result, UsecaseError},
        port::persistence::authentication::user_session_repository::{
            USER_SESSION_TOKEN_SIZE_IN_BYTE, UserSessionRepository, UserSessionToken,
        },
    },
    utility::rand::{generate_random_bytes, hash},
};

pub struct ToastyUserSessionRepository<'tx, E: Executor> {
    executor: &'tx mut E,
}

impl<'tx, E: Executor> ToastyUserSessionRepository<'tx, E> {
    pub fn new(executor: &'tx mut E) -> Self {
        Self { executor }
    }
}

impl<'tx, E: Executor> ToastyUserSessionRepository<'tx, E> {
    async fn get_session(&mut self, token: UserSessionToken) -> Result<UserSessionsRecord> {
        // セッションの検索
        let token_hash = hash(&token).to_vec();
        let user_session = UserSessionsRecord::get_by_token_hash(self.executor, token_hash)
            .await
            .map_err(|_| UsecaseError::Db(DbError::RecordNotFound))?;

        // 削除済 or 期限切れならnot found
        if user_session.revoked_at.is_some() || user_session.expires_at <= jiff::Timestamp::now() {
            return Err(UsecaseError::Db(DbError::RecordNotFound));
        }

        Ok(user_session)
    }
}

#[async_trait]
impl<'tx, E: Executor> UserSessionRepository for ToastyUserSessionRepository<'tx, E> {
    async fn issue_session(
        &mut self,
        passkey_id: Uuid,
        valid_duration: chrono::Duration,
    ) -> Result<UserSessionToken> {
        // トークン発行
        let token = generate_random_bytes(USER_SESSION_TOKEN_SIZE_IN_BYTE)
            .map_err(|_| UsecaseError::InternalServerError)?;
        let token_hash = hash(&token).to_vec();

        // 有効期限
        let expires_at = Utc::now() + valid_duration;

        // 登録
        let _user_session = toasty::create!(UserSessionsRecord {
            passkey_id,
            token_hash,
            expires_at: chrono_to_jiff(&expires_at)
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(token)
    }

    async fn confirm_session(&mut self, token: UserSessionToken) -> Result<()> {
        self.get_session(token).await.map(|_| ())
    }

    async fn revoke_session(&mut self, token: UserSessionToken) -> Result<()> {
        let mut user_session = self.get_session(token).await?;

        // セッション削除
        let revoked_at = chrono_to_jiff(&Utc::now());
        let update = user_session.update().revoked_at(revoked_at);
        update
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(())
    }
}
