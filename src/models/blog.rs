use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Blog {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub description: String,
    pub author: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub published: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Comment {
    pub id: Uuid,
    pub blog_id: String,
    pub parent_id: Option<String>,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Blog {
    pub fn new(
        title: String,
        content: String,
        author: String,
        description: String,
        tags: Vec<String>,
    ) -> Self {
        let now = Utc::now();
        Blog {
            id: Uuid::now_v7(),
            title,
            content,
            description,
            author,
            created_at: now,
            updated_at: now,
            published: false,
            published_at: None,
            tags,
        }
    }
}

impl Comment {
    pub fn new(blog_id: String, content: String, parent_id: Option<String>) -> Self {
        let now = Utc::now();
        Comment {
            id: Uuid::now_v7(),
            blog_id,
            parent_id,
            content,
            created_at: now,
            updated_at: now,
        }
    }
}
