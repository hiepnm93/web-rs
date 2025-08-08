use crate::config::Config;
use users_service::{UsersService, UsersRepository};
use sqlx::postgres::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct ServerState {
    pub config: Config,
    pub db: PgPool,
    pub users: Arc<UsersService>,
}

impl ServerState {
    pub async fn new(config: Config) -> anyhow::Result<Self> {
        let db = PgPool::connect(&config.database_url).await?;
        
        sqlx::migrate!("./migrations")
            .run(&db)
            .await?;

        let users_repo = UsersRepository::new();
        let users_service = UsersService::new(
            users_repo,
            db.clone(),
            config.jwt_secret.clone(),
        );

        Ok(ServerState {
            config,
            db,
            users: Arc::new(users_service),
        })
    }
}