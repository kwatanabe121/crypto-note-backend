use crate::usecase::port::persistence::{
    authentication::{
        passkey_repository::PasskeyRepository,
        user_master_key_repository::{
            TransactionalUserMasterKeyRepository, UserMasterKeyRepository,
        },
        user_repository::{TransactionalUserRepository, UserRepository},
        user_session_repository::UserSessionRepository,
        webauthn_request_repository::WebAuthnRequestRepository,
    },
    cleanup::cleanup_repository::{CleanupRepository, TransactionalCleanupRepository},
    vault::{
        challenge_repository::{ChallengeRepository, TransactionalChallengeRepository},
        node_repository::{NodeRepository, TransactionalNodeRepository},
        vault_key_repository::{TransactionalVaultKeyRepository, VaultKeyRepository},
        vault_repository::{TransactionalVaultRepository, VaultRepository},
    },
};

// 認証系リポジトリ
pub trait HasUserRepository {
    type UR<'a>: UserRepository + Send
    where
        Self: 'a;
    fn user<'a>(&'a mut self) -> Self::UR<'a>;
}

pub trait HasTransactionalUserRepository {
    type TUR<'a>: TransactionalUserRepository + Send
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

pub trait HasUserMasterKeyRepository {
    type UMKR<'a>: UserMasterKeyRepository + Send
    where
        Self: 'a;
    fn user_master_key<'a>(&'a mut self) -> Self::UMKR<'a>;
}

pub trait HasTransactionalUserMasterKeyRepository {
    type TUMKR<'a>: TransactionalUserMasterKeyRepository + Send
    where
        Self: 'a;
    fn trn_user_master_key<'a>(&'a mut self) -> Self::TUMKR<'a>;
}

// 保管庫系リポジトリ
pub trait HasVaultKeyRepository {
    type VKR<'a>: VaultKeyRepository + Send
    where
        Self: 'a;
    fn vault_key<'a>(&'a mut self) -> Self::VKR<'a>;
}
pub trait HasTransactionalVaultKeyRepository {
    type TVKR<'a>: TransactionalVaultKeyRepository + Send
    where
        Self: 'a;
    fn trn_vault_key<'a>(&'a mut self) -> Self::TVKR<'a>;
}

pub trait HasVaultRepository {
    type VR<'a>: VaultRepository + Send
    where
        Self: 'a;
    fn vault<'a>(&'a mut self) -> Self::VR<'a>;
}

pub trait HasTransactionalVaultRepository {
    type TVR<'a>: TransactionalVaultRepository + Send
    where
        Self: 'a;
    fn trn_vault<'a>(&'a mut self) -> Self::TVR<'a>;
}

pub trait HasNodeRepository {
    type NR<'a>: NodeRepository + Send
    where
        Self: 'a;
    fn node<'a>(&'a mut self) -> Self::NR<'a>;
}

pub trait HasTransactionalNodeRepository {
    type TNR<'a>: TransactionalNodeRepository + Send
    where
        Self: 'a;
    fn trn_node<'a>(&'a mut self) -> Self::TNR<'a>;
}

pub trait HasChallengeRepository {
    type CR<'a>: ChallengeRepository + Send
    where
        Self: 'a;
    fn challenge<'a>(&'a mut self) -> Self::CR<'a>;
}

pub trait HasTransactionalChallengeRepository {
    type TCR<'a>: TransactionalChallengeRepository + Send
    where
        Self: 'a;
    fn trn_challenge<'a>(&'a mut self) -> Self::TCR<'a>;
}

// クリーンアッププロセス向けリポジトリ
pub trait HasCleanupRepository {
    type CR<'a>: CleanupRepository + Send
    where
        Self: 'a;
    fn cleanup<'a>(&'a mut self) -> Self::CR<'a>;
}

pub trait HasTransactionalCleanupRepository {
    type TCR<'a>: TransactionalCleanupRepository + Send
    where
        Self: 'a;
    fn trn_cleanup<'a>(&'a mut self) -> Self::TCR<'a>;
}

/// トランザクション無しでも動作可能なリポジトリ
pub trait HasNonTransactionalRepository:
    HasUserRepository
    + HasPasskeyRepository
    + HasWebAuthnRequestRepository
    + HasUserSessionRepository
    + HasUserMasterKeyRepository
    + HasVaultKeyRepository
    + HasVaultRepository
    + HasNodeRepository
    + HasChallengeRepository
    + HasCleanupRepository
{
}

/// トランザクション必須のリポジトリ
pub trait HasTransactionalRepository:
    HasTransactionalUserMasterKeyRepository
    + HasTransactionalUserRepository
    + HasTransactionalVaultKeyRepository
    + HasTransactionalVaultRepository
    + HasTransactionalNodeRepository
    + HasTransactionalChallengeRepository
    + HasTransactionalCleanupRepository
{
}

/// 全リポジトリ
pub trait HasAllRepository: HasNonTransactionalRepository + HasTransactionalRepository {}
