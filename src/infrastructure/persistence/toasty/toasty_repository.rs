use toasty::{Executor, Transaction};

use crate::{
    infrastructure::persistence::{
        s3_client_service::S3ClientServiceInterface,
        toasty::repository::{
            authentication::{
                toasty_passkey_repository::ToastyPasskeyRepository,
                toasty_user_master_key_repository::ToastyUserMasterKeyRepository,
                toasty_user_repository::ToastyUserRepository,
                toasty_user_session_repository::ToastyUserSessionRepository,
                toasty_webauthn_request_repository::ToastyWebAuthnRequestRepository,
            },
            cleanup::toasty_cleanup_repository::ToastyCleanupRepository,
            vault::{
                toasty_challenge_repository::ToastyChallengeRepository,
                toasty_node_repository::ToastyNodeRepository,
                toasty_vault_key_repository::ToastyVaultKeyRepository,
                toasty_vault_repository::ToastyVaultRepository,
            },
        },
    },
    usecase::port::persistence::repository_interface::{
        HasAllRepository, HasChallengeRepository, HasCleanupRepository, HasNodeRepository,
        HasNonTransactionalRepository, HasPasskeyRepository, HasTransactionalChallengeRepository,
        HasTransactionalCleanupRepository, HasTransactionalNodeRepository,
        HasTransactionalRepository, HasTransactionalUserMasterKeyRepository,
        HasTransactionalUserRepository, HasTransactionalVaultKeyRepository,
        HasTransactionalVaultRepository, HasUserMasterKeyRepository, HasUserRepository,
        HasUserSessionRepository, HasVaultKeyRepository, HasVaultRepository,
        HasWebAuthnRequestRepository,
    },
};

#[derive(Clone)]
pub struct ToastyRepository<E: Executor, S: S3ClientServiceInterface> {
    pub executor: E,
    pub s3_client: S,
}

impl<E: Executor, S: S3ClientServiceInterface> ToastyRepository<E, S> {
    pub fn new(executor: E, s3_client: S) -> Self {
        Self {
            executor,
            s3_client,
        }
    }
}

// ユーザリポジトリ
impl<E: Executor, S: S3ClientServiceInterface> HasUserRepository for ToastyRepository<E, S> {
    type UR<'a>
        = ToastyUserRepository<'a, E>
    where
        Self: 'a;
    fn user<'a>(&'a mut self) -> Self::UR<'a> {
        Self::UR::new(&mut self.executor)
    }
}

impl<'tx, S: S3ClientServiceInterface> HasTransactionalUserRepository
    for ToastyRepository<Transaction<'tx>, S>
{
    type TUR<'a>
        = ToastyUserRepository<'a, Transaction<'tx>>
    where
        Self: 'a;
    fn trn_user<'a>(&'a mut self) -> Self::TUR<'a> {
        Self::TUR::new(&mut self.executor)
    }
}

// パスキーリポジトリ
impl<E: Executor, S: S3ClientServiceInterface> HasPasskeyRepository for ToastyRepository<E, S> {
    type PR<'a>
        = ToastyPasskeyRepository<'a, E>
    where
        Self: 'a;
    fn passkey<'a>(&'a mut self) -> Self::PR<'a> {
        Self::PR::new(&mut self.executor)
    }
}

// WebAuthnリクエストリポジトリ
impl<E: Executor, S: S3ClientServiceInterface> HasWebAuthnRequestRepository
    for ToastyRepository<E, S>
{
    type WRR<'a>
        = ToastyWebAuthnRequestRepository<'a, E>
    where
        Self: 'a;
    fn webauthn_request<'a>(&'a mut self) -> Self::WRR<'a> {
        Self::WRR::new(&mut self.executor)
    }
}

// ユーザセッションリポジトリ
impl<E: Executor, S: S3ClientServiceInterface> HasUserSessionRepository for ToastyRepository<E, S> {
    type USR<'a>
        = ToastyUserSessionRepository<'a, E>
    where
        Self: 'a;
    fn user_session<'a>(&'a mut self) -> Self::USR<'a> {
        Self::USR::new(&mut self.executor)
    }
}

// ユーザマスターキーリポジトリ
impl<E: Executor, S: S3ClientServiceInterface> HasUserMasterKeyRepository
    for ToastyRepository<E, S>
{
    type UMKR<'a>
        = ToastyUserMasterKeyRepository<'a, E>
    where
        Self: 'a;
    fn user_master_key<'a>(&'a mut self) -> Self::UMKR<'a> {
        Self::UMKR::new(&mut self.executor)
    }
}

impl<'tx, S: S3ClientServiceInterface> HasTransactionalUserMasterKeyRepository
    for ToastyRepository<Transaction<'tx>, S>
{
    type TUMKR<'a>
        = ToastyUserMasterKeyRepository<'a, Transaction<'tx>>
    where
        Self: 'a;
    fn trn_user_master_key<'a>(&'a mut self) -> Self::TUMKR<'a> {
        Self::TUMKR::new(&mut self.executor)
    }
}

