use uuid::Uuid;

#[derive(Debug, toasty::Model)]
#[table = "s3_deletion_tasks"]
#[unique(bucket, object_key)]
pub struct S3DeletionTasksRecord {
    #[key]
    #[auto]
    pub id: Uuid,
    pub bucket: String,
    pub object_key: String,
    pub payload_size: u64,
    pub owner_user_id: Uuid,
    #[auto]
    pub created_at: jiff::Timestamp,
}
