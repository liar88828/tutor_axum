use std::env;

use axum::{extract::Request, http::header::AUTHORIZATION, middleware::Next, response::Response};
use jsonwebtoken::{DecodingKey, Validation, decode};

use crate::{
    error::AppError,
    models::auth::{Claim, UserContext},
};

pub async fn validate_token(mut req: Request, next: Next) -> Result<Response, AppError> {
    let token = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| AppError::InvalidToken())?;

    let jwt_key = env::var("JWT_SECRET").map_err(|_| AppError::InvalidToken())?;

    let decoding_key =
        DecodingKey::from_secret(jwt_key.as_ref()).map_err(|_| AppError::InvalidToken())?;

    let claim = decode::<Claim>(token, &decoding_key, &Validation::default())
        .map_err(|_| AppError::InvalidToken())?;

    req.extensions_mut().insert(UserContext {
        username: claim.claims.sub,
    });
    Ok(next.run(req).await)
}
