use async_trait::async_trait;

use crate::usecase::{
    dto::notes::{CreateNoteInput, Note, NoteId, UpdateNoteInput},
    error::Result,
};

/// notesテーブルのリポジトリインターフェース
#[async_trait]
pub trait NotesRepositoryInterface {
    async fn get_from_id_after_auth(&self, id: NoteId) -> Result<Note>;
    async fn create(&self, input: CreateNoteInput) -> Result<Note>;
    async fn update_after_auth(&self, input: UpdateNoteInput) -> Result<Note>;
    async fn delete_after_auth(&self, id: NoteId) -> Result<()>;
}
