use async_trait::async_trait;
use chrono::Duration;
use uuid::Uuid;

use crate::usecase::{error::Result, port::persistence::dto::ByteArray};

pub const CHALLENGE_VALID_DURATION_IN_MINUTE: i64 = 10;

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ChallengeRepository {
    async fn create(&mut self, challenge: &ByteArray) -> Result<Uuid>;

    async fn delete(&mut self, duration: Duration) -> Result<()>;
}

#[async_trait]
impl<T: ChallengeRepository + Send> ChallengeRepository for &mut T {
    async fn create(&mut self, challenge: &ByteArray) -> Result<Uuid> {
        T::create(&mut **self, challenge).await
    }

    async fn delete(&mut self, duration: Duration) -> Result<()> {
        T::delete(&mut **self, duration).await
    }
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait TransactionalChallengeRepository {
    async fn consume(&mut self, challenge_id: Uuid) -> Result<ByteArray>;
}

#[async_trait]
impl<T: TransactionalChallengeRepository + Send> TransactionalChallengeRepository for &mut T {
    async fn consume(&mut self, challenge_id: Uuid) -> Result<ByteArray> {
        T::consume(&mut **self, challenge_id).await
    }
}
