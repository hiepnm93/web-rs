use crate::{database::Database, models::{User, CreateUserRequest, UpdateUserRequest, UserResponse}, errors::{ApiError, ApiResult}, services::auth::AuthService};
use uuid::Uuid;

pub struct UserService<'a> {
    database: &'a Database,
    auth_service: &'a AuthService<'a>,
}

impl<'a> UserService<'a> {
    pub fn new(database: &'a Database, auth_service: &'a AuthService<'a>) -> Self {
        Self {
            database,
            auth_service,
        }
    }

    pub async fn create_user(&self, request: CreateUserRequest) -> ApiResult<UserResponse> {
        // Check if user already exists
        let existing_user = sqlx::query("SELECT id FROM users WHERE email = $1 OR username = $2")
            .bind(&request.email)
            .bind(&request.username)
            .fetch_optional(self.database.pool())
            .await?;

        if existing_user.is_some() {
            return Err(ApiError::Validation {
                message: "User with this email or username already exists".to_string(),
            });
        }

        // Hash password
        let password_hash = self.auth_service.hash_password(&request.password)?;

        // Insert user
        let user = sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (email, username, password_hash)
            VALUES ($1, $2, $3)
            RETURNING *
            "#,
        )
        .bind(&request.email)
        .bind(&request.username)
        .bind(&password_hash)
        .fetch_one(self.database.pool())
        .await?;

        Ok(UserResponse::from(user))
    }

    pub async fn get_user_by_id(&self, user_id: Uuid) -> ApiResult<UserResponse> {
        let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(self.database.pool())
            .await?
            .ok_or(ApiError::NotFound)?;

        Ok(UserResponse::from(user))
    }

    pub async fn get_user_by_email(&self, email: &str) -> ApiResult<User> {
        let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
            .bind(email)
            .fetch_optional(self.database.pool())
            .await?
            .ok_or(ApiError::NotFound)?;

        Ok(user)
    }

    pub async fn update_user(&self, user_id: Uuid, request: UpdateUserRequest) -> ApiResult<UserResponse> {
        let mut query_builder = sqlx::QueryBuilder::new("UPDATE users SET updated_at = NOW()");
        let mut has_updates = false;

        if let Some(email) = &request.email {
            query_builder.push(", email = ");
            query_builder.push_bind(email);
            has_updates = true;
        }

        if let Some(username) = &request.username {
            query_builder.push(", username = ");
            query_builder.push_bind(username);
            has_updates = true;
        }

        if let Some(is_active) = request.is_active {
            query_builder.push(", is_active = ");
            query_builder.push_bind(is_active);
            has_updates = true;
        }

        if !has_updates {
            return Err(ApiError::Validation {
                message: "No fields to update".to_string(),
            });
        }

        query_builder.push(" WHERE id = ");
        query_builder.push_bind(user_id);
        query_builder.push(" RETURNING *");

        let user = query_builder
            .build_query_as::<User>()
            .fetch_one(self.database.pool())
            .await?;

        Ok(UserResponse::from(user))
    }

    pub async fn delete_user(&self, user_id: Uuid) -> ApiResult<()> {
        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(user_id)
            .execute(self.database.pool())
            .await?;

        if result.rows_affected() == 0 {
            return Err(ApiError::NotFound);
        }

        Ok(())
    }

    pub async fn list_users(&self, offset: i64, limit: i64) -> ApiResult<Vec<UserResponse>> {
        let users = sqlx::query_as::<_, User>(
            "SELECT * FROM users ORDER BY created_at DESC LIMIT $1 OFFSET $2"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(self.database.pool())
        .await?;

        Ok(users.into_iter().map(UserResponse::from).collect())
    }
}
