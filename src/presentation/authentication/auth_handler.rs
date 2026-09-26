use axum::{
    Json, Router,
    extract::{Query, State},
    response::IntoResponse,
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

use crate::{
    presentation::authentication::request::{
        GetSignupEmailRequestParameter, SignupCompleteRequestParameter,
        SignupEmailVerifyRequestParameter, SignupRequestParameter,
    },
    usecase::{
        error::{UsecaseError, ValidationError},
        port::service::authentication_service::AuthenticationServiceInterface,
        service::dto::webauthn_request::{FinishSignupRequest, VerifyEmailRequest},
    },
    utility::base64::base64encode,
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
        .with_state(AuthHandlerState {
            authentication_service,
        })
}

async fn get_signup_email<A: AuthenticationServiceInterface>(
    State(mut state): State<AuthHandlerState<A>>,
    Query(req): Query<GetSignupEmailRequestParameter>,
) -> impl IntoResponse {
    let token = URL_SAFE_NO_PAD
        .decode(req.token)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    state.authentication_service.get_signup_email(token).await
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
) -> impl IntoResponse {
    let token = URL_SAFE_NO_PAD
        .decode(req.token)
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

    let response = serde_json::to_string(&response).map_err(|_| UsecaseError::InternalServerError);

    response
}

async fn complete_signup<A: AuthenticationServiceInterface>(
    State(mut state): State<AuthHandlerState<A>>,
    Json(req): Json<SignupCompleteRequestParameter>,
) -> impl IntoResponse {
    let token = URL_SAFE_NO_PAD
        .decode(req.token)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    let reg = req.reg;

    let key_wrap = URL_SAFE_NO_PAD
        .decode(req.key_wrap)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    let encrypted_passkey_name = URL_SAFE_NO_PAD
        .decode(req.encrypted_passkey_name)
        .map_err(|_| UsecaseError::Validation(ValidationError::Bas64DecodeFailed))?;

    state
        .authentication_service
        .finish_signup(FinishSignupRequest {
            token,
            reg,
            key_wrap,
            encrypted_passkey_name,
        })
        .await
        .map(|token| base64encode(token))
}
