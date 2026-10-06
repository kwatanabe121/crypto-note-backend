use async_trait::async_trait;
use toasty::{Executor, Transaction};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::authentication::users::UsersRecord,
    usecase::{
        error::{DbError, Result, UsecaseError},
        port::persistence::{
            authentication::user_repository::{
                TransactionalUserRepository, UserIdentifierOption, UserRepository,
            },
            dto::{
                passkey_dto::Passkey,
                user_dto::{User, UserAuthData},
            },
        },
    },
};

pub struct ToastyUserRepository<'a, E: Executor> {
    executor: &'a mut E,
}

impl<'a, E: Executor> ToastyUserRepository<'a, E> {
    pub fn new(executor: &'a mut E) -> Self {
        Self { executor }
    }
}

#[async_trait]
impl<'a, 'tx> TransactionalUserRepository for ToastyUserRepository<'a, Transaction<'tx>> {
    async fn create_user(
        &mut self,
        id: Uuid,
        email: String,
        name: String,
        display_name: String,
        current_user_master_key_id: Uuid,
    ) -> Result<User> {
        let now = jiff::Timestamp::now();
        let user = toasty::create!(UsersRecord {
            id,
            email,
            name,
            display_name,
            current_user_master_key_id,
            created_at: now.clone(),
            updated_at: now,
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(user.into())
    }
}

#[async_trait]
impl<'a, E: Executor> UserRepository for ToastyUserRepository<'a, E> {
    async fn update_user(
        &mut self,
        id: Uuid,
        email: Option<String>,
        display_name: Option<String>,
        current_user_master_key_id: Option<Uuid>,
    ) -> Result<User> {
        if email.is_none() && display_name.is_none() && current_user_master_key_id.is_none() {
            return Err(UsecaseError::Db(DbError::NotModified));
        }

        let mut user = UsersRecord::get_by_id(self.executor, id)
            .await
            .map_err(|_| UsecaseError::Db(DbError::RecordNotFound))?;

        let mut update = user.update();
        if let Some(email) = email {
            update.set_email(email);
        }
        if let Some(display_name) = display_name {
            update.set_display_name(display_name);
        }
        if let Some(current_user_master_key_id) = current_user_master_key_id {
            update.set_current_user_master_key_id(current_user_master_key_id);
        }

        update
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(user.into())
    }

    async fn is_user_identifier_available(
        &mut self,
        user_info: UserIdentifierOption,
    ) -> Result<bool> {
        let query = match user_info {
            UserIdentifierOption::Email(email) => UsersRecord::filter_by_email(email),
            UserIdentifierOption::UserName(username) => UsersRecord::filter_by_name(username),
        };

        let count = query
            .count()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(count == 0)
    }

    async fn get_user_auth_data(
        &mut self,
        user_info: UserIdentifierOption,
    ) -> Result<UserAuthData> {
        let query = match user_info {
            UserIdentifierOption::Email(email) => UsersRecord::filter_by_email(email),
            UserIdentifierOption::UserName(username) => UsersRecord::filter_by_name(username),
        };

        let user = query
            .include(UsersRecord::fields().passkeys())
            .get(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        let passkeys = user
            .passkeys
            .get()
            .iter()
            .map(Passkey::try_from)
            .filter_map(|item| {
                if item.is_err() {
                    tracing::error!("PasskeysRecord to Passkeys conversion error occurred. exclude erroneous passkey data and resume process.");
                }
                item.ok()
            })
            .collect::<Vec<Passkey>>();

        let user_auth_data = UserAuthData {
            id: user.id,
            email: user.email,
            name: user.name,
            display_name: user.display_name,
            passkeys,
        };

        Ok(user_auth_data)
    }
}
