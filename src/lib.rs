use crate::infrastructure::persistence::toasty::model::{
    authentication::{
        passkeys::PasskeysRecord, user_master_key_wraps::UserMasterKeyWrapsRecord,
        user_master_keys::UserMasterKeysRecord, user_sessions::UserSessionsRecord,
        users::UsersRecord, webauthn_requests::WebAuthnRequestsRecord,
    },
    vault::{
        challenge::ChallengesRecord, content_payloads::ContentPayloadsRecord,
        contents::ContentsRecord, metadata::MetadataRecord,
        metadata_payloads::MetadataPayloadsRecord, node_revisions::NodeRevisionsRecord,
        nodes::NodesRecord, s3_deletion_tasks::S3DeletionTasksRecord,
        s3_upload_tasks::S3UploadTasksRecord, vault_key_wraps::VaultKeyWrapsRecord,
        vault_keys::VaultKeysRecord, vaults::VaultsRecord,
    },
};

pub mod infrastructure;
pub mod presentation;
pub mod usecase;
pub mod utility;

pub fn models() -> toasty::ModelSet {
    toasty::models!(crate::*)
}

pub fn migration_models() -> toasty::ModelSet {
    toasty::models!(
        PasskeysRecord,
        UserMasterKeyWrapsRecord,
        UserMasterKeysRecord,
        UserSessionsRecord,
        UsersRecord,
        WebAuthnRequestsRecord,
        ContentPayloadsRecord,
        ContentsRecord,
        MetadataPayloadsRecord,
        MetadataRecord,
        NodeRevisionsRecord,
        NodesRecord,
        VaultKeyWrapsRecord,
        VaultKeysRecord,
        VaultsRecord,
        S3DeletionTasksRecord,
        S3UploadTasksRecord,
        ChallengesRecord,
    )
}
