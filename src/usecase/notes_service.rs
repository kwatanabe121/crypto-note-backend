use std::sync::Arc;

use async_trait::async_trait;

use crate::usecase::{
    dto::notes::{CreateNoteInput, Note, NoteId, UpdateNoteInput},
    error::Result,
    repository_interface::NotesRepositoryInterface,
};

/// note関連のサービスクラスインターフェース
#[async_trait]
pub trait NotesUsecase {
    async fn get_from_id(&self, id: NoteId) -> Result<Note>;
    async fn create(&self, input: CreateNoteInput) -> Result<Note>;
    async fn update(&self, input: UpdateNoteInput) -> Result<Note>;
    async fn delete(&self, id: NoteId) -> Result<()>;
}

/// notesサービスクラス実装
#[derive(Clone)]
pub struct NotesService<T: NotesRepositoryInterface> {
    notes_repository: Arc<T>,
}

impl<T: NotesRepositoryInterface> NotesService<T> {
    pub fn new(notes_repository: Arc<T>) -> Self {
        Self { notes_repository }
    }
}

#[async_trait]
impl<T: NotesRepositoryInterface + Sync + Send> NotesUsecase for NotesService<T> {
    async fn get_from_id(&self, id: NoteId) -> Result<Note> {
        self.notes_repository.get_from_id_after_auth(id).await
    }

    async fn create(&self, input: CreateNoteInput) -> Result<Note> {
        self.notes_repository.create(input).await
    }

    async fn update(&self, input: UpdateNoteInput) -> Result<Note> {
        self.notes_repository.update_after_auth(input).await
    }

    async fn delete(&self, id: NoteId) -> Result<()> {
        self.notes_repository.delete_after_auth(id).await
    }
}
