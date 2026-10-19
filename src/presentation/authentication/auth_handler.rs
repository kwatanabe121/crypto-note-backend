use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};
use webauthn_rs::prelude::{CreationChallengeResponse, RegisterPublicKeyCredential};

use crate::{
    presentation::authentication::{
        request::{
            FinishLoginRequestParameter, GetSignupEmailRequestParameter,
            SignupCompleteRequestParameter, SignupEmailVerifyRequestParameter,
            SignupRequestParameter, StartLoginRequestParameter,
        },
        response::{GetSignupEmailResponse, PostLoginStartResponse},
    },
    usecase::{
        error::{UsecaseError, ValidationError},
        port::{
            persistence::authentication::user_repository::UserIdentifierOption,
            service::authentication_service::AuthenticationServiceInterface,
        },
        service::dto::webauthn_request::{
            FinishAuthenticationRequest, FinishSignupRequest, VerifyEmailRequest,
        },
    },
    utility::base64::{base64decode, base64encode},
};

#[derive(Clone)]
struct AuthHandlerState<A: AuthenticationServiceInterface> {
    pub authentication_service: A,
}

pub fn create_auth_handler<A>(authentication_service: A) -> Router
where
    A: AuthenticationServiceInterface + Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/signup/request", post(request_signup::<A>))
        .route("/signup/get_email", get(get_signup_email::<A>))
        .route("/signup/verify_email", post(verify_email::<A>))
        .route("/signup/complete", post(complete_signup::<A>))
        .route("/login/start", post(start_login::<A>))
        .route("/login/finish", post(finish_login::<A>))
        .with_state(AuthHandlerState {
            authentication_service,
        })
}

async fn get_signup_email<A: AuthenticationServiceInterface>(
    State(mut state): State<AuthHandlerState<A>>,
    Query(req): Query<GetSignupEmailRequestParameter>,
) -> Result<Json<GetSignupEmailResponse>, UsecaseError> {
    let token = base64decode(req.token)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    let email = state.authentication_service.get_signup_email(token).await?;

    let response = GetSignupEmailResponse { email };
    Ok(Json(response))
}

async fn request_signup<A: AuthenticationServiceInterface>(
    State(mut state): State<AuthHandlerState<A>>,
    Json(req): Json<SignupRequestParameter>,
) -> impl IntoResponse {
    state.authentication_service.start_signup(req.email).await
}

async fn verify_email<A: AuthenticationServiceInterface>(
    State(mut state): State<AuthHandlerState<A>>,
    Json(req): Json<SignupEmailVerifyRequestParameter>,
) -> Result<Json<CreationChallengeResponse>, UsecaseError> {
    let token = base64decode(req.token)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    let response = state
        .authentication_service
        .verify_email(VerifyEmailRequest {
            token,
            email: req.email,
            user_name: req.user_name,
            display_name: req.display_name,
        })
        .await?;

    Ok(Json(response))
}

async fn complete_signup<A: AuthenticationServiceInterface>(
    State(mut state): State<AuthHandlerState<A>>,
    jar: CookieJar,
    Json(req): Json<SignupCompleteRequestParameter>,
) -> Result<(CookieJar, StatusCode), UsecaseError> {
    let token = base64decode(req.token)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    let reg = serde_json::from_str::<RegisterPublicKeyCredential>(&req.reg).map_err(|err| {
        tracing::error!("reg: {:?}, err: {:?}", req.reg, err);
        UsecaseError::Validation(ValidationError::InvalidJsonFormat)
    })?;

    let key_wrap = base64decode(req.key_wrap)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    let encrypted_passkey_name = base64decode(req.encrypted_passkey_name)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    let session_token = state
        .authentication_service
        .finish_signup(FinishSignupRequest {
            token,
            reg,
            key_wrap,
            encrypted_passkey_name,
        })
        .await?;

    let mut cookie = Cookie::build(("session_token", base64encode(session_token)))
        .path("/")
        .http_only(true);
    if !cfg!(debug_assertions) {
        cookie = cookie.secure(true).same_site(SameSite::Lax);
    }

    Ok((jar.add(cookie), StatusCode::NO_CONTENT))
}

async fn start_login<A: AuthenticationServiceInterface>(
    State(mut state): State<AuthHandlerState<A>>,
    Json(req): Json<StartLoginRequestParameter>,
) -> impl IntoResponse {
    let option = match (req.email, req.user_name) {
        (Some(email), None) => UserIdentifierOption::Email(email),
        (None, Some(user_name)) => UserIdentifierOption::UserName(user_name),
        (None, None) | (Some(_), Some(_)) => {
            return Err(UsecaseError::Validation(
                ValidationError::InvalidRequestParameter,
            ));
        }
    };

    let (token, request_challenge_response) = state
        .authentication_service
        .start_authentication(option)
        .await?;

    let response = Json(PostLoginStartResponse {
        token: base64encode(token),
        request_challenge_response,
    });

    Ok(response)
}

async fn finish_login<A: AuthenticationServiceInterface>(
    State(mut state): State<AuthHandlerState<A>>,
    jar: CookieJar,
    Json(req): Json<FinishLoginRequestParameter>,
) -> Result<(CookieJar, StatusCode), UsecaseError> {
    let FinishLoginRequestParameter { token, reg } = req;
    let token = base64decode(token)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    let session_token = state
        .authentication_service
        .finish_authentication(FinishAuthenticationRequest { token, reg })
        .await?;

    let mut cookie = Cookie::build(("session_token", base64encode(session_token)))
        .path("/")
        .http_only(true);
    if !cfg!(debug_assertions) {
        cookie = cookie.secure(true).same_site(SameSite::Lax);
    }

    Ok((jar.add(cookie), StatusCode::NO_CONTENT))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod test_data;
