use async_trait::async_trait;
use aws_sdk_s3::primitives::ByteStream;

use crate::usecase::error::{Result, UsecaseError};

#[mockall::automock]
#[async_trait]
pub trait S3ClientServiceInterface {
    async fn put(&mut self, bucket: &str, key: &str, payload: ByteStream) -> Result<()>;

    async fn get(&mut self, bucket: &str, key: &str) -> Result<ByteStream>;

    async fn delete(&mut self, bucket: &str, key: &str) -> Result<()>;
}

#[derive(Clone)]
pub struct S3ClientService {
    client: aws_sdk_s3::Client,
}

impl S3ClientService {
    pub fn new(client: aws_sdk_s3::Client) -> Self {
        Self { client }
    }
}

#[async_trait]
impl S3ClientServiceInterface for S3ClientService {
    async fn put(&mut self, bucket: &str, key: &str, payload: ByteStream) -> Result<()> {
        self.client
            .put_object()
            .bucket(bucket)
            .key(key)
            .body(payload)
            .send()
            .await
            .map_err(|_| UsecaseError::InternalServerError)?;
        Ok(())
    }

    async fn get(&mut self, bucket: &str, key: &str) -> Result<ByteStream> {
        let res = self
            .client
            .get_object()
            .bucket(bucket)
            .key(key)
            .send()
            .await
            .map_err(|_| UsecaseError::InternalServerError)?;

        Ok(res.body)
    }

    async fn delete(&mut self, bucket: &str, key: &str) -> Result<()> {
        self.client
            .delete_object()
            .bucket(bucket)
            .key(key)
            .send()
            .await
            .map_err(|_| UsecaseError::InternalServerError)?;

        Ok(())
    }
}
