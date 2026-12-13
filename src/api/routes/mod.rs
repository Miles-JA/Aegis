
use axum::{Router, routing::{get, post}};
use sqlx::PgPool;

use crate::services::vault_client::VaultClient;

pub mod status;
pub mod health;
pub mod secrets;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub vault: VaultClient,
}

pub fn create_router(pool: PgPool, vault: VaultClient) -> Router {
    let state = AppState { pool, vault };

    Router::new()
        .route("/health", get(health::health_check))
        .route("/status", get(status::status))
        .route("/secrets", post(secrets::post_secret))
        .route("/secrets/{name}", get(secrets::get_secret))
        .route("/internal/replicate", post(secrets::replicate_secret))
        .with_state(state)
}
