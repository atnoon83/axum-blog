use std::{fs, sync::Arc};

use jsonwebtoken::{DecodingKey, EncodingKey};
use sqlx::PgPool;

#[derive(Debug)]
pub struct AppState {
    pub pg_pool: PgPool,
    pub enc_key: EncodingKey,
    pub dec_key: DecodingKey,
}

impl AppState {
    pub async fn try_new(db_url: &str) -> anyhow::Result<SharedState> {
        let pg_pool = PgPool::connect(db_url).await?;
        let private_key = fs::read("keys/ed25519-private.pem")?;
        let public_key = fs::read("keys/ed25519-public.pem")?;
        Ok(Arc::new(Self {
            pg_pool,
            enc_key: EncodingKey::from_ed_pem(&private_key).expect("invalid Ed25519 private key"),
            dec_key: DecodingKey::from_ed_pem(&public_key).expect("invalid Ed25519 public key"),
        }))
    }
}

pub type SharedState = Arc<AppState>;
