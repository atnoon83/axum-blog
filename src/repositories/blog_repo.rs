use sqlx::{PgPool, query, query_as};
use uuid::Uuid;

use crate::{error::AppError, models::blog::Blog, repositories::Repository};

pub struct BlogRepository {
    pool: PgPool,
}

impl BlogRepository {
    pub fn new(pool: PgPool) -> Self {
        BlogRepository { pool }
    }
}

impl Repository for BlogRepository {
    type Entity = Blog;
    type Error = AppError;

    async fn get_by_id(&self, id: &Uuid) -> Result<Self::Entity, Self::Error> {
        let blog = query_as!(Self::Entity, "SELECT * FROM blogs WHERE id = $1", id)
            .fetch_one(&self.pool)
            .await?;
        Ok(blog)
    }

    async fn create(&self, blog: &Self::Entity) -> Result<Self::Entity, Self::Error> {
        let blog = query_as!(
            Self::Entity,
            "INSERT INTO blogs
        (id, title, content, description, author, created_at,
        updated_at, published, published_at, tags)
        VALUES
        ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING *",
            blog.id,
            blog.title,
            blog.content,
            blog.description,
            blog.author,
            blog.created_at,
            blog.updated_at,
            blog.published,
            blog.published_at,
            &blog.tags,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(blog)
    }

    async fn update(&self, blog: &Self::Entity) -> Result<Self::Entity, Self::Error> {
        let blog = query_as!(
            Self::Entity,
            "UPDATE blogs
        SET title = $2, content = $3, description = $4, author = $5, tags = $6
        WHERE id = $1 RETURNING *",
            blog.id,
            blog.title,
            blog.content,
            blog.description,
            blog.author,
            &blog.tags,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(blog)
    }

    async fn delete(&self, id: &Uuid) -> Result<(), Self::Error> {
        query!("DELETE FROM blogs WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let blogs = query_as!(Self::Entity, "SELECT * FROM blogs")
            .fetch_all(&self.pool)
            .await?;
        Ok(blogs)
    }
}
