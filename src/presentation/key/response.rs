use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize)]
pub struct GetUserMasterKeyResponseParameter {
    #[serde(rename = "userMasterKeyId")]
    pub user_master_key_id: Uuid,

    #[serde(rename = "keyWrap")]
    pub key_wrap: String,
}

#[derive(Serialize)]
pub struct GetVaultKeyResponseParameter {
    #[serde(rename = "vaultKeyId")]
    pub vault_key_id: Uuid,

    #[serde(rename = "wrapperUserMasterKeyId")]
    pub wrapper_user_master_key_id: Uuid,

    #[serde(rename = "keyWrap")]
    pub key_wrap: String,

    #[serde(rename = "vaultName")]
    pub vault_name: String,

    #[serde(rename = "signKeySeedWrap")]
    pub sign_key_seed_wrap: String,
}
