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

#[cfg(test)]
mod tests {
    use std::env;

    use diesel::{
        ExpressionMethods, RunQueryDsl,
        r2d2::{ConnectionManager, Pool},
    };
    use uuid::Uuid;

    use super::*;
    use crate::{
        schema,
        usecase::{
            dto::notes::{CreateNoteInput, UpdateNoteInput},
            error::{NotesServiceError, UsecaseError},
            repository_interface::NotesRepositoryInterface,
        },
    };

    fn build_pool() -> DbConnPool {
        dotenvy::dotenv().ok();
        let database_url = env::var("TEST_DATABASE_URL")
            .or_else(|_| env::var("DATABASE_URL"))
            .expect("TEST_DATABASE_URL or DATABASE_URL must be set");
        let manager = ConnectionManager::<DbConnection>::new(database_url);

        Pool::builder()
            .max_size(1)
            .build(manager)
            .expect("failed to create test database pool")
    }

    fn create_test_user(pool: &DbConnPool) -> Uuid {
        let mut conn = pool.get().expect("failed to get test database connection");
        let email = format!("notes-repository-test-{}@example.com", Uuid::new_v4());

        diesel::insert_into(schema::users::table)
            .values(schema::users::email.eq(email))
            .returning(schema::users::id)
            .get_result(&mut conn)
            .expect("failed to create test user")
    }

    fn delete_test_user(pool: &DbConnPool, user_id: Uuid) {
        let mut conn = pool.get().expect("failed to get test database connection");
        diesel::delete(schema::users::table.filter(schema::users::id.eq(user_id)))
            .execute(&mut conn)
            .expect("failed to delete test user");
    }

    fn assert_note_not_found(result: Result<impl Sized>) {
        match result {
            Err(UsecaseError::Notes(NotesServiceError::NoteNotFound)) => {}
            _ => panic!("expected NoteNotFound"),
        }
    }

    #[test]
    fn create_and_get_from_id_return_note() {
        let runtime = tokio::runtime::Runtime::new().expect("failed to create tokio runtime");
        runtime.block_on(async {
            let pool = build_pool();
            let user_id = create_test_user(&pool);
            let repository = NotesRepository::new(pool.clone());

            let created = repository
                .create(CreateNoteInput {
                    user_id,
                    body: b"encrypted note body".to_vec(),
                    encryption_version: 1,
                })
                .await
                .expect("failed to create note");

            let found = repository
                .get_from_id(created.id)
                .await
                .expect("failed to get note");

            assert_eq!(found.id, created.id);
            assert_eq!(found.user_id, user_id);
            assert_eq!(found.body, b"encrypted note body");
            assert_eq!(found.encryption_version, 1);

            delete_test_user(&pool, user_id);
        });
    }

    #[test]
    fn update_changes_note_fields() {
        let runtime = tokio::runtime::Runtime::new().expect("failed to create tokio runtime");
        runtime.block_on(async {
            let pool = build_pool();
            let user_id = create_test_user(&pool);
            let repository = NotesRepository::new(pool.clone());

            let created = repository
                .create(CreateNoteInput {
                    user_id,
                    body: b"before".to_vec(),
                    encryption_version: 1,
                })
                .await
                .expect("failed to create note");

            let updated = repository
                .update(UpdateNoteInput {
                    id: created.id,
                    body: Some(b"after".to_vec()),
                    encryption_version: Some(2),
                })
                .await
                .expect("failed to update note");

            assert_eq!(updated.id, created.id);
            assert_eq!(updated.user_id, user_id);
            assert_eq!(updated.body, b"after");
            assert_eq!(updated.encryption_version, 2);
            assert!(updated.updated_at >= created.updated_at);

            delete_test_user(&pool, user_id);
        });
    }

    #[test]
    fn delete_removes_note() {
        let runtime = tokio::runtime::Runtime::new().expect("failed to create tokio runtime");
        runtime.block_on(async {
            let pool = build_pool();
            let user_id = create_test_user(&pool);
            let repository = NotesRepository::new(pool.clone());

            let created = repository
                .create(CreateNoteInput {
                    user_id,
                    body: b"to delete".to_vec(),
                    encryption_version: 1,
                })
                .await
                .expect("failed to create note");

            repository
                .delete(created.id)
                .await
                .expect("failed to delete note");

            assert_note_not_found(repository.get_from_id(created.id).await);

            delete_test_user(&pool, user_id);
        });
    }

    #[test]
    fn missing_note_operations_return_not_found() {
        let runtime = tokio::runtime::Runtime::new().expect("failed to create tokio runtime");
        runtime.block_on(async {
            let pool = build_pool();
            let repository = NotesRepository::new(pool);
            let missing_id = Uuid::new_v4();

            assert_note_not_found(repository.get_from_id(missing_id).await);
            assert_note_not_found(
                repository
                    .update(UpdateNoteInput {
                        id: missing_id,
                        body: Some(b"missing".to_vec()),
                        encryption_version: Some(9),
                    })
                    .await,
            );
            assert_note_not_found(repository.delete(missing_id).await);
        });
    }
}
