use crate::{errors::Error, model::User, repository::{Queryer, UsersRepository}};
use chrono::Utc;
use uuid::Uuid;
use tracing::instrument;

impl UsersRepository {
    #[instrument(skip_all)]
    pub async fn create_user<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
        user: &User,
    ) -> Result<(), Error> {
        const QUERY: &str = "INSERT INTO users (id, email, username, password_hash, full_name, is_active, is_verified, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)";

        sqlx::query(QUERY)
            .bind(user.id)
            .bind(&user.email)
            .bind(&user.username)
            .bind(&user.password_hash)
            .bind(&user.full_name)
            .bind(user.is_active)
            .bind(user.is_verified)
            .bind(user.created_at)
            .bind(user.updated_at)
            .execute(db)
            .await?;

        Ok(())
    }

    #[instrument(skip_all)]
    pub async fn find_user_by_id<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
        id: Uuid,
    ) -> Result<User, Error> {
        const QUERY: &str = "SELECT * FROM users WHERE id = $1";

        let user = sqlx::query_as::<_, User>(QUERY)
            .bind(id)
            .fetch_one(db)
            .await?;

        Ok(user)
    }

    #[instrument(skip_all)]
    pub async fn find_user_by_email<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
        email: &str,
    ) -> Result<User, Error> {
        const QUERY: &str = "SELECT * FROM users WHERE email = $1";

        let user = sqlx::query_as::<_, User>(QUERY)
            .bind(email)
            .fetch_one(db)
            .await?;

        Ok(user)
    }

    #[instrument(skip_all)]
    pub async fn find_user_by_username<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
        username: &str,
    ) -> Result<User, Error> {
        const QUERY: &str = "SELECT * FROM users WHERE username = $1";

        let user = sqlx::query_as::<_, User>(QUERY)
            .bind(username)
            .fetch_one(db)
            .await?;

        Ok(user)
    }

    #[instrument(skip_all)]
    pub async fn update_user<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
        id: Uuid,
        full_name: Option<String>,
        is_active: Option<bool>,
    ) -> Result<User, Error> {
        let mut query = String::from("UPDATE users SET updated_at = $1");
        let mut param_count = 1;
        let mut params: Vec<String> = vec![];

        if full_name.is_some() {
            param_count += 1;
            params.push(format!(", full_name = ${}", param_count));
        }

        if is_active.is_some() {
            param_count += 1;
            params.push(format!(", is_active = ${}", param_count));
        }

        query.push_str(&params.join(""));
        param_count += 1;
        query.push_str(&format!(" WHERE id = ${} RETURNING *", param_count));

        let mut q = sqlx::query_as::<_, User>(&query).bind(Utc::now());

        if let Some(name) = full_name {
            q = q.bind(name);
        }

        if let Some(active) = is_active {
            q = q.bind(active);
        }

        q = q.bind(id);

        let user = q.fetch_one(db).await?;

        Ok(user)
    }

    #[instrument(skip_all)]
    pub async fn delete_user<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
        id: Uuid,
    ) -> Result<(), Error> {
        const QUERY: &str = "DELETE FROM users WHERE id = $1";

        sqlx::query(QUERY)
            .bind(id)
            .execute(db)
            .await?;

        Ok(())
    }

    #[instrument(skip_all)]
    pub async fn list_users<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<User>, Error> {
        const QUERY: &str = "SELECT * FROM users ORDER BY created_at DESC LIMIT $1 OFFSET $2";

        let users = sqlx::query_as::<_, User>(QUERY)
            .bind(limit)
            .bind(offset)
            .fetch_all(db)
            .await?;

        Ok(users)
    }

    #[instrument(skip_all)]
    pub async fn count_users<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
    ) -> Result<i64, Error> {
        const QUERY: &str = "SELECT COUNT(*) FROM users";

        let count: (i64,) = sqlx::query_as(QUERY)
            .fetch_one(db)
            .await?;

        Ok(count.0)
    }
}