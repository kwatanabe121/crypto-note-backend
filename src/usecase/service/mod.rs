pub mod authentication_service;
pub mod cleanup_service;
pub mod dto;
pub mod key_service;
pub mod vault_service;

#[cfg(test)]
pub mod mock_repository {
    use crate::usecase::port::persistence::{
        authentication::{
            passkey_repository::MockPasskeyRepository,
            user_master_key_repository::{
                MockTransactionalUserMasterKeyRepository, MockUserMasterKeyRepository,
            },
            user_repository::{MockTransactionalUserRepository, MockUserRepository},
            user_session_repository::MockUserSessionRepository,
            webauthn_request_repository::MockWebAuthnRequestRepository,
        },
        cleanup::cleanup_repository::{MockCleanupRepository, MockTransactionalCleanupRepository},
        repository_interface::{
            HasAllRepository, HasChallengeRepository, HasCleanupRepository, HasNodeRepository,
            HasNonTransactionalRepository, HasPasskeyRepository,
            HasTransactionalChallengeRepository, HasTransactionalCleanupRepository,
            HasTransactionalNodeRepository, HasTransactionalRepository,
            HasTransactionalUserMasterKeyRepository, HasTransactionalUserRepository,
            HasTransactionalVaultKeyRepository, HasTransactionalVaultRepository,
            HasUserMasterKeyRepository, HasUserRepository, HasUserSessionRepository,
            HasVaultKeyRepository, HasVaultRepository, HasWebAuthnRequestRepository,
        },
        vault::{
            challenge_repository::{MockChallengeRepository, MockTransactionalChallengeRepository},
            node_repository::{MockNodeRepository, MockTransactionalNodeRepository},
            vault_key_repository::{MockTransactionalVaultKeyRepository, MockVaultKeyRepository},
            vault_repository::{MockTransactionalVaultRepository, MockVaultRepository},
        },
    };

    pub struct MockRepository {
        pub(super) user: MockUserRepository,
        pub(super) trn_user: MockTransactionalUserRepository,
        pub(super) passkey: MockPasskeyRepository,
        pub(super) webauthn_request: MockWebAuthnRequestRepository,
        pub(super) user_session: MockUserSessionRepository,
        pub(super) user_master_key: MockUserMasterKeyRepository,
        pub(super) trn_user_master_key: MockTransactionalUserMasterKeyRepository,
        pub(super) vault_key: MockVaultKeyRepository,
        pub(super) trn_vault_key: MockTransactionalVaultKeyRepository,
        pub(super) vault: MockVaultRepository,
        pub(super) trn_vault: MockTransactionalVaultRepository,
        pub(super) node: MockNodeRepository,
        pub(super) trn_node: MockTransactionalNodeRepository,
        pub(super) challenge: MockChallengeRepository,
        pub(super) trn_challenge: MockTransactionalChallengeRepository,
        pub(super) cleanup: MockCleanupRepository,
        pub(super) trn_cleanup: MockTransactionalCleanupRepository,
    }

    impl MockRepository {
        pub fn new() -> Self {
            Self {
                user: MockUserRepository::new(),
                trn_user: MockTransactionalUserRepository::new(),
                passkey: MockPasskeyRepository::new(),
                webauthn_request: MockWebAuthnRequestRepository::new(),
                user_session: MockUserSessionRepository::new(),
                user_master_key: MockUserMasterKeyRepository::new(),
                trn_user_master_key: MockTransactionalUserMasterKeyRepository::new(),
                vault_key: MockVaultKeyRepository::new(),
                trn_vault_key: MockTransactionalVaultKeyRepository::new(),
                vault: MockVaultRepository::new(),
                trn_vault: MockTransactionalVaultRepository::new(),
                node: MockNodeRepository::new(),
                trn_node: MockTransactionalNodeRepository::new(),
                challenge: MockChallengeRepository::new(),
                trn_challenge: MockTransactionalChallengeRepository::new(),
                cleanup: MockCleanupRepository::new(),
                trn_cleanup: MockTransactionalCleanupRepository::new(),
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

    impl HasUserMasterKeyRepository for MockRepository {
        type UMKR<'a>
            = &'a mut MockUserMasterKeyRepository
        where
            Self: 'a;
        fn user_master_key<'a>(&'a mut self) -> Self::UMKR<'a> {
            &mut self.user_master_key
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

    impl HasVaultKeyRepository for MockRepository {
        type VKR<'a>
            = &'a mut MockVaultKeyRepository
        where
            Self: 'a;
        fn vault_key<'a>(&'a mut self) -> Self::VKR<'a> {
            &mut self.vault_key
        }
    }

