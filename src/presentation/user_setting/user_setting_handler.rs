use axum::{Extension, Json, Router, extract::State, http::StatusCode, routing::post};
use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};
use webauthn_rs_proto::CreationChallengeResponse;

use crate::{
    presentation::user_setting::{
        request::{
            AuthenticatePasskeyRegistrationRequestParameter,
            FinishPasskeyRegistrationRequestParameter,
        },
        response::StartPasskeyRegistrationResponseParameter,
    },
    usecase::{
        error::{UsecaseError, ValidationError},
        port::service::authentication_service::AuthenticationServiceInterface,
        service::dto::{
            user_session::SessionInfo,
            webauthn_request::{
                AuthenticatePasskeyRegistrationRequest, FinishPasskeyRegistrationRequest,
            },
        },
    },
    utility::base64::{base64decode, base64encode},
};

#[derive(Clone)]
struct UserSettingHandlerState<A: AuthenticationServiceInterface> {
    auth_service: A,
}

pub fn create_user_setting_handler<A>(auth_service: A) -> Router
where
    A: AuthenticationServiceInterface + Clone + Send + Sync + 'static,
{
    Router::new()
        .route(
            "/passkey/start_registration",
            post(start_passkey_registration::<A>),
        )
        .route(
            "/passkey/authenticate_registration",
            post(authenticate_passkey_registration::<A>),
        )
        .route(
            "/passkey/finish_registration",
            post(finish_passkey_registration::<A>),
        )
        .with_state(UserSettingHandlerState { auth_service })
}

async fn start_passkey_registration<A: AuthenticationServiceInterface>(
    session_info: Extension<SessionInfo>,
    State(mut state): State<UserSettingHandlerState<A>>,
) -> Result<Json<StartPasskeyRegistrationResponseParameter>, UsecaseError> {
    let (token, request_challenge_response) = state
        .auth_service
        .start_passkey_registration(session_info.user_id)
        .await?;

    Ok(Json(StartPasskeyRegistrationResponseParameter {
        token: base64encode(token),
        request_challenge_response,
    }))
}

async fn authenticate_passkey_registration<A: AuthenticationServiceInterface>(
    State(mut state): State<UserSettingHandlerState<A>>,
    Json(req): Json<AuthenticatePasskeyRegistrationRequestParameter>,
) -> Result<Json<CreationChallengeResponse>, UsecaseError> {
    // base64デコード
    let token = base64decode(req.token)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    let creation_challenge_response = state
        .auth_service
        .authenticate_passkey_registration(AuthenticatePasskeyRegistrationRequest {
            token,
            reg: req.reg,
        })
        .await?;

    Ok(Json(creation_challenge_response))
}

async fn finish_passkey_registration<A: AuthenticationServiceInterface>(
    State(mut state): State<UserSettingHandlerState<A>>,
    jar: CookieJar,
    Json(req): Json<FinishPasskeyRegistrationRequestParameter>,
) -> Result<(CookieJar, StatusCode), UsecaseError> {
    let FinishPasskeyRegistrationRequestParameter {
        token,
        reg,
        user_master_key_id,
        key_wrap,
        encrypted_passkey_name,
    } = req;

    // base64デコード
    let token = base64decode(token)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;
    let key_wrap = base64decode(key_wrap)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;
    let encrypted_passkey_name = base64decode(encrypted_passkey_name)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    // パスキー登録
    let session_token = state
        .auth_service
        .finish_passkey_registration(FinishPasskeyRegistrationRequest {
            token,
            reg,
            user_master_key_id,
            key_wrap,
            encrypted_passkey_name,
        })
        .await?;

    // セッショントークンcookie設定
    let mut cookie = Cookie::build(("session_token", base64encode(session_token)))
        .path("/")
        .http_only(true);
    if !cfg!(debug_assertions) {
        cookie = cookie.secure(true).same_site(SameSite::Lax);
    }

    Ok((jar.add(cookie), StatusCode::NO_CONTENT))
}
