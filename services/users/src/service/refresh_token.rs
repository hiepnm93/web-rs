use crate::{model::{LoginResponse, RefreshTokenInput, UserResponse}, Error};
use super::{RequestContext, UsersService};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use chrono::Utc;

#[derive(Debug, Serialize, Deserialize)]
struct RefreshClaims {
    sub: uuid::Uuid,
    exp: i64,
    iat: i64,
    token_type: String,
}

impl UsersService {
    pub async fn refresh_token(
        &self,
        _ctx: RequestContext,
        input: RefreshTokenInput,
    ) -> Result<LoginResponse, Error> {
        // Decode the refresh token
        let token_data = decode::<RefreshClaims>(
            &input.refresh_token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        ).map_err(|_| Error::Unauthorized)?;

        // Verify it's a refresh token
        if token_data.claims.token_type != "refresh" {
            return Err(Error::Unauthorized);
        }

        let user_id = token_data.claims.sub;

        // Get the user
        let user = self.repo.find_user_by_id(&self.db, user_id).await?;

        // Generate new tokens
        let now = Utc::now();
        let access_exp = (now + chrono::Duration::hours(1)).timestamp();
        let refresh_exp = (now + chrono::Duration::days(7)).timestamp();

        let access_claims = serde_json::json!({
            "sub": user.id,
            "exp": access_exp,
            "iat": now.timestamp(),
            "token_type": "access"
        });

        let refresh_claims = RefreshClaims {
            sub: user.id,
            exp: refresh_exp,
            iat: now.timestamp(),
            token_type: "refresh".to_string(),
        };

        let access_token = encode(
            &Header::default(),
            &access_claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        ).map_err(|e| Error::Internal(e.to_string()))?;

        let new_refresh_token = encode(
            &Header::default(),
            &refresh_claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        ).map_err(|e| Error::Internal(e.to_string()))?;

        Ok(LoginResponse {
            user: UserResponse::from(user),
            access_token,
            refresh_token: new_refresh_token,
        })
    }
}