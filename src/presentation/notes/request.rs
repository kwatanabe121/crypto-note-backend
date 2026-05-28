use serde::Deserialize;

#[derive(Deserialize)]
pub struct UpdateNoteMetadata {
    pub encryption_version: Option<i32>,
}