// 保管庫鍵リポジトリ
impl<E: Executor, S: S3ClientServiceInterface> HasVaultKeyRepository for ToastyRepository<E, S> {
    type VKR<'a>
        = ToastyVaultKeyRepository<'a, E>
    where
        Self: 'a;
    fn vault_key<'a>(&'a mut self) -> Self::VKR<'a> {
        Self::VKR::new(&mut self.executor)
    }
}

impl<'tx, S: S3ClientServiceInterface> HasTransactionalVaultKeyRepository
    for ToastyRepository<Transaction<'tx>, S>
{
    type TVKR<'a>
        = ToastyVaultKeyRepository<'a, Transaction<'tx>>
    where
        Self: 'a;
    fn trn_vault_key<'a>(&'a mut self) -> Self::TVKR<'a> {
        Self::TVKR::new(&mut self.executor)
    }
}

// 保管庫リポジトリ
impl<E: Executor, S: S3ClientServiceInterface> HasVaultRepository for ToastyRepository<E, S> {
    type VR<'a>
        = ToastyVaultRepository<'a, E>
    where
        Self: 'a;
    fn vault<'a>(&'a mut self) -> Self::VR<'a> {
        Self::VR::new(&mut self.executor)
    }
}

impl<'tx, S: S3ClientServiceInterface> HasTransactionalVaultRepository
    for ToastyRepository<Transaction<'tx>, S>
{
    type TVR<'a>
        = ToastyVaultRepository<'a, Transaction<'tx>>
    where
        Self: 'a;
    fn trn_vault<'a>(&'a mut self) -> Self::TVR<'a> {
        Self::TVR::new(&mut self.executor)
    }
}

// ノードリポジトリ
impl<E: Executor, S: S3ClientServiceInterface + Clone + Send> HasNodeRepository
    for ToastyRepository<E, S>
{
    type NR<'a>
        = ToastyNodeRepository<'a, E, S>
    where
        Self: 'a;
    fn node<'a>(&'a mut self) -> Self::NR<'a> {
        Self::NR::new(&mut self.executor, self.s3_client.clone())
    }
}

impl<'tx, S: S3ClientServiceInterface + Clone + Send> HasTransactionalNodeRepository
    for ToastyRepository<Transaction<'tx>, S>
{
    type TNR<'a>
        = ToastyNodeRepository<'a, Transaction<'tx>, S>
    where
        Self: 'a;
    fn trn_node<'a>(&'a mut self) -> Self::TNR<'a> {
        Self::TNR::new(&mut self.executor, self.s3_client.clone())
    }
}

// チャレンジリポジトリ
impl<E: Executor, S: S3ClientServiceInterface + Clone + Send> HasChallengeRepository
    for ToastyRepository<E, S>
{
    type CR<'a>
        = ToastyChallengeRepository<'a, E>
    where
        Self: 'a;
    fn challenge<'a>(&'a mut self) -> Self::CR<'a> {
        Self::CR::new(&mut self.executor)
    }
}

impl<'tx, S: S3ClientServiceInterface + Clone + Send> HasTransactionalChallengeRepository
    for ToastyRepository<Transaction<'tx>, S>
{
    type TCR<'a>
        = ToastyChallengeRepository<'a, Transaction<'tx>>
    where
        Self: 'a;
    fn trn_challenge<'a>(&'a mut self) -> Self::TCR<'a> {
        Self::TCR::new(&mut self.executor)
    }
}

// クリーンアップリポジトリ
impl<E: Executor, S: S3ClientServiceInterface + Clone + Send> HasCleanupRepository
    for ToastyRepository<E, S>
{
    type CR<'a>
        = ToastyCleanupRepository<'a, E>
    where
        Self: 'a;
    fn cleanup<'a>(&'a mut self) -> Self::CR<'a> {
        Self::CR::new(&mut self.executor)
    }
}

impl<'tx, S: S3ClientServiceInterface + Clone + Send> HasTransactionalCleanupRepository
    for ToastyRepository<Transaction<'tx>, S>
{
    type TCR<'a>
        = ToastyCleanupRepository<'a, Transaction<'tx>>
    where
        Self: 'a;
    fn trn_cleanup<'a>(&'a mut self) -> Self::TCR<'a> {
        Self::TCR::new(&mut self.executor)
    }
}

// トランザクション不要なリポジトリを含む
impl<E: Executor, S: S3ClientServiceInterface + Clone + Send> HasNonTransactionalRepository
    for ToastyRepository<E, S>
{
}

// トランザクション必須のリポジトリを含む
impl<'tx, S: S3ClientServiceInterface + Clone + Send> HasTransactionalRepository
    for ToastyRepository<Transaction<'tx>, S>
{
}

// 全リポジトリを含む
impl<'tx, S: S3ClientServiceInterface + Clone + Send> HasAllRepository
    for ToastyRepository<Transaction<'tx>, S>
{
}
