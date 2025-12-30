use sqlx::{PgPool, query, query_as};
use uuid::Uuid;

use crate::{error::AppError, models::user::User, repositories::Repository};

pub struct UserRepo {
    pool: PgPool,
}

impl UserRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl Repository for UserRepo {
    type Entity = User;
    type Error = AppError;

    async fn get_by_id(&self, id: &Uuid) -> Result<Self::Entity, Self::Error> {
        let user = query_as!(Self::Entity, "SELECT * FROM users WHERE id = $1", id)
            .fetch_one(&self.pool)
            .await?;
        Ok(user)
    }

    async fn create(&self, user: &Self::Entity) -> Result<Self::Entity, Self::Error> {
        let user = query_as!(
            Self::Entity,
            "INSERT INTO users (id, username, password, name, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6) RETURNING *",
            user.id,
            user.username,
            user.password,
            user.name,
            user.created_at,
            user.updated_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(user)
    }

    async fn update(&self, user: &Self::Entity) -> Result<Self::Entity, Self::Error> {
        let user = query_as!(
            Self::Entity,
            "UPDATE users SET username = $2, password = $3, name = $4, updated_at = $5 WHERE id = $1 RETURNING *",
            user.id,
            user.username,
            user.password,
            user.name,
            user.updated_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(user)
    }

    async fn delete(&self, id: &Uuid) -> Result<(), Self::Error> {
        query!("DELETE FROM users WHERE id = $1", id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let users = query_as!(Self::Entity, "SELECT * FROM users")
            .fetch_all(&self.pool)
            .await?;

        Ok(users)
    }
}
