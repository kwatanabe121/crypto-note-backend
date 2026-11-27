use axum::{
    body::Body,
    extract::{Request, State},
    http::{Response, header, method},
    middleware::Next,
    response::IntoResponse,
};

use crate::usecase::error::UsecaseError;

pub async fn restrict_origin(
    State(allowed_origin): State<String>,
    req: Request,
    next: Next,
) -> Response<Body> {
    if req.method() == method::Method::POST
        || req.method() == method::Method::PUT
        || req.method() == method::Method::DELETE
        || req.method() == method::Method::PATCH
    {
        match req.headers().get(header::ORIGIN) {
            None => UsecaseError::Forbidden.into_response(),

            Some(origin) => {
                let Ok(origin) = origin.to_str() else {
                    return UsecaseError::Forbidden.into_response();
                };

                if origin.to_string() != allowed_origin {
                    return UsecaseError::Forbidden.into_response();
                }

                next.run(req).await
            }
        }
    } else {
        next.run(req).await
    }
}
