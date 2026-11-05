use serde::{Deserialize, Serialize};
use webauthn_rs::prelude::RequestChallengeResponse;

/// サインアップメールアドレス取得APIのレスポンス
#[derive(Serialize)]
pub struct GetSignupEmailResponse {
    pub email: String,
}

/// ログイン開始リクエストのレスポンス
#[derive(Serialize, Deserialize)]
pub struct PostLoginStartResponse {
    pub token: String,
    #[serde(rename = "requestChallengeResponse")]
    pub request_challenge_response: RequestChallengeResponse,
}
