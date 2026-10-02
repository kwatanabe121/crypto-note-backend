use crate::usecase::port::persistence::{
    authentication::{
        passkey_repository::MockPasskeyRepository,
        user_master_key_repository::MockTransactionalUserMasterKeyRepository,
        user_repository::{MockTransactionalUserRepository, MockUserRepository},
        user_session_repository::MockUserSessionRepository,
        webauthn_request_repository::MockWebAuthnRequestRepository,
    },
    repository_interface::{
        HasAllRepository, HasNonTransactionalRepository, HasPasskeyRepository,
        HasTransactionalRepository, HasTransactionalUserMasterKeyRepository,
        HasTransactionalUserRepository, HasUserRepository, HasUserSessionRepository,
        HasWebAuthnRequestRepository,
    },
};

pub struct MockRepository {
    pub(super) user: MockUserRepository,
    pub(super) trn_user: MockTransactionalUserRepository,
    pub(super) passkey: MockPasskeyRepository,
    pub(super) webauthn_request: MockWebAuthnRequestRepository,
    pub(super) user_session: MockUserSessionRepository,
    pub(super) trn_user_master_key: MockTransactionalUserMasterKeyRepository,
}

impl MockRepository {
    pub fn new() -> Self {
        Self {
            user: MockUserRepository::new(),
            trn_user: MockTransactionalUserRepository::new(),
            passkey: MockPasskeyRepository::new(),
            webauthn_request: MockWebAuthnRequestRepository::new(),
            user_session: MockUserSessionRepository::new(),
            trn_user_master_key: MockTransactionalUserMasterKeyRepository::new(),
        }
    }
}

impl HasUserRepository for MockRepository {
    type UR<'a>
        = &'a mut MockUserRepository
    where
        Self: 'a;
    fn user<'a>(&'a mut self) -> Self::UR<'a> {
        &mut self.user
    }
}

impl HasTransactionalUserRepository for MockRepository {
    type TUR<'a>
        = &'a mut MockTransactionalUserRepository
    where
        Self: 'a;
    fn trn_user<'a>(&'a mut self) -> Self::TUR<'a> {
        &mut self.trn_user
    }
}

impl HasPasskeyRepository for MockRepository {
    type PR<'a>
        = &'a mut MockPasskeyRepository
    where
        Self: 'a;
    fn passkey<'a>(&'a mut self) -> Self::PR<'a> {
        &mut self.passkey
    }
}

impl HasWebAuthnRequestRepository for MockRepository {
    type WRR<'a>
        = &'a mut MockWebAuthnRequestRepository
    where
        Self: 'a;
    fn webauthn_request<'a>(&'a mut self) -> Self::WRR<'a> {
        &mut self.webauthn_request
    }
}

impl HasUserSessionRepository for MockRepository {
    type USR<'a>
        = &'a mut MockUserSessionRepository
    where
        Self: 'a;
    fn user_session<'a>(&'a mut self) -> Self::USR<'a> {
        &mut self.user_session
    }
}

impl HasTransactionalUserMasterKeyRepository for MockRepository {
    type TUMKR<'a>
        = &'a mut MockTransactionalUserMasterKeyRepository
    where
        Self: 'a;
    fn trn_user_master_key<'a>(&'a mut self) -> Self::TUMKR<'a> {
        &mut self.trn_user_master_key
    }
}

impl HasNonTransactionalRepository for MockRepository {}
impl HasTransactionalRepository for MockRepository {}
impl HasAllRepository for MockRepository {}
