use async_trait::async_trait;

use crate::usecase::error::Result;

#[async_trait]
pub trait CleanupServiceInterface {
    async fn cleanup(&mut self) -> Result<()>;
}
