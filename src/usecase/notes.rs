use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::dto::notes::{CreateNoteInput, UpdateNoteInput};

/// noteのIDの型
type NoteId = Uuid;

/// notesテーブルのリポジトリインターフェース
#[async_trait]
pub trait NotesRepositoryInterface {
    async fn get_note_from_id(&self, id: NoteId);
    async fn create_note(&self, input: CreateNoteInput);
    async fn update_note(&self, input: UpdateNoteInput);
    async fn delete_note(&self, id: NoteId);
}

/// note関連のサービスクラスインターフェース
#[async_trait]
pub trait NotesServiceInterface {
    async fn get_note_from_id(&self, id: NoteId);
    async fn create_note(&self, input: CreateNoteInput);
    async fn update_note(&self, input: UpdateNoteInput);
    async fn delete_note(&self, id: NoteId);
}
