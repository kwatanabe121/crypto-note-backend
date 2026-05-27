use async_trait::async_trait;
use diesel::{
    ExpressionMethods, HasQuery, RunQueryDsl, dsl::sql, query_dsl::methods::FilterDsl,
    r2d2::ConnectionManager,
};
use r2d2::PooledConnection;

use crate::{
    infrastructure::{
        DbConnPool, DbConnection,
        model::note::{NewNotesRecord, NotesRecord, UpdateNotesRecord},
    },
    schema,
    usecase::{
        dto::notes::{CreateNoteInput, Note, NoteId, UpdateNoteInput},
        error::{DbError, NotesServiceError, Result, UsecaseError},
        repository_interface::NotesRepositoryInterface,
    },
};

#[derive(Clone)]
pub struct NotesRepository {
    pool: DbConnPool,
}

impl NotesRepository {
    pub fn new(pool: DbConnPool) -> Self {
        Self { pool }
    }
    fn get_conn(&self) -> Result<PooledConnection<ConnectionManager<DbConnection>>> {
        self.pool.get().map_err(|e| {
            tracing::error!(error = %e);
            UsecaseError::Db(DbError::ConnectionFailed)
        })
    }
}

#[async_trait]
impl NotesRepositoryInterface for NotesRepository {
    async fn get_from_id(&self, id: NoteId) -> Result<Note> {
        let mut conn = self.get_conn()?;

        let note = NotesRecord::query()
            .filter(schema::notes::id.eq(id))
            .first(&mut conn)
            .map_err(|e| match e {
                diesel::result::Error::NotFound => {
                    UsecaseError::Notes(NotesServiceError::NoteNotFound)
                }
                _ => {
                    tracing::error!(error = %e);
                    UsecaseError::Db(DbError::QueryFailed)
                }
            })?;

        Ok(note.into())
    }

    async fn create(&self, input: CreateNoteInput) -> Result<Note> {
        let mut conn = self.get_conn()?;

        let new_record = NewNotesRecord {
            user_id: input.user_id,
            body: input.body,
            encryption_version: input.encryption_version,
        };
        let note = diesel::insert_into(schema::notes::dsl::notes)
            .values(new_record)
            .get_result::<NotesRecord>(&mut conn)
            .map_err(|e| {
                tracing::error!(error = %e);
                UsecaseError::Db(DbError::QueryFailed)
            })?;

        Ok(note.into())
    }

    async fn update(&self, input: UpdateNoteInput) -> Result<Note> {
        let mut conn = self.get_conn()?;

        let update_record = UpdateNotesRecord {
            id: input.id,
            body: input.body,
            encryption_version: input.encryption_version,
        };
        let note = diesel::update(&update_record)
            .set((&update_record, schema::notes::updated_at.eq(sql("DEFAULT"))))
            .get_result::<NotesRecord>(&mut conn)
            .map_err(|e| match e {
                diesel::result::Error::NotFound => {
                    UsecaseError::Notes(NotesServiceError::NoteNotFound)
                }
                _ => {
                    tracing::error!(error = %e);
                    UsecaseError::Db(DbError::QueryFailed)
                }
            })?;

        Ok(note.into())
    }

    async fn delete(&self, id: NoteId) -> Result<()> {
        let mut conn = self.get_conn()?;

        let num = diesel::delete(schema::notes::table.filter(schema::notes::id.eq(id)))
            .execute(&mut conn)
            .map_err(|e| {
                tracing::error!(error = %e);
                UsecaseError::Db(DbError::QueryFailed)
            })?;

        match num {
            1 => Ok(()),
            0 => Err(UsecaseError::Notes(NotesServiceError::NoteNotFound)),
            _ => {
                tracing::error!(deleted_count = num, note_id = %id, "unexpected number of notes deleted");
                Err(UsecaseError::Db(DbError::QueryFailed))
            }
        }
    }
}
