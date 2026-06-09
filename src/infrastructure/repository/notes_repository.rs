use async_trait::async_trait;
use diesel::{
    Connection, ExpressionMethods, HasQuery, RunQueryDsl, dsl::sql, query_dsl::methods::FilterDsl,
};

use crate::{
    infrastructure::{
        DbConnPool, DbConnection,
        model::note::{NewNotesRecord, NotesRecord, UpdateNotesRecord},
        repository::get_conn_from_pool,
    },
    schema,
    usecase::{
        dto::notes::{CreateNoteInput, Note, NoteId, UpdateNoteInput},
        error::{DbError, NotesServiceError, Result, UsecaseError},
        repository_interface::NotesRepositoryInterface,
    },
};

impl From<diesel::result::Error> for UsecaseError {
    fn from(value: diesel::result::Error) -> Self {
        match value {
            diesel::result::Error::NotFound => UsecaseError::Notes(NotesServiceError::NoteNotFound),
            _ => {
                tracing::error!(error = %value);
                UsecaseError::Db(DbError::QueryFailed)
            }
        }
    }
}

fn get_from_id(conn: &mut DbConnection, id: NoteId) -> Result<Note> {
    NotesRecord::query()
        .filter(schema::notes::id.eq(id))
        .first(conn)
        .map(Note::from)
        .map_err(UsecaseError::from)
}

#[derive(Clone)]
pub struct NotesRepository {
    pool: DbConnPool,
}

impl NotesRepository {
    pub fn new(pool: DbConnPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl NotesRepositoryInterface for NotesRepository {
    async fn get_from_id_after_auth(&self, id: NoteId) -> Result<Note> {
        let pool = self.pool.clone();
        let note = tokio::task::spawn_blocking(move || {
            let mut conn = get_conn_from_pool(pool)?;

            conn.transaction(|conn| {
                let note = get_from_id(conn, id)?;

                // TODO: 権限チェック
                let current_user_id = note.user_id;
                if note.user_id != current_user_id {
                    return Err(UsecaseError::Notes(NotesServiceError::Unauthorized));
                }

                Ok(note)
            })
        })
        .await
        .map_err(|e| {
            tracing::error!(error = %e);
            UsecaseError::InternalServerError
        })??;

        Ok(note.into())
    }

    async fn create(&self, input: CreateNoteInput) -> Result<Note> {
        let pool = self.pool.clone();
        let note = tokio::task::spawn_blocking(move || {
            let mut conn = get_conn_from_pool(pool)?;

            let new_record = NewNotesRecord {
                user_id: input.user_id,
                body: input.body,
                encryption_version: input.encryption_version,
            };
            diesel::insert_into(schema::notes::dsl::notes)
                .values(new_record)
                .get_result::<NotesRecord>(&mut conn)
                .map_err(|e| {
                    tracing::error!(error = %e);
                    UsecaseError::Db(DbError::QueryFailed)
                })
        })
        .await
        .map_err(|e| {
            tracing::error!(error = %e);
            UsecaseError::InternalServerError
        })??;

        Ok(note.into())
    }

    async fn update_after_auth(&self, input: UpdateNoteInput) -> Result<Note> {
        let pool = self.pool.clone();
        let note = tokio::task::spawn_blocking(move || {
            let mut conn = get_conn_from_pool(pool)?;

            let update_record = UpdateNotesRecord {
                id: input.id,
                body: input.body,
                encryption_version: input.encryption_version,
            };

            conn.transaction(|conn| {
                let note = get_from_id(conn, input.id)?;

                // TODO: 権限チェック
                let current_user_id = note.user_id;
                if note.user_id != current_user_id {
                    return Err(UsecaseError::Notes(NotesServiceError::Unauthorized));
                }

                // 更新実行
                diesel::update(&update_record)
                    .set((&update_record, schema::notes::updated_at.eq(sql("DEFAULT"))))
                    .get_result::<NotesRecord>(conn)
                    .map_err(|e| match e {
                        diesel::result::Error::NotFound => {
                            UsecaseError::Notes(NotesServiceError::NoteNotFound)
                        }
                        _ => {
                            tracing::error!(error = %e);
                            UsecaseError::Db(DbError::QueryFailed)
                        }
                    })
            })
        })
        .await
        .map_err(|e| {
            tracing::error!(error = %e);
            UsecaseError::InternalServerError
        })??;

        Ok(note.into())
    }

    async fn delete_after_auth(&self, id: NoteId) -> Result<()> {
        let pool = self.pool.clone();
        let num = tokio::task::spawn_blocking(move || {
            let mut conn = get_conn_from_pool(pool)?;

            conn.transaction(|conn| {
                let note = get_from_id(conn, id)?;

                // TODO: 権限チェック
                let current_user_id = note.user_id;
                if note.user_id != current_user_id {
                    return Err(UsecaseError::Notes(NotesServiceError::Unauthorized));
                }

                // 削除実行
                diesel::delete(schema::notes::table.filter(schema::notes::id.eq(id)))
                    .execute(conn)
                    .map_err(|e| {
                        tracing::error!(error = %e);
                        UsecaseError::Db(DbError::QueryFailed)
                    })
            })
        })
        .await
        .map_err(|e| {
            tracing::error!(error = %e);
            UsecaseError::InternalServerError
        })??;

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
        infrastructure::DbConnection,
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
                .get_from_id_after_auth(created.id)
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
                .update_after_auth(UpdateNoteInput {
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
                .delete_after_auth(created.id)
                .await
                .expect("failed to delete note");

            assert_note_not_found(repository.get_from_id_after_auth(created.id).await);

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

            assert_note_not_found(repository.get_from_id_after_auth(missing_id).await);
            assert_note_not_found(
                repository
                    .update_after_auth(UpdateNoteInput {
                        id: missing_id,
                        body: Some(b"missing".to_vec()),
                        encryption_version: Some(9),
                    })
                    .await,
            );
            assert_note_not_found(repository.delete_after_auth(missing_id).await);
        });
    }
}
