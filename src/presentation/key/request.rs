use serde::Deserialize;

#[derive(Deserialize)]
pub struct GetUserMasterKeyRequestParameter {
    pub passkey_cred_id: String,
}
