use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct S3UploadTask {
    pub id: Uuid,
    pub bucket: String,
    pub object_key: String,
}

#[derive(Debug, Clone)]
pub struct S3DeletionTask {
    pub id: Uuid,
    pub bucket: String,
    pub object_key: String,
}
