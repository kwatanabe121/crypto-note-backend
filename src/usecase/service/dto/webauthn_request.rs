use serde::{Deserialize, Serialize};
use uuid::Uuid;
use webauthn_rs::prelude::{
    CreationChallengeResponse, PasskeyRegistration, PublicKeyCredential,
    RegisterPublicKeyCredential,
};

use crate::usecase::port::persistence::{
    authentication::webauthn_request_repository::WebAuthnRequestToken, dto::ByteArray,
};

/// サインアップリクエストの認証待ちステータスの状態
#[derive(Debug, Serialize, Deserialize)]
pub struct SignupWaitingAuthenticationState {
    pub user_id: Uuid,
    pub email: String,
    pub user_name: String,
    pub display_name: String,
    pub passkey_registration: PasskeyRegistration,
}

/// サインアップリクエスト完了時の状態
#[derive(Debug, Serialize, Deserialize)]
pub struct SignupCompleteState {
    pub user_id: Uuid,
    pub passkey_id: Uuid,
    pub user_master_key_id: Uuid,
    pub user_master_key_wrap_id: Uuid,
}

/// 認証リクエストでのDBに保持する状態
pub type AuthenticationRequestState = webauthn_rs::prelude::PasskeyAuthentication;

/// メール認証時のリクエスト
pub struct VerifyEmailRequest {
    pub token: WebAuthnRequestToken,
    pub email: String,
    pub user_name: String,
    pub display_name: String,
}

/// メール認証時のレスポンス
pub type VerifyEmailResponse = CreationChallengeResponse;

/// サインアップ完了処理のリクエスト
pub struct FinishSignupRequest {
    pub token: WebAuthnRequestToken,
    pub reg: RegisterPublicKeyCredential,
    pub key_wrap: ByteArray,
    pub encrypted_passkey_name: ByteArray,
}

/// パスキー認証完了リクエスト
pub struct FinishAuthenticationRequest {
    pub token: WebAuthnRequestToken,
    pub reg: PublicKeyCredential,
}
