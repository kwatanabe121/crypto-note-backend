use crate::usecase::error::{ApplicationError, Result, UsecaseError};

/// サインアップリクエストのステータス
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum SignupStatus {
    /// Eメール認証待ち
    WaitingEmailVerification,

    /// Eメール認証済、ユーザ情報とパスキー登録待ち
    WaitingAuthentication,

    /// 完了
    Completed,
}

impl ToString for SignupStatus {
    fn to_string(&self) -> String {
        match self {
            Self::WaitingEmailVerification => String::from("waiting_email_verification"),
            Self::WaitingAuthentication => String::from("waiting_authentication"),
            Self::Completed => String::from("completed"),
        }
    }
}

/// 新規パスキー登録リクエストのステータス
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum RegistrationStatus {
    /// パスキー登録捜査のための認証待ち
    WaitingAuthentication,

    /// パスキー登録待ち
    WaitingRegistration,

    /// 完了
    Completed,
}

impl ToString for RegistrationStatus {
    fn to_string(&self) -> String {
        match self {
            Self::WaitingAuthentication => String::from("waiting_authentication"),
            Self::WaitingRegistration => String::from("waiting_registration"),
            Self::Completed => String::from("completed"),
        }
    }
}

/// 認証リクエストのステータス
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum AuthenticationStatus {
    /// チャレンジ発行済、クライアントからのレスポンス待ち
    Waiting,

    /// 完了
    Completed,
}

impl ToString for AuthenticationStatus {
    fn to_string(&self) -> String {
        match self {
            Self::Waiting => String::from("waiting"),
            Self::Completed => String::from("completed"),
        }
    }
}

/// WebAuthnリクエストの種別とステータス
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum WebAuthnRequestKindAndStatus {
    /// サインアップリクエスト
    Singup(SignupStatus),

    /// 新規パスキー登録リクエスト
    Registration(RegistrationStatus),

    /// 認証リクエスト
    Authentication(AuthenticationStatus),
}

/// サインアップリクエストの初期ステータス
pub const SIGNUP_INITIAL_STATUS: WebAuthnRequestKindAndStatus =
    WebAuthnRequestKindAndStatus::Singup(SignupStatus::WaitingEmailVerification);

/// 新規パスキー登録リクエストの初期ステータス
pub const REGISTRATION_INITIAL_STATUS: WebAuthnRequestKindAndStatus =
    WebAuthnRequestKindAndStatus::Registration(RegistrationStatus::WaitingAuthentication);

/// 認証リクエストの初期ステータス
pub const AUTHENTICATION_INITIAL_STATUS: WebAuthnRequestKindAndStatus =
    WebAuthnRequestKindAndStatus::Authentication(AuthenticationStatus::Waiting);

impl WebAuthnRequestKindAndStatus {
    /// 文字列化
    /// - 返り値: (kind, status)のタプル
    pub fn to_string(&self) -> (String, String) {
        match self {
            WebAuthnRequestKindAndStatus::Singup(status) => {
                (String::from("signup"), status.to_string())
            }
            WebAuthnRequestKindAndStatus::Registration(status) => {
                (String::from("registration"), status.to_string())
            }
            WebAuthnRequestKindAndStatus::Authentication(status) => {
                (String::from("authentication"), status.to_string())
            }
        }
    }

    /// 文字列からenumへ変換
    pub fn from(kind: String, state: String) -> Result<Self> {
        let error = Err(UsecaseError::Application(
            ApplicationError::InconsistentData,
        ));
        match &kind[..] {
            "signup" => match &state[..] {
                "waiting_email_verification" => Ok(WebAuthnRequestKindAndStatus::Singup(
                    SignupStatus::WaitingEmailVerification,
                )),
                "waiting_authentication" => Ok(WebAuthnRequestKindAndStatus::Singup(
                    SignupStatus::WaitingAuthentication,
                )),
                "completed" => Ok(WebAuthnRequestKindAndStatus::Singup(
                    SignupStatus::Completed,
                )),
                _ => error,
            },

            "registration" => match &state[..] {
                "waiting_authentication" => Ok(WebAuthnRequestKindAndStatus::Registration(
                    RegistrationStatus::WaitingAuthentication,
                )),
                "waiting_registration" => Ok(WebAuthnRequestKindAndStatus::Registration(
                    RegistrationStatus::WaitingRegistration,
                )),
                "completed" => Ok(WebAuthnRequestKindAndStatus::Registration(
                    RegistrationStatus::Completed,
                )),
                _ => error,
            },

            "authentication" => match &state[..] {
                "waiting" => Ok(WebAuthnRequestKindAndStatus::Authentication(
                    AuthenticationStatus::Waiting,
                )),
                "completed" => Ok(WebAuthnRequestKindAndStatus::Authentication(
                    AuthenticationStatus::Completed,
                )),
                _ => error,
            },
            _ => error,
        }
    }
}
