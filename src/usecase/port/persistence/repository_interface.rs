use crate::usecase::port::persistence::authentication::{
    passkey_repository::PasskeyRepository,
    user_master_key_repository::TransactionalUserMasterKeyRepository,
    user_repository::{TransactionalUserRepository, UserRepository},
    user_session_repository::UserSessionRepository,
    webauthn_request_repository::WebAuthnRequestRepository,
};

pub trait HasUserRepository {
    type UR<'a>: UserRepository + Send
    where
        Self: 'a;
    fn user<'a>(&'a mut self) -> Self::UR<'a>;
}

pub trait HasTransactionalUserRepository {
    type TUR<'a>: UserRepository + TransactionalUserRepository + Send
    where
        Self: 'a;
    fn trn_user<'a>(&'a mut self) -> Self::TUR<'a>;
}

pub trait HasPasskeyRepository {
    type PR<'a>: PasskeyRepository + Send
    where
        Self: 'a;
    fn passkey<'a>(&'a mut self) -> Self::PR<'a>;
}

pub trait HasWebAuthnRequestRepository {
    type WRR<'a>: WebAuthnRequestRepository + Send
    where
        Self: 'a;
    fn webauthn_request<'a>(&'a mut self) -> Self::WRR<'a>;
}

pub trait HasUserSessionRepository {
    type USR<'a>: UserSessionRepository + Send
    where
        Self: 'a;
    fn user_session<'a>(&'a mut self) -> Self::USR<'a>;
}

pub trait HasTransactionalUserMasterKeyRepository {
    type TUMKR<'a>: TransactionalUserMasterKeyRepository + Send
    where
        Self: 'a;
    fn trn_user_master_key<'a>(&'a mut self) -> Self::TUMKR<'a>;
}

/// トランザクション無しでも動作可能なリポジトリ
pub trait HasNonTransactionalRepository:
    HasUserRepository + HasPasskeyRepository + HasWebAuthnRequestRepository + HasUserSessionRepository
{
}

/// トランザクション必須のリポジトリ
pub trait HasTransactionalRepository:
    HasTransactionalUserMasterKeyRepository + HasTransactionalUserRepository
{
}

/// 全リポジトリ
pub trait HasAllRepository: HasNonTransactionalRepository + HasTransactionalRepository {}
