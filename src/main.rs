use anyhow::Result;
use dotenvy::dotenv;
use ntex::web;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod database;
mod cache;
mod models;
mod handlers;
mod middleware;
mod errors;
mod services;

#[cfg(test)]
mod tests;

use config::Config;
use database::Database;
use cache::Cache;

#[ntex::main]
async fn main() -> Result<()> {
    // Load environment variables
    dotenv().ok();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "web_rs=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = Config::from_env()?;
    tracing::info!("Configuration loaded");

    // Initialize database
    let database = Database::new(&config.database_url).await?;
    database.migrate().await?;
    tracing::info!("Database connected and migrated");

    // Initialize cache
    let cache = Cache::new(&config.redis_url).await?;
    tracing::info!("Redis cache connected");

    // Create application state
    let app_state = AppState {
        database,
        cache,
        config: config.clone(),
    };

    tracing::info!("Starting server at {}:{}", config.host, config.port);

    // Start HTTP server
    web::HttpServer::new(move || {
        web::App::new()
            .state(app_state.clone())
            .service(
                web::scope("/api/v1")
                    .service(handlers::auth::auth_routes())
                    .service(handlers::users::user_routes())
                    .service(handlers::health::health_routes())
            )
            .service(handlers::swagger::swagger_routes())
    })
    .bind(format!("{}:{}", config.host, config.port))?
    .run()
    .await?;

    Ok(())
}

#[derive(Clone)]
pub struct AppState {
    pub database: Database,
    pub cache: Cache,
    pub config: Config,
}
