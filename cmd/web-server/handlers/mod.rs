pub mod users;
pub mod auth;
pub mod health;

use crate::state::ServerState;
use axum::{Router, routing::get};
use std::sync::Arc;

pub fn api_router(state: Arc<ServerState>) -> Router {
    Router::new()
        .route("/health", get(health::health_check))
        .nest("/users", users::router(state.clone()))
        .nest("/auth", auth::router(state.clone()))
}