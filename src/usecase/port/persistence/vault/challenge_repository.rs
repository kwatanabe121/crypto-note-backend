use async_trait::async_trait;
use chrono::Duration;
use uuid::Uuid;

use crate::usecase::{error::Result, port::persistence::dto::ByteArray};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ChallengeRepository {
    async fn create(&mut self, challenge: &ByteArray) -> Result<Uuid>;

    async fn get(&mut self, challenge_id: Uuid) -> Result<ByteArray>;

    async fn delete(&mut self, duration: Duration) -> Result<()>;
}

#[async_trait]
impl<T: ChallengeRepository + Send> ChallengeRepository for &mut T {
    async fn create(&mut self, challenge: &ByteArray) -> Result<Uuid> {
        T::create(&mut **self, challenge).await
    }

    async fn get(&mut self, challenge_id: Uuid) -> Result<ByteArray> {
        T::get(&mut **self, challenge_id).await
    }

    async fn delete(&mut self, duration: Duration) -> Result<()> {
        T::delete(&mut **self, duration).await
    }
}
