use crate::{
    errors::Error,
    model::{LoginInput, LoginResponse, Session},
    service::{RequestContext, UsersService},
};
use argon2::{Argon2, PasswordVerifier};
use argon2::password_hash::PasswordHash;
use chrono::{Duration, Utc};
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use tracing::instrument;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
}

impl UsersService {
    #[instrument(skip_all)]
    pub async fn login(
        &self,
        _ctx: RequestContext,
        input: LoginInput,
    ) -> Result<LoginResponse, Error> {
        let user = self.repo.find_user_by_email(&self.db, &input.email).await?;

        let parsed_hash = PasswordHash::new(&user.password_hash)
            .map_err(|e| Error::Internal(format!("Invalid password hash: {}", e)))?;

        Argon2::default()
            .verify_password(input.password.as_bytes(), &parsed_hash)
            .map_err(|_| Error::InvalidCredentials)?;

        if !user.is_active {
            return Err(Error::Unauthorized);
        }

        let now = Utc::now();
        let expires_at = now + Duration::hours(24);
        
        let claims = Claims {
            sub: user.id.to_string(),
            exp: expires_at.timestamp(),
            iat: now.timestamp(),
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_ref()),
        )
        .map_err(|e| Error::TokenError(e.to_string()))?;

        let refresh_token = Uuid::new_v4().to_string();

        let session = Session {
            id: Uuid::new_v4(),
            user_id: user.id,
            token: token.clone(),
            refresh_token: refresh_token.clone(),
            expires_at,
            created_at: now,
        };

        self.repo.create_session(&self.db, &session).await?;

        Ok(LoginResponse {
            user: user.into(),
            access_token: token,
            refresh_token,
        })
    }
}