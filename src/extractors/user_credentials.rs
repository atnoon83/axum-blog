use axum::{
    Form,
    extract::{FromRequest, Request},
    http::{HeaderMap, StatusCode, header},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct UserCredentials {
    pub username: String,
    pub password: String,
}

impl UserCredentials {
    pub fn new(username: String, password: String) -> Self {
        UserCredentials { username, password }
    }
}

impl<S> FromRequest<S> for UserCredentials
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        if let Some(credentials) = parse_basic_auth(req.headers())? {
            return Ok(credentials);
        }

        let Form(payload) = Form::<UserCredentials>::from_request(req, state)
            .await
            .map_err(|_| StatusCode::BAD_REQUEST)?;

        Ok(payload)
    }
}

fn parse_basic_auth(headers: &HeaderMap) -> Result<Option<UserCredentials>, StatusCode> {
    let auth_val = match headers.get(header::AUTHORIZATION) {
        Some(value) => value,
        None => return Ok(None),
    };

    let auth_str = auth_val.to_str().map_err(|_| StatusCode::BAD_REQUEST)?;
    let token = match auth_str.strip_prefix("Basic ") {
        Some(token) => token,
        None => return Ok(None),
    };

    let decoded = STANDARD
        .decode(token)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let credential_str = String::from_utf8(decoded).map_err(|_| StatusCode::BAD_REQUEST)?;
    let (username, password) = credential_str
        .split_once(':')
        .ok_or(StatusCode::BAD_REQUEST)?;

    Ok(Some(UserCredentials::new(username.into(), password.into())))
}
