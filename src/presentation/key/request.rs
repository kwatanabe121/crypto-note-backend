use serde::Deserialize;

#[derive(Deserialize)]
pub struct GetUserMasterKeyRequestParameter {
    #[serde(rename = "passkeyCredId")]
    pub passkey_cred_id: String,
}
