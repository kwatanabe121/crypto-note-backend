use async_trait::async_trait;

use crate::usecase::{
    dto::notes::{CreateNoteInput, Note, NoteId, UpdateNoteInput},
    error::Result,
};

#[async_trait]
pub trait NotesRepositoryInterface {
    async fn find_note_from_id(&mut self, id: NoteId) -> Result<Note>;
    async fn save_note(&mut self, input: CreateNoteInput) -> Result<Note>;
    async fn update_note(&mut self, input: UpdateNoteInput) -> Result<Note>;
    async fn delete_note(&mut self, id: NoteId) -> Result<()>;
}
