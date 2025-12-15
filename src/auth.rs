use std::{
    ops::Deref,
    time::{SystemTime, SystemTimeError, UNIX_EPOCH},
};

use axum::{Json, RequestPartsExt as _, extract::FromRequestParts, http::request::Parts};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use jsonwebtoken::{Algorithm, EncodingKey, Header, Validation, decode, encode, errors::Error};
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{error::AppError, state::AppState};

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthClaims {
    pub name: String,
    pub username: String,
    pub sub: String,
    pub exp: u64,
}

fn generate_token_exp(sec: u64) -> Result<u64, SystemTimeError> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() + sec)
}

impl AuthClaims {
    pub fn new<T: Into<String>>(name: T, username: T, sub: T, exp: u64) -> Self {
        Self {
            name: name.into(),
            username: username.into(),
            sub: sub.into(),
            exp: generate_token_exp(exp).unwrap_or(7200),
        }
    }

    pub fn generate_token(&self, enc_key: &EncodingKey) -> Result<Json<AuthBody>, Error> {
        info!("generating token with key: {:?}", enc_key);
        let token = encode(&Header::new(Algorithm::EdDSA), self, enc_key)?;
        info!("token: {}", token);
        Ok(Json(AuthBody::new(token)))
    }
}

impl<S> FromRequestParts<S> for AuthClaims
where
    S: Send + Sync + Deref<Target = AppState>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        // Extract the token from the authorization header
        let TypedHeader(Authorization(bearer_token)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| AppError::InvalidToken)?;

        let mut validation = Validation::new(Algorithm::EdDSA);
        validation.leeway = 60;
        validation.required_spec_claims = ["name", "username", "sub", "exp"]
            .into_iter()
            .map(String::from)
            .collect();

        let token_data = decode::<AuthClaims>(bearer_token.token(), &state.dec_key, &validation)
            .map_err(|_| AppError::InvalidToken)?;

        Ok(token_data.claims)
    }
}

#[derive(Debug, Serialize)]
pub struct AuthBody {
    access_token: String,
    token_type: String,
}

impl AuthBody {
    pub fn new(access_token: String) -> Self {
        Self {
            access_token,
            token_type: "Bearer".to_string(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct AuthPayload {
    pub client_id: String,
    pub client_secret: String,
}
