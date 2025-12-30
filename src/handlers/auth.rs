use crate::{
    auth::{AuthBody, AuthClaims},
    error::AppError,
    extractors::user_credentials::UserCredentials,
    state::SharedState,
};
use axum::{Form, Json, extract::State};
use serde::Deserialize;

pub async fn signup_handler(
    State(state): State<SharedState>,
    Form(form): Form<SignupForm>,
) -> Result<Json<AuthBody>, AppError> {
    if form.password != form.confirm_password {
        return Err(AppError::WrongPassword);
    }
    let token = generate_token(
        state,
        UserCredentials {
            username: form.username,
            password: form.password,
        },
    )?;

    Ok(token)
}

pub async fn login_handler(
    State(state): State<SharedState>,
    user_creds: UserCredentials,
) -> Result<Json<AuthBody>, AppError> {
    let token = generate_token(state, user_creds)?;
    Ok(token)
}

pub async fn logout_handler(State(_state): State<SharedState>) -> Result<Json<String>, AppError> {
    todo!("impl later")
}

fn generate_token(
    state: SharedState,
    user_creds: UserCredentials,
) -> Result<Json<AuthBody>, AppError> {
    let username = user_creds.username;
    let claims = AuthClaims::new(username.clone(), username, "blog".to_string(), 180);

    let token = claims
        .generate_token(&state.enc_key)
        .map_err(|err| AppError::Unexpected(err.into()))?;

    Ok(token)
}

#[derive(Deserialize)]
pub struct SignupForm {
    pub username: String,
    pub name: String,
    pub password: String,
    pub confirm_password: String,
}
