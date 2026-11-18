use std::ops::Sub;

use async_trait::async_trait;
use chrono::{Duration, Utc};
use toasty::Executor;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::chrono_to_jiff, vault::challenge::ChallengesRecord,
    },
    usecase::{
        error::{DbError, Result, UsecaseError},
        port::persistence::{dto::ByteArray, vault::challenge_repository::ChallengeRepository},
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
        let challenge_record = toasty::create!(ChallengesRecord { challenge })
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(challenge_record.id)
    }

    async fn get(&mut self, challenge_id: Uuid) -> Result<ByteArray> {
        let challenge_record = ChallengesRecord::filter_by_id(challenge_id)
            .first()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        let Some(challenge_record) = challenge_record else {
            return Err(UsecaseError::Db(DbError::RecordNotFound));
        };

        Ok(challenge_record.challenge)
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
