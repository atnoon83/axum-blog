use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Blog {
    id: String,
    title: String,
    content: String,
    description: String,
    author: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    published: bool,
    published_at: Option<DateTime<Utc>>,
    tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Comment {
    id: String,
    blog_id: String,
    parent_id: Option<String>,
    content: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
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
            id: Uuid::new_v4().to_string(),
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
            id: Uuid::new_v4().to_string(),
            blog_id,
            parent_id,
            content,
            created_at: now,
            updated_at: now,
        }
    }
}
