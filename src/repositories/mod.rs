use uuid::Uuid;

mod blog_repo;
mod user_repo;

pub use blog_repo::*;
pub use user_repo::*;

pub trait Repository: Send + Sync {
    type Entity: Send + Sync;
    type Error: Send + Sync;

    async fn get_by_id(&self, id: &Uuid) -> Result<Self::Entity, Self::Error>;

    async fn create(&self, entity: &Self::Entity) -> Result<Self::Entity, Self::Error>;

    async fn update(&self, entity: &Self::Entity) -> Result<Self::Entity, Self::Error>;

    async fn delete(&self, id: &Uuid) -> Result<(), Self::Error>;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error>;
}
