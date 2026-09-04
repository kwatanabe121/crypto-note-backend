use async_trait::async_trait;

use crate::usecase::{
    dto::notes::{CreateNoteInput, Note, NoteId, UpdateNoteInput},
    error::Result,
    ports::{repositories_interface::RepositoriesInterface, transaction_runner::TransactionRunner},
};

/// note関連のサービスクラスインターフェース
#[async_trait]
pub trait NotesUsecase {
    async fn get_from_id(&mut self, id: NoteId) -> Result<Note>;
    async fn create(&mut self, input: CreateNoteInput) -> Result<Note>;
    async fn update(&mut self, input: UpdateNoteInput) -> Result<Note>;
    async fn delete(&mut self, id: NoteId) -> Result<()>;
}

/// notesサービスクラス実装
#[derive(Clone)]
pub struct NotesService<R: RepositoriesInterface, T: TransactionRunner> {
    repositories: R,
    transaction: T,
}

impl<R: RepositoriesInterface, T: TransactionRunner> NotesService<R, T> {
    pub fn new(repositories: R, transaction: T) -> Self {
        Self {
            repositories,
            transaction,
        }
    }
}

#[async_trait]
impl<R: RepositoriesInterface + Sync + Send, T: TransactionRunner + Sync + Send> NotesUsecase
    for NotesService<R, T>
{
    async fn get_from_id(&mut self, id: NoteId) -> Result<Note> {
        self.repositories.find_note_from_id(id).await
    }

    async fn create(&mut self, input: CreateNoteInput) -> Result<Note> {
        self.transaction.run(|tx| tx.save_note(input)).await
    }

    async fn update(&mut self, input: UpdateNoteInput) -> Result<Note> {
        self.transaction.run(|tx| tx.update_note(input)).await
    }

    async fn delete(&mut self, id: NoteId) -> Result<()> {
        self.transaction.run(|tx| tx.delete_note(id)).await
    }
}
