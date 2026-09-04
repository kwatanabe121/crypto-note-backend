use async_trait::async_trait;
use toasty::Executor;

use crate::{
    infrastructure::persistence::toasty::{
        model::notes::NotesRecord, repositories::ToastyRepositories,
    },
    usecase::{
        dto::notes::{CreateNoteInput, Note, NoteId, UpdateNoteInput},
        error::{Result, UsecaseError},
        ports::notes_repository_interface::NotesRepositoryInterface,
    },
};

#[async_trait]
impl<E: Executor> NotesRepositoryInterface for ToastyRepositories<E> {
    async fn find_note_from_id(&mut self, id: NoteId) -> Result<Note> {
        NotesRecord::get_by_id(&mut self.executor, id)
            .await
            .map(Note::from)
            .map_err(UsecaseError::from)
    }

    async fn save_note(&mut self, input: CreateNoteInput) -> Result<Note> {
        toasty::create!(NotesRecord {
            user_id: input.user_id,
            body: input.body,
            encryption_version: input.encryption_version,
        })
        .exec(&mut self.executor)
        .await
        .map(Note::from)
        .map_err(UsecaseError::from)
    }

    async fn update_note(&mut self, input: UpdateNoteInput) -> Result<Note> {
        let mut update = NotesRecord::update_by_id(input.id);

        if let Some(body) = input.body {
            update.set_body(body);
        }

        if let Some(encryption_version) = input.encryption_version {
            update.set_encryption_version(encryption_version);
        }

        update.set_updated_at(jiff::Timestamp::now());

        update
            .exec(&mut self.executor)
            .await
            .map_err(UsecaseError::from)?;

        NotesRecord::get_by_id(&mut self.executor, input.id)
            .await
            .map(Note::from)
            .map_err(UsecaseError::from)
    }

    async fn delete_note(&mut self, id: NoteId) -> Result<()> {
        NotesRecord::delete_by_id(&mut self.executor, id)
            .await
            .map_err(UsecaseError::from)
    }
}
