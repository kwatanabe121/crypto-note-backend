use async_trait::async_trait;
use toasty::{Executor, Transaction};
use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        vault::vaults::VaultsRecord,
        view::latest_node_revisions::{
            LatestNodeRevisionsRecord, LatestNodeRevisionsRecordCollection,
        },
    },
    usecase::{
        error::{ApplicationError, DbError, Result, UsecaseError, ValidationError},
        port::persistence::vault::{
            dto::vault_dto::{Vault, VaultStructure},
            vault_repository::{TransactionalVaultRepository, VaultRepository},
        },
    },
};

pub struct ToastyVaultRepository<'a, E: Executor> {
    executor: &'a mut E,
}

impl<'a, E: Executor> ToastyVaultRepository<'a, E> {
    pub fn new(executor: &'a mut E) -> Self {
        Self { executor }
    }
}

#[async_trait]
impl<'a, E: Executor> VaultRepository for ToastyVaultRepository<'a, E> {
    async fn create_vault(
        &mut self,
        vault_id: Uuid,
        owner_user_id: Uuid,
        current_vault_key_id: Uuid,
    ) -> Result<Vault> {
        let vault_record = toasty::create!(VaultsRecord {
            id: vault_id,
            owner_user_id,
            current_vault_key_id
        })
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(vault_record.into())
    }

    async fn get_vault_structure(&mut self, vault_id: Uuid) -> Result<VaultStructure> {
        let latest_revisions_record = LatestNodeRevisionsRecord::filter(
            LatestNodeRevisionsRecord::fields().vault_id().eq(vault_id),
        )
        .exec(self.executor)
        .await
        .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;
        let latest_revisions_collection =
            LatestNodeRevisionsRecordCollection::new(latest_revisions_record);

        let vault_structure = VaultStructure {
            vault_id,
            nodes: latest_revisions_collection.get_children_of(vault_id, None)?,
        };
        Ok(vault_structure)
    }
}

#[async_trait]
impl<'a, 'tx> TransactionalVaultRepository for ToastyVaultRepository<'a, Transaction<'tx>> {
    async fn update_vault(
        &mut self,
        id: Uuid,
        owner_user_id: Option<Uuid>,
        current_vault_key_id: Option<Uuid>,
    ) -> Result<()> {
        // validation check
        if owner_user_id.is_none() && current_vault_key_id.is_none() {
            return Err(UsecaseError::Validation(ValidationError::NothingToUpdate));
        }

        let mut vault_record = VaultsRecord::get_by_id(self.executor, id)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        let mut update = vault_record.update();
        if let Some(owner_user_id) = owner_user_id {
            update.set_owner_user_id(owner_user_id);
        }
        if let Some(current_vault_key_id) = current_vault_key_id {
            update.set_current_vault_key_id(current_vault_key_id);
        }

        update
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(())
    }

    async fn delete_vault(&mut self, id: Uuid) -> Result<()> {
        let vault_record = VaultsRecord::filter_by_id(id)
            .include(VaultsRecord::fields().nodes())
            .get(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        // delete_vaultを呼ぶ前に全ノードを削除してある前提とする
        if vault_record.nodes.get().len() != 0 {
            return Err(UsecaseError::Application(
                ApplicationError::InconsistentData,
            ));
        }

        vault_record
            .delete()
            .exec(self.executor)
            .await
            .map_err(|_| UsecaseError::Db(DbError::QueryFailed))?;

        Ok(())
    }
}
