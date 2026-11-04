use serde::Deserialize;
use webauthn_rs::prelude::{PublicKeyCredential, RegisterPublicKeyCredential};

/// サインアップ要求リクエストのjson
#[derive(Deserialize)]
pub struct SignupRequestParameter {
    pub email: String,
}

/// サインアップメールアドレス取得リクエストのjson
#[derive(Deserialize)]
pub struct GetSignupEmailRequestParameter {
    pub token: String,
}

/// ログイン開始リクエスト
#[derive(Deserialize)]
pub struct StartLoginRequestParameter {
    pub email: Option<String>,
    #[serde(rename = "userName")]
    pub user_name: Option<String>,
}

/// ログイン完了リクエスト
#[derive(Deserialize)]
pub struct FinishLoginRequestParameter {
    pub token: String,
    pub reg: PublicKeyCredential,
}

/// メール認証時のjson
#[derive(Deserialize)]
pub struct SignupEmailVerifyRequestParameter {
    pub token: String,
    pub email: String,
    #[serde(rename = "userName")]
    pub user_name: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
}

/// サインアップ完了リクエストのjson
#[derive(Deserialize)]
pub struct SignupCompleteRequestParameter {
    pub token: String,
    pub reg: RegisterPublicKeyCredential,
    #[serde(rename = "keyWrap")]
    pub key_wrap: String,
    #[serde(rename = "encryptedPasskeyName")]
    pub encrypted_passkey_name: String,
}
