use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct User {
    id: String,
    username: String,
    password: String,
    name: String,
}

impl User {
    pub fn new(id: String, username: String, password: String, name: String) -> Self {
        User {
            id,
            username,
            password,
            name,
        }
    }
}
