use toasty::{Executor, Transaction};

use crate::{
    infrastructure::persistence::toasty::repository::{
        toasty_passkey_repository::ToastyPasskeyRepository,
        toasty_user_master_key_repository::ToastyUserMasterKeyRepository,
        toasty_user_repository::ToastyUserRepository,
        toasty_user_session_repository::ToastyUserSessionRepository,
        toasty_webauthn_request_repository::ToastyWebAuthnRequestRepository,
    },
    usecase::port::persistence::repository_interface::{
        HasAllRepository, HasNonTransactionalRepository, HasPasskeyRepository,
        HasTransactionalRepository, HasUserMasterKeyRepository, HasUserRepository,
        HasUserSessionRepository, HasWebAuthnRequestRepository,
    },
};

#[derive(Clone)]
pub struct ToastyRepository<E: Executor> {
    pub executor: E,
}

impl<E: Executor> ToastyRepository<E> {
    pub fn new(executor: E) -> Self {
        Self { executor }
    }
}

// ユーザリポジトリ
impl<E: Executor> HasUserRepository for ToastyRepository<E> {
    type UR<'a>
        = ToastyUserRepository<'a, E>
    where
        Self: 'a;
    fn user<'a>(&'a mut self) -> Self::UR<'a> {
        Self::UR::new(&mut self.executor)
    }
}

// パスキーリポジトリ
impl<E: Executor> HasPasskeyRepository for ToastyRepository<E> {
    type PR<'a>
        = ToastyPasskeyRepository<'a, E>
    where
        Self: 'a;
    fn passkey<'a>(&'a mut self) -> Self::PR<'a> {
        Self::PR::new(&mut self.executor)
    }
}

// WebAuthnリクエストリポジトリ
impl<E: Executor> HasWebAuthnRequestRepository for ToastyRepository<E> {
    type WRR<'a>
        = ToastyWebAuthnRequestRepository<'a, E>
    where
        Self: 'a;
    fn webauthn_request<'a>(&'a mut self) -> Self::WRR<'a> {
        Self::WRR::new(&mut self.executor)
    }
}

// ユーザセッションリポジトリ
impl<E: Executor> HasUserSessionRepository for ToastyRepository<E> {
    type USR<'a>
        = ToastyUserSessionRepository<'a, E>
    where
        Self: 'a;
    fn user_session<'a>(&'a mut self) -> Self::USR<'a> {
        Self::USR::new(&mut self.executor)
    }
}

// ユーザマスターキーリポジトリ
impl<'tx> HasUserMasterKeyRepository for ToastyRepository<Transaction<'tx>> {
    type UMKR<'a>
        = ToastyUserMasterKeyRepository<'tx, 'a>
    where
        Self: 'a;
    fn user_master_key<'a>(&'a mut self) -> Self::UMKR<'a> {
        Self::UMKR::new(&mut self.executor)
    }
}

// トランザクション不要なリポジトリを含む
impl<E: Executor> HasNonTransactionalRepository for ToastyRepository<E> {}

// トランザクション必須のリポジトリを含む
impl<'tx> HasTransactionalRepository for ToastyRepository<Transaction<'tx>> {}

// 全リポジトリを含む
impl<'tx> HasAllRepository for ToastyRepository<Transaction<'tx>> {}
