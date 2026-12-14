use serde::Deserialize;
use uuid::Uuid;
use webauthn_rs_proto::RegisterPublicKeyCredential;

#[derive(Deserialize)]
pub struct FinishPasskeyRegistrationRequestParameter {
    pub token: String,
    pub reg: RegisterPublicKeyCredential,

    #[serde(rename = "userMasterKeyId")]
    pub user_master_key_id: Uuid,

    #[serde(rename = "keyWrap")]
    pub key_wrap: String,

    #[serde(rename = "encryptedPasskeyName")]
    pub encrypted_passkey_name: String,
}
