use axum::{
    body::Body,
    extract::{Request, State},
    http::Response,
    middleware::Next,
    response::IntoResponse,
};
use axum_extra::extract::CookieJar;

use crate::{
    usecase::{
        error::{DbError, SessionError, UsecaseError},
        port::service::authentication_service::AuthenticationServiceInterface,
    },
    utility::base64::base64decode,
};

#[derive(Clone)]
pub struct AuthMiddlewareState<A: AuthenticationServiceInterface + Clone> {
    pub auth_service: A,
}

pub async fn require_authenticated<A: AuthenticationServiceInterface + Clone>(
    State(mut state): State<AuthMiddlewareState<A>>,
    mut req: Request,
    next: Next,
) -> Response<Body> {
    // cookieからセッショントークン抽出
    let jar = CookieJar::from_headers(req.headers());
    let session_token = match jar.get("session_token") {
        Some(token) => match base64decode(token.value().to_string()) {
            Ok(token) => token,
            Err(_) => {
                return UsecaseError::Session(SessionError::ConfirmationFailed).into_response();
            }
        },
        None => {
            return UsecaseError::Session(SessionError::ConfirmationFailed).into_response();
        }
    };

    // セッション情報取得
    let session_info = match state.auth_service.get_session_info(session_token).await {
        Ok(session_info) => session_info,
        Err(err) => match err {
            UsecaseError::Db(DbError::RecordNotFound) => {
                return UsecaseError::Session(SessionError::ConfirmationFailed).into_response();
            }
            _ => return err.into_response(),
        },
    };

    // extensionにセッション情報をセット
    req.extensions_mut().insert(session_info);
    let response = next.run(req).await;
    response
}
