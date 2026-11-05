use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize)]
pub struct GetSessionResponse {
    #[serde(rename = "userId")]
    pub user_id: Uuid,

    #[serde(rename = "passkeyId")]
    pub passkey_id: Uuid,

    #[serde(rename = "passkeyCredId")]
    pub passkey_cred_id: String,
}
