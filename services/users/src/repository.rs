use sqlx::{Executor, Pool, Postgres};

pub mod users;
pub mod sessions;

pub trait Queryer<'c>: Executor<'c, Database = Postgres> {}

impl<'c> Queryer<'c> for &Pool<Postgres> {}
impl<'c> Queryer<'c> for &'c mut sqlx::PgConnection {}

pub struct UsersRepository {}

impl UsersRepository {
    pub fn new() -> Self {
        UsersRepository {}
    }
}