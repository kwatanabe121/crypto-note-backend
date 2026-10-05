use async_trait::async_trait;
use uuid::Uuid;

use crate::usecase::{
    error::Result,
    port::persistence::dto::user_dto::{User, UserAuthData},
};

pub enum UserIdentifierOption {
    Email(String),
    UserName(String),
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait UserRepository {
    async fn update_user(
        &mut self,
        id: Uuid,
        email: Option<String>,
        display_name: Option<String>,
        current_user_master_key_id: Option<Uuid>,
    ) -> Result<User>;

    async fn is_user_identifier_available(
        &mut self,
        user_info: UserIdentifierOption,
    ) -> Result<bool>;

    async fn get_user_auth_data(&mut self, user_info: UserIdentifierOption)
    -> Result<UserAuthData>;
}

#[async_trait]
impl<T: UserRepository + Send> UserRepository for &mut T {
    async fn update_user(
        &mut self,
        id: Uuid,
        email: Option<String>,
        display_name: Option<String>,
        current_user_master_key_id: Option<Uuid>,
    ) -> Result<User> {
        <T as UserRepository>::update_user(
            &mut **self,
            id,
            email,
            display_name,
            current_user_master_key_id,
        )
        .await
    }

    async fn is_user_identifier_available(
        &mut self,
        user_info: UserIdentifierOption,
    ) -> Result<bool> {
        <T as UserRepository>::is_user_identifier_available(&mut **self, user_info).await
    }

    async fn get_user_auth_data(
        &mut self,
        user_info: UserIdentifierOption,
    ) -> Result<UserAuthData> {
        <T as UserRepository>::get_user_auth_data(&mut **self, user_info).await
    }
}

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait TransactionalUserRepository {
    async fn create_user(
        &mut self,
        id: Uuid,
        email: String,
        name: String,
        display_name: String,
        current_user_master_key_id: Uuid,
    ) -> Result<User>;
}

#[async_trait]
impl<T: TransactionalUserRepository + Send> TransactionalUserRepository for &mut T {
    async fn create_user(
        &mut self,
        id: Uuid,
        email: String,
        name: String,
        display_name: String,
        current_user_master_key_id: Uuid,
    ) -> Result<User> {
        <T as TransactionalUserRepository>::create_user(
            &mut **self,
            id,
            email,
            name,
            display_name,
            current_user_master_key_id,
        )
        .await
    }
}
