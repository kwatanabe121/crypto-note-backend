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

#[async_trait]
pub trait UserRepository {
    async fn update_user(
        &mut self,
        id: Uuid,
        email: Option<String>,
        display_name: Option<String>,
        current_user_master_key_id: Option<Uuid>,
    ) -> Result<User>;

    async fn get_user_auth_data(&mut self, user_info: UserIdentifierOption)
    -> Result<UserAuthData>;
}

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
