use async_trait::async_trait;
use chrono::Utc;
use toasty::Executor;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::authentication::{
        chrono_to_jiff, passkeys::PasskeysRecord,
    },
    usecase::{
        error::{ApplicationError, DbError, Result, UsecaseError, VerificationError},
        port::persistence::{
            authentication::passkey_repository::{PasskeyCredData, PasskeyRepository},
            dto::{ByteArray, passkey_dto::Passkey},
        },
    },
};

#[derive(Debug)]
pub struct ToastyPasskeyRepository<'tx, E: Executor> {
    executor: &'tx mut E,
}

impl<'tx, E: Executor> ToastyPasskeyRepository<'tx, E> {
    pub fn new(executor: &'tx mut E) -> Self {
        Self { executor }
    }
}

#[async_trait]
impl<'tx, E: Executor> PasskeyRepository for ToastyPasskeyRepository<'tx, E> {
    async fn create_passkey(
        &mut self,
        user_id: Uuid,
        encrypted_name: ByteArray,
        name_encryption_user_master_key_id: Uuid,
        cred_data: PasskeyCredData,
    ) -> Result<Passkey> {
        let cred_data_str =
            serde_json::to_string(&cred_data).map_err(|_| UsecaseError::InternalServerError)?;
        let passkey = toasty::create!(PasskeysRecord {
            user_id,
            encrypted_name,
            name_encryption_user_master_key_id,
            credential_id: cred_data.cred_id().to_vec(),
            cred_data: cred_data_str,
        })
        .exec(self.executor)
        .await
        .map_err(|e| {
            eprintln!("{e:?}");
            UsecaseError::Db(DbError::QueryFailed)
        })
        .map(Passkey::try_from)??;

        Ok(passkey)
    }

    async fn get_active_by_credential_id_and_user_id(
        &mut self,
        credential_id: ByteArray,
        user_id: Uuid,
    ) -> Result<Passkey> {
        let passkey_record = PasskeysRecord::filter_by_credential_id(credential_id)
            .filter(PasskeysRecord::fields().revoked_at().is_none())
            .filter(PasskeysRecord::fields().user().id().eq(user_id))
            .first()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        let Some(passkey_record) = passkey_record else {
            return Err(UsecaseError::Verification(
                VerificationError::PasskeyNotFound,
            ));
        };
        let passkey = Passkey::try_from(passkey_record)?;

        Ok(passkey)
    }

    async fn update_credential(
        &mut self,
        result: &webauthn_rs::prelude::AuthenticationResult,
    ) -> Result<Passkey> {
        // パスキー検索、認証情報抽出
        let mut passkey_record =
            PasskeysRecord::get_by_credential_id(self.executor, result.cred_id().to_vec())
                .await
                .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        let mut cred_data = serde_json::from_str::<PasskeyCredData>(&passkey_record.cred_data)
            .map_err(|_| UsecaseError::Application(ApplicationError::InconsistentData))?;

        let now = chrono_to_jiff(&Utc::now());

        match cred_data.update_credential(&result) {
            Some(true) => {
                let cred_data = serde_json::to_string(&cred_data)
                    .map_err(|_| UsecaseError::InternalServerError)?;
                passkey_record
                    .update()
                    .cred_data(cred_data)
                    .last_used_at(now)
                    .exec(self.executor)
                    .await
                    .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
            }
            Some(false) => {
                passkey_record
                    .update()
                    .last_used_at(now)
                    .exec(self.executor)
                    .await
                    .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
            }
            None => {
                return Err(UsecaseError::Application(
                    ApplicationError::InconsistentData,
                ));
            }
        }

        Passkey::try_from(passkey_record)
    }
}
