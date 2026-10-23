use uuid::Uuid;

#[derive(Debug, toasty::Model)]
#[table = "s3_upload_tasks"]
#[unique(bucket, object_key)]
pub struct S3UploadTasksRecord {
    #[key]
    #[auto]
    pub id: Uuid,
    pub bucket: String,
    pub object_key: String,
    #[auto]
    pub created_at: jiff::Timestamp,
}
