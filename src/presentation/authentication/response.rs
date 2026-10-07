use serde::Serialize;

/// サインアップメールアドレス取得APIのレスポンス
#[derive(Serialize)]
pub struct GetSignupEmailResponse {
    pub email: String,
}
