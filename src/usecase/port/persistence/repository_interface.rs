use crate::usecase::port::persistence::authentication::{
    passkey_repository::PasskeyRepository, user_master_key_repository::UserMasterKeyRepository,
    user_repository::UserRepository, user_session_repository::UserSessionRepository,
    webauthn_request_repository::WebAuthnRequestRepository,
};

pub trait HasUserRepository {
    type UR<'a>: UserRepository + Send
    where
        Self: 'a;
    fn user<'a>(&'a mut self) -> Self::UR<'a>;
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

pub trait HasUserMasterKeyRepository {
    type UMKR<'a>: UserMasterKeyRepository + Send
    where
        Self: 'a;
    fn user_master_key<'a>(&'a mut self) -> Self::UMKR<'a>;
}

/// トランザクション無しでも動作可能なリポジトリ
pub trait HasNonTransactionalRepository:
    HasUserRepository + HasPasskeyRepository + HasWebAuthnRequestRepository + HasUserSessionRepository
{
}

/// トランザクション必須のリポジトリ
pub trait HasTransactionalRepository: HasUserMasterKeyRepository {}

/// 全リポジトリ
pub trait HasAllRepository: HasNonTransactionalRepository + HasTransactionalRepository {}
