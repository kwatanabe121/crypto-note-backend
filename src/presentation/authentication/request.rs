use serde::Deserialize;
use webauthn_rs::prelude::RegisterPublicKeyCredential;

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

/// メール認証時のjson
#[derive(Deserialize)]
pub struct SignupEmailVerifyRequestParameter {
    pub token: String,
    pub email: String,
    pub user_name: String,
    pub display_name: String,
}

/// サインアップ完了リクエストのjson
#[derive(Deserialize)]
pub struct SignupCompleteRequestParameter {
    pub token: String,
    pub reg: RegisterPublicKeyCredential,
    pub key_wrap: String,
    pub encrypted_passkey_name: String,
}
