use serde::{Deserialize, Serialize};
use uuid::Uuid;
use webauthn_rs::prelude::{
    CreationChallengeResponse, PasskeyAuthentication, PasskeyRegistration, PublicKeyCredential,
    RegisterPublicKeyCredential,
};
use webauthn_rs_proto::RequestChallengeResponse;

use crate::usecase::port::persistence::{
    authentication::webauthn_request_repository::WebAuthnRequestToken, dto::ByteArray,
};

/// サインアップリクエストの認証待ちステータスの状態
#[derive(Debug, Serialize, Deserialize)]
pub struct SignupWaitingAuthenticationState {
    pub user_id: Uuid,
    pub email: String,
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

/// パスキー登録リクエストの認証待ちステート
#[derive(Debug, Serialize, Deserialize)]
pub struct PasskeyRegistrationWaitingAuthenticationState {
    pub user_id: Uuid,
    pub email: String,
    pub passkey_authentication: PasskeyAuthentication,
}

/// パスキー登録リクエストの登録待ちステート
pub type PasskeyRegistrationRequestState = SignupWaitingAuthenticationState;

/// パスキー登録リクエストの完了ステート
pub type PasskeyRegistrationCompleteState = SignupCompleteState;

/// メール認証時のリクエスト
pub struct VerifyEmailRequest {
    pub token: WebAuthnRequestToken,
    pub email: String,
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

/// パスキー追加開始APIのレスポンス
pub type StartPasskeyRegistrationResponse = RequestChallengeResponse;

/// パスキー追加処理認証APIのレスポンス
pub type AuthenticatePasskeyRegistrationResponse = CreationChallengeResponse;

/// パスキー追加処理認証APIのリクエスト
pub type AuthenticatePasskeyRegistrationRequest = FinishAuthenticationRequest;

/// パスキー追加完了APIのリクエスト
pub struct FinishPasskeyRegistrationRequest {
    pub token: WebAuthnRequestToken,
    pub reg: RegisterPublicKeyCredential,
    pub user_master_key_id: Uuid,
    pub key_wrap: ByteArray,
    pub encrypted_passkey_name: ByteArray,
}
