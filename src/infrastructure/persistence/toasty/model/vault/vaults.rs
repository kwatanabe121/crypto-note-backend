use uuid::Uuid;

use crate::{
    infrastructure::persistence::toasty::model::{
        authentication::{jiff_to_chrono, users::UsersRecord},
        vault::{nodes::NodesRecord, vault_keys::VaultKeysRecord},
    },
    usecase::{
        error::{Result, UsecaseError},
        port::persistence::vault::dto::vault_dto::{MetadataPayload, NodeStructure, Vault},
    },
};

#[derive(Debug, toasty::Model)]
#[table = "vaults"]
pub struct VaultsRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[index]
    pub owner_user_id: Uuid,

    #[index]
    pub current_vault_key_id: Uuid,

    #[auto]
    pub created_at: jiff::Timestamp,

    #[auto]
    pub updated_at: jiff::Timestamp,

    // relations
    #[belongs_to(key = owner_user_id, references = id)]
    pub owner: toasty::Deferred<UsersRecord>,

    #[belongs_to(key = current_vault_key_id, references = id)]
    pub vault_key: toasty::Deferred<VaultKeysRecord>,

    #[has_many(pair = vault)]
    pub nodes: toasty::Deferred<Vec<NodesRecord>>,
}

impl From<VaultsRecord> for Vault {
    fn from(value: VaultsRecord) -> Self {
        let VaultsRecord {
            id,
            owner_user_id,
            current_vault_key_id,
            created_at,
            updated_at,
            ..
        } = value;

        Self {
            id,
            owner_user_id,
            current_vault_key_id,
            created_at: jiff_to_chrono(&created_at),
            updated_at: jiff_to_chrono(&updated_at),
        }
    }
}

impl VaultsRecord {
    /// 再帰的にノードをたどる (VaultsRecord取得時にmetadata_payloadまでロード済であることを前提とする)
    fn get_children_nodes_of(&self, id: Option<Uuid>) -> Vec<NodeStructure> {
        self.nodes
            .get()
            .iter()
            .filter(|node| match id {
                Some(id) => node.id == id,
                None => true,
            })
            .map(|node| {
                let current_revision = node.current_revision.get();

                let metadata = current_revision.metadata.get();
                let metadata_payloads = metadata
                    .payloads
                    .get()
                    .iter()
                    .map(|payload| MetadataPayload {
                        vault_key_id: payload.vault_key_id,
                        payload: payload.payload.clone(),
                    })
                    .collect::<Vec<MetadataPayload>>();

                let content = current_revision.content.get();
                let content_encryption_vault_key_ids = content
                    .paylods
                    .get()
                    .iter()
                    .map(|payload| payload.vault_key_id)
                    .collect::<Vec<Uuid>>();

                let children = self.get_children_nodes_of(Some(node.id));

                NodeStructure {
                    node_id: node.id,
                    current_revision_id: current_revision.id,
                    current_revision_serial_number: current_revision.serial_number,
                    metadata: metadata_payloads,
                    content_encryption_vault_key_ids,
                    children,
                    created_at: jiff_to_chrono(&node.created_at),
                    updated_at: jiff_to_chrono(&node.updated_at),
                }
            })
            .collect::<Vec<NodeStructure>>()
    }

    /// メタデータペイロードを読み込み不可な場合はfalseを返す
    fn is_metadata_and_contents_payload_unloaded(&self) -> bool {
        if self.nodes.is_unloaded() {
            return true;
        }

        if self
            .nodes
            .get()
            .iter()
            .any(|node| node.current_revision.is_unloaded())
        {
            return true;
        }

        if self
            .nodes
            .get()
            .iter()
            .any(|node| node.current_revision.get().metadata.is_unloaded())
        {
            return true;
        }

        if self.nodes.get().iter().any(|node| {
            node.current_revision
                .get()
                .metadata
                .get()
                .payloads
                .is_unloaded()
        }) {
            return true;
        }

        if self
            .nodes
            .get()
            .iter()
            .any(|node| node.current_revision.get().content.is_unloaded())
        {
            return true;
        }

        if self.nodes.get().iter().any(|node| {
            node.current_revision
                .get()
                .content
                .get()
                .paylods
                .is_unloaded()
        }) {
            return true;
        }

        false
    }

    pub fn get_top_nodes(&self) -> Result<Vec<NodeStructure>> {
        if self.is_metadata_and_contents_payload_unloaded() {
            return Err(UsecaseError::InternalServerError);
        }

        Ok(self.get_children_nodes_of(None))
    }
}
