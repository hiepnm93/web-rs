use crate::{config::Config, cache::Cache, models::{Claims, LoginResponse, UserResponse}, errors::{ApiError, ApiResult}};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use uuid::Uuid;

pub struct AuthService<'a> {
    config: &'a Config,
    cache: &'a Cache,
}

impl<'a> AuthService<'a> {
    pub fn new(config: &'a Config, cache: &'a Cache) -> Self {
        Self { config, cache }
    }

    pub fn hash_password(&self, password: &str) -> ApiResult<String> {
        let hashed = hash(password, DEFAULT_COST)?;
        Ok(hashed)
    }

    pub fn verify_password(&self, password: &str, hash: &str) -> ApiResult<bool> {
        let is_valid = verify(password, hash)?;
        Ok(is_valid)
    }

    pub fn generate_token(&self, user_id: Uuid, email: &str) -> ApiResult<String> {
        let now = Utc::now();
        let exp = now + Duration::hours(24); // Token expires in 24 hours

        let claims = Claims {
            sub: user_id,
            email: email.to_string(),
            exp: exp.timestamp() as usize,
            iat: now.timestamp() as usize,
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.config.jwt_secret.as_ref()),
        )?;

        Ok(token)
    }

    pub async fn verify_token(&self, token: &str) -> ApiResult<Claims> {
        let mut validation = Validation::default();
        validation.algorithms = vec![Algorithm::HS256];

        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.config.jwt_secret.as_ref()),
            &validation,
        )?;

        // Check if token is blacklisted in cache
        let mut cache = self.cache.clone();
        let blacklist_key = format!("blacklist:{}", token);
        if cache.exists(&blacklist_key).await? {
            return Err(ApiError::Unauthorized);
        }

        Ok(token_data.claims)
    }

    pub async fn blacklist_token(&self, token: &str, exp: usize) -> ApiResult<()> {
        let mut cache = self.cache.clone();
        let blacklist_key = format!("blacklist:{}", token);
        let now = Utc::now().timestamp() as usize;
        
        if exp > now {
            let ttl = exp - now;
            cache.set(&blacklist_key, &true, Some(ttl as u64)).await?;
        }

        Ok(())
    }

    pub fn create_login_response(&self, token: String, user: UserResponse) -> LoginResponse {
        LoginResponse {
            access_token: token,
            token_type: "Bearer".to_string(),
            expires_in: 86400, // 24 hours in seconds
            user,
        }
    }
}
