use crate::{
    errors::Error,
    model::{CreateUserInput, User, UserResponse},
    service::{RequestContext, UsersService},
};
use argon2::{Argon2, PasswordHasher};
use argon2::password_hash::{rand_core::OsRng, SaltString};
use chrono::Utc;
use uuid::Uuid;
use validator::Validate;
use tracing::instrument;

impl UsersService {
    #[instrument(skip_all)]
    pub async fn create_user(
        &self,
        _ctx: RequestContext,
        input: CreateUserInput,
    ) -> Result<UserResponse, Error> {
        input.validate()?;

        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(input.password.as_bytes(), &salt)
            .map_err(|e| Error::Internal(format!("Failed to hash password: {}", e)))?
            .to_string();

        let now = Utc::now();
        let user = User {
            id: Uuid::new_v4(),
            email: input.email.to_lowercase(),
            username: input.username,
            password_hash,
            full_name: input.full_name,
            is_active: true,
            is_verified: false,
            created_at: now,
            updated_at: now,
        };

        self.repo.create_user(&self.db, &user).await?;

        Ok(user.into())
    }
}