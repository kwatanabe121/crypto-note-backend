use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct GetUserMasterKeyRequestParameter {
    #[serde(rename = "passkeyCredId")]
    pub passkey_cred_id: String,
}

#[derive(Deserialize)]
pub struct GetVaultKeyRequestParameter {
    #[serde(rename = "vaultKeyId")]
    pub vault_key_id: Uuid,
}
