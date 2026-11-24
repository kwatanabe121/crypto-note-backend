use std::ops::Sub;

use async_trait::async_trait;
use chrono::{Duration, Utc};
use toasty::{Executor, Transaction};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::chrono_to_jiff, vault::challenge::ChallengesRecord,
    },
    usecase::{
        error::{DbError, Result, UsecaseError},
        port::persistence::{
            dto::ByteArray,
            vault::challenge_repository::{
                CHALLENGE_VALID_DURATION_IN_MINUTE, ChallengeRepository,
                TransactionalChallengeRepository,
            },
        },
    },
};

pub struct ToastyChallengeRepository<'a, E: Executor> {
    executor: &'a mut E,
}

impl<'a, E: Executor> ToastyChallengeRepository<'a, E> {
    pub fn new(executor: &'a mut E) -> Self {
        Self { executor }
    }
}

#[async_trait]
impl<'a, E: Executor> ChallengeRepository for ToastyChallengeRepository<'a, E> {
    async fn create(&mut self, challenge: &ByteArray) -> Result<Uuid> {
        let expires_at = Utc::now() + Duration::minutes(CHALLENGE_VALID_DURATION_IN_MINUTE);
        let challenge_record = toasty::create!(ChallengesRecord {
            challenge,
            expires_at: chrono_to_jiff(&expires_at)
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(challenge_record.id)
    }

    async fn delete(&mut self, duration: Duration) -> Result<()> {
        let boundary = Utc::now().sub(duration);
        ChallengesRecord::filter(
            ChallengesRecord::fields()
                .created_at()
                .lt(chrono_to_jiff(&boundary)),
        )
        .delete()
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(())
    }
}

#[async_trait]
impl<'a, 'tx> TransactionalChallengeRepository for ToastyChallengeRepository<'a, Transaction<'tx>> {
    async fn consume(&mut self, challenge_id: Uuid) -> Result<ByteArray> {
        self.lock_challenge(challenge_id).await?;
        let challenge_record = ChallengesRecord::filter_by_id(challenge_id)
            .filter(ChallengesRecord::fields().revoked_at().is_none())
            .filter(
                ChallengesRecord::fields()
                    .expires_at()
                    .gt(chrono_to_jiff(&Utc::now())),
            )
            .first()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        let Some(mut challenge_record) = challenge_record else {
            return Err(UsecaseError::Db(DbError::RecordNotFound));
        };

        // 廃止
        challenge_record
            .update()
            .revoked_at(chrono_to_jiff(&Utc::now()))
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(challenge_record.challenge)
    }
}

impl<'a, 'tx> ToastyChallengeRepository<'a, Transaction<'tx>> {
    async fn lock_challenge(&mut self, challenge_id: Uuid) -> Result<()> {
        let rows = toasty::sql::query("SELECT id FROM \"challenges\" WHERE id = $1 FOR UPDATE")
            .bind(challenge_id)
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        if rows.len() == 0 {
            return Err(UsecaseError::Db(DbError::RecordNotFound));
        }

        Ok(())
    }
}
