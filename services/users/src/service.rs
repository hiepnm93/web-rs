use crate::repository::UsersRepository;
use sqlx::{Pool, Postgres};

pub mod create_user;
pub mod get_user;
pub mod update_user;
pub mod delete_user;
pub mod list_users;
pub mod login;
pub mod logout;
pub mod verify_token;
pub mod refresh_token;

#[derive(Clone)]
pub struct RequestContext {
    pub user_id: Option<uuid::Uuid>,
    pub client_ip: Option<String>,
}

pub struct UsersService {
    pub repo: UsersRepository,
    pub db: Pool<Postgres>,
    pub jwt_secret: String,
}

impl UsersService {
    pub fn new(
        repo: UsersRepository,
        db: Pool<Postgres>,
        jwt_secret: String,
    ) -> UsersService {
        UsersService {
            repo,
            db,
            jwt_secret,
        }
    }
}