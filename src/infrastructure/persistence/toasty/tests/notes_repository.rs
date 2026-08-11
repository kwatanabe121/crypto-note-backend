use std::env;

use chrono::Utc;
use dotenvy::dotenv;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::{
        model::users::UsersRecord, repositories::ToastyRepositories,
    },
    usecase::{
        dto::notes::{CreateNoteInput, UpdateNoteInput},
        error::{DbError, UsecaseError},
        ports::notes_repository_interface::NotesRepositoryInterface,
    },
};

const TEST_USER_ID: Uuid = Uuid::from_u128(0);
const TEST_USER_EMAIL: &'static str = "test@test.com";

async fn init_db() -> toasty::Db {
    dotenv().ok();

    let url = env::var("TEST_DATABASE_URL").expect("failed to get TEST_DATABASE_URL from env");
    let mut db = toasty::Db::builder()
        .models(crate::models())
        .connect(&url)
        .await
        .expect("failed to connect db");
    db.push_schema().await.expect("failed to set up tables");
    seed_testdata(&mut db).await;

    db
}

async fn seed_testdata(db: &mut toasty::Db) {
    // test user
    toasty::create!(UsersRecord {
        id: TEST_USER_ID,
        email: TEST_USER_EMAIL
    })
    .exec(db)
    .await
    .expect("failed to seed users table");
}

#[test]
fn create_and_find_by_id_and_update_and_delete_note() {
    let runtime = tokio::runtime::Runtime::new().expect("failed to create tokio runtime");
    runtime.block_on(async {
        // init
        let db = init_db().await;
        let mut rep = ToastyRepositories::new(db.clone());

        // create
        let start_time = Utc::now();
        let body: Vec<u8> = b"create".into();
        let encryption_version = 0;
        let saved_note = rep
            .save_note(CreateNoteInput {
                user_id: TEST_USER_ID,
                body: body.clone(),
                encryption_version,
            })
            .await
            .expect("failed to save note");
        let id = saved_note.id;
        let end_time = Utc::now();

        assert_eq!(saved_note.user_id, TEST_USER_ID);
        assert_eq!(saved_note.body, body);
        assert_eq!(saved_note.encryption_version, encryption_version);
        assert!(saved_note.created_at >= start_time);
        assert!(saved_note.created_at <= end_time);
        assert!(saved_note.updated_at >= start_time);
        assert!(saved_note.updated_at <= end_time);

        // create2
        let saved_note_2 = rep
            .save_note(CreateNoteInput {
                user_id: TEST_USER_ID,
                body: b"create another note".into(),
                encryption_version: 255,
            })
            .await
            .expect("failed to save note");
        let id_2 = saved_note_2.id;

        // find by id
        let found_note = rep
            .find_note_from_id(id)
            .await
            .expect("failed to get note from id");

        assert_eq!(found_note, saved_note);

        // update1
        let start_time = Utc::now();
        let user_id = TEST_USER_ID;
        let body: Vec<u8> = b"update1".into();
        let encryption_version = 1;
        let updated_note = rep
            .update_note(UpdateNoteInput {
                id,
                body: Some(body.clone()),
                encryption_version: Some(encryption_version),
            })
            .await
            .expect("failed to update note");
        let end_time = Utc::now();

        assert_eq!(updated_note.id, id);
        assert_eq!(updated_note.user_id, user_id);
        assert_eq!(updated_note.body, body);
        assert_eq!(updated_note.encryption_version, encryption_version);
        assert_eq!(updated_note.created_at, saved_note.created_at);
        assert!(updated_note.updated_at >= start_time);
        assert!(updated_note.updated_at <= end_time);

        let found_note_2 = rep
            .find_note_from_id(id_2)
            .await
            .expect("failed to find note from id");

        assert_eq!(found_note_2, saved_note_2);

        // update2
        let start_time = Utc::now();
        let encryption_version = 10;
        let updated_note = rep
            .update_note(UpdateNoteInput {
                id,
                body: None,
                encryption_version: Some(encryption_version),
            })
            .await
            .expect("failed to update note");
        let end_time = Utc::now();

        assert_eq!(updated_note.id, id);
        assert_eq!(updated_note.user_id, user_id);
        assert_eq!(updated_note.body, body);
        assert_eq!(updated_note.encryption_version, encryption_version);
        assert_eq!(updated_note.created_at, saved_note.created_at);
        assert!(updated_note.updated_at >= start_time);
        assert!(updated_note.updated_at <= end_time);

        let found_note_2 = rep
            .find_note_from_id(id_2)
            .await
            .expect("failed to find note from id");

        assert_eq!(found_note_2, saved_note_2);

        // update3
        let start_time = Utc::now();
        let body: Vec<u8> = b"update3".into();
        let updated_note = rep
            .update_note(UpdateNoteInput {
                id,
                body: Some(body.clone()),
                encryption_version: None,
            })
            .await
            .expect("failed to update note");
        let end_time = Utc::now();

        assert_eq!(updated_note.id, id);
        assert_eq!(updated_note.user_id, user_id);
        assert_eq!(updated_note.body, body);
        assert_eq!(updated_note.encryption_version, encryption_version);
        assert_eq!(updated_note.created_at, saved_note.created_at);
        assert!(updated_note.updated_at >= start_time);
        assert!(updated_note.updated_at <= end_time);

        let found_note_2 = rep
            .find_note_from_id(id_2)
            .await
            .expect("failed to find note from id");

        assert_eq!(found_note_2, saved_note_2);

        // delete
        rep.delete_note(id).await.expect("failed to delete note");
        let err = rep.find_note_from_id(id).await;

        assert_eq!(err, Err(UsecaseError::Db(DbError::QueryFailed)));

        let found_note_2 = rep
            .find_note_from_id(id_2)
            .await
            .expect("failed to find a note from id");

        assert_eq!(found_note_2, saved_note_2);
    });
}

