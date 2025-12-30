use crate::{models::user::User, repositories::Repository};
use axum::{Json, extract::State};

use crate::{error::AppError, repositories::UserRepo, state::SharedState};

pub async fn get_user_handler(
    State(state): State<SharedState>,
) -> Result<Json<Vec<User>>, AppError> {
    let repo = UserRepo::new(state.pg_pool.clone());
    repo.get_all().await.map(|blogs| Json(blogs))
}
