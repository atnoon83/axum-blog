use crate::repositories::Repository;
use axum::{Json, extract::State};

use crate::{
    error::AppError, models::blog::Blog, repositories::BlogRepository, state::SharedState,
};

pub async fn get_blogs_handler(
    State(state): State<SharedState>,
) -> Result<Json<Vec<Blog>>, AppError> {
    let repo = BlogRepository::new(state.pg_pool.clone());
    repo.get_all().await.map(|blogs| Json(blogs))
}