#[test]
fn update_changes_note_field() {
    let runtime = tokio::runtime::Runtime::new().expect("failed to create tokio runtime");
    runtime.block_on(async {
        // init
        let db = init_db().await;
        let mut rep = ToastyRepositories::new(db.clone());

        // create
        let user_id = TEST_USER_ID;
        let body: Vec<u8> = b"create".into();
        let encryption_version = 0;
        let saved_note = rep
            .save_note(CreateNoteInput {
                user_id,
                body: body.clone(),
                encryption_version,
            })
            .await
            .expect("failed to save note");
        let id = saved_note.id;

        // create2
        let saved_note_2 = rep
            .save_note(CreateNoteInput {
                user_id,
                body: b"create another note".into(),
                encryption_version: 255,
            })
            .await
            .expect("failed to save note");
        let id_2 = saved_note_2.id;

        // update
        let start_time = Utc::now();
        let body: Vec<u8> = b"update1".into();
        let encryption_version = 1;
        let updated_note = rep
            .update_note(UpdateNoteInput {
                id,
                body: Some(body.clone()),
                encryption_version: Some(encryption_version),
            })
            .await
            .expect("failed to update note");
        let end_time = Utc::now();

        assert_eq!(updated_note.id, id);
        assert_eq!(updated_note.user_id, user_id);
        assert_eq!(updated_note.body, body);
        assert_eq!(updated_note.encryption_version, encryption_version);
        assert_eq!(updated_note.created_at, saved_note.created_at);
        assert!(updated_note.updated_at >= start_time);
        assert!(updated_note.updated_at <= end_time);

        let found_note_2 = rep
            .find_note_from_id(id_2)
            .await
            .expect("failed to find note from id");

        assert_eq!(found_note_2, saved_note_2);
    });
}

#[test]
fn update_does_not_change_none_field() {
    let runtime = tokio::runtime::Runtime::new().expect("failed to create tokio runtime");
    runtime.block_on(async {
        // init
        let db = init_db().await;
        let mut rep = ToastyRepositories::new(db.clone());

        // create
        let user_id = TEST_USER_ID;
        let body: Vec<u8> = b"create".into();
        let encryption_version = 0;
        let saved_note = rep
            .save_note(CreateNoteInput {
                user_id,
                body: body.clone(),
                encryption_version,
            })
            .await
            .expect("failed to save note");
        let id = saved_note.id;

        // create2
        let saved_note_2 = rep
            .save_note(CreateNoteInput {
                user_id,
                body: b"create another note".into(),
                encryption_version: 255,
            })
            .await
            .expect("failed to save note");
        let id_2 = saved_note_2.id;

        // update
        let start_time = Utc::now();
        let encryption_version = 10;
        let updated_note = rep
            .update_note(UpdateNoteInput {
                id,
                body: None,
                encryption_version: Some(encryption_version),
            })
            .await
            .expect("failed to update note");
        let end_time = Utc::now();

        assert_eq!(updated_note.id, id);
        assert_eq!(updated_note.user_id, user_id);
        assert_eq!(updated_note.body, body);
        assert_eq!(updated_note.encryption_version, encryption_version);
        assert_eq!(updated_note.created_at, saved_note.created_at);
        assert!(updated_note.updated_at >= start_time);
        assert!(updated_note.updated_at <= end_time);

        let found_note_2 = rep
            .find_note_from_id(id_2)
            .await
            .expect("failed to find note from id");

        assert_eq!(found_note_2, saved_note_2);

        // update3
        let start_time = Utc::now();
        let body: Vec<u8> = b"update3".into();
        let updated_note = rep
            .update_note(UpdateNoteInput {
                id,
                body: Some(body.clone()),
                encryption_version: None,
            })
            .await
            .expect("failed to update note");
        let end_time = Utc::now();

        assert_eq!(updated_note.id, id);
        assert_eq!(updated_note.user_id, user_id);
        assert_eq!(updated_note.body, body);
        assert_eq!(updated_note.encryption_version, encryption_version);
        assert_eq!(updated_note.created_at, saved_note.created_at);
        assert!(updated_note.updated_at >= start_time);
        assert!(updated_note.updated_at <= end_time);

        let found_note_2 = rep
            .find_note_from_id(id_2)
            .await
            .expect("failed to find note from id");

        assert_eq!(found_note_2, saved_note_2);
    });
}

#[test]
fn delete_note() {
    let runtime = tokio::runtime::Runtime::new().expect("failed to create tokio runtime");
    runtime.block_on(async {
        // init
        let db = init_db().await;
        let mut rep = ToastyRepositories::new(db.clone());

        // create
        let body: Vec<u8> = b"create".into();
        let encryption_version = 0;
        let saved_note = rep
            .save_note(CreateNoteInput {
                user_id: TEST_USER_ID,
                body: body.clone(),
                encryption_version,
            })
            .await
            .expect("failed to save note");
        let id = saved_note.id;

        // create2
        let saved_note_2 = rep
            .save_note(CreateNoteInput {
                user_id: TEST_USER_ID,
                body: b"create another note".into(),
                encryption_version: 255,
            })
            .await
            .expect("failed to save note");
        let id_2 = saved_note_2.id;

        // delete
        rep.delete_note(id).await.expect("failed to delete note");
        let err = rep.find_note_from_id(id).await;

        assert_eq!(err, Err(UsecaseError::Db(DbError::QueryFailed)));

        let found_note_2 = rep
            .find_note_from_id(id_2)
            .await
            .expect("failed to find a note from id");

        assert_eq!(found_note_2, saved_note_2);
    });
}
