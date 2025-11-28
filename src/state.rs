use std::{ops::Deref, sync::Arc};

use jsonwebtoken::{DecodingKey, EncodingKey};
use sqlx::PgPool;

pub struct AppState {
    pub inner: Arc<AppStateInner>,
}

impl Deref for AppState {
    type Target = AppStateInner;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

pub struct AppStateInner {
    db: PgPool,
    ek: EncodingKey,
    dk: DecodingKey,
}
