use async_trait::async_trait;
use chrono::Utc;
use toasty::Executor;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::authentication::{
        chrono_to_jiff, passkeys::PasskeysRecord,
    },
    usecase::{
        error::{DbError, Result, UsecaseError},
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

    async fn get_active_by_credential_id(&mut self, credential_id: ByteArray) -> Result<Passkey> {
        let passkey = PasskeysRecord::filter_by_credential_id(credential_id)
            .filter(PasskeysRecord::fields().revoked_at().is_none())
            .get(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))
            .map(Passkey::try_from)??;

        Ok(passkey)
    }

    async fn update_credential(&mut self, cred_data: PasskeyCredData) -> Result<()> {
        let mut passkey_record =
            PasskeysRecord::get_by_credential_id(self.executor, cred_data.cred_id().to_vec())
                .await
                .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        let cred_data =
            serde_json::to_string(&cred_data).map_err(|_| UsecaseError::InternalServerError)?;
        let now = chrono_to_jiff(&Utc::now());
        passkey_record
            .update()
            .cred_data(cred_data)
            .last_used_at(now)
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(())
    }
}