    impl HasTransactionalVaultKeyRepository for MockRepository {
        type TVKR<'a>
            = &'a mut MockTransactionalVaultKeyRepository
        where
            Self: 'a;
        fn trn_vault_key<'a>(&'a mut self) -> Self::TVKR<'a> {
            &mut self.trn_vault_key
        }
    }

    impl HasVaultRepository for MockRepository {
        type VR<'a>
            = &'a mut MockVaultRepository
        where
            Self: 'a;
        fn vault<'a>(&'a mut self) -> Self::VR<'a> {
            &mut self.vault
        }
    }

    impl HasTransactionalVaultRepository for MockRepository {
        type TVR<'a>
            = &'a mut MockTransactionalVaultRepository
        where
            Self: 'a;
        fn trn_vault<'a>(&'a mut self) -> Self::TVR<'a> {
            &mut self.trn_vault
        }
    }

    impl HasNodeRepository for MockRepository {
        type NR<'a>
            = &'a mut MockNodeRepository
        where
            Self: 'a;
        fn node<'a>(&'a mut self) -> Self::NR<'a> {
            &mut self.node
        }
    }

    impl HasTransactionalNodeRepository for MockRepository {
        type TNR<'a>
            = &'a mut MockTransactionalNodeRepository
        where
            Self: 'a;
        fn trn_node<'a>(&'a mut self) -> Self::TNR<'a> {
            &mut self.trn_node
        }
    }

    impl HasChallengeRepository for MockRepository {
        type CR<'a>
            = &'a mut MockChallengeRepository
        where
            Self: 'a;
        fn challenge<'a>(&'a mut self) -> Self::CR<'a> {
            &mut self.challenge
        }
    }

    impl HasTransactionalChallengeRepository for MockRepository {
        type TCR<'a>
            = &'a mut MockTransactionalChallengeRepository
        where
            Self: 'a;
        fn trn_challenge<'a>(&'a mut self) -> Self::TCR<'a> {
            &mut self.trn_challenge
        }
    }

    impl HasCleanupRepository for MockRepository {
        type CR<'a>
            = &'a mut MockCleanupRepository
        where
            Self: 'a;
        fn cleanup<'a>(&'a mut self) -> Self::CR<'a> {
            &mut self.cleanup
        }
    }

    impl HasTransactionalCleanupRepository for MockRepository {
        type TCR<'a>
            = &'a mut MockTransactionalCleanupRepository
        where
            Self: 'a;
        fn trn_cleanup<'a>(&'a mut self) -> Self::TCR<'a> {
            &mut self.trn_cleanup
        }
    }

    impl HasNonTransactionalRepository for MockRepository {}
    impl HasTransactionalRepository for MockRepository {}
    impl HasAllRepository for MockRepository {}
}

#[cfg(test)]
pub mod test_transaction_runner {
    use async_trait::async_trait;
    use futures::future::BoxFuture;

    use crate::usecase::{
        error::Result,
        port::persistence::{
            repository_interface::HasAllRepository, transaction_runner::TransactionRunner,
        },
    };

    pub struct TestTransactionRunner<R> {
        pub(super) repository: R,
    }

    impl<R> TestTransactionRunner<R> {
        pub fn new(repository: R) -> Self {
            Self { repository }
        }
    }

    #[async_trait]
    impl<R: HasAllRepository + Send> TransactionRunner for TestTransactionRunner<R> {
        type R<'a> = R;

        async fn run<'s, 'tx, T, F>(&'s mut self, operation: F) -> Result<T>
        where
            T: Send,
            F: for<'r> FnOnce(&'r mut Self::R<'tx>) -> BoxFuture<'r, Result<T>> + Send,
            's: 'tx,
        {
            operation(&mut self.repository).await
        }
    }
}
