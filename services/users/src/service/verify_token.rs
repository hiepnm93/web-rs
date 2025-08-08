use crate::{
    errors::Error,
    service::UsersService,
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use uuid::Uuid;
use tracing::instrument;

use super::login::Claims;

impl UsersService {
    #[instrument(skip_all)]
    pub async fn verify_token(
        &self,
        token: &str,
    ) -> Result<Uuid, Error> {
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_ref()),
            &Validation::default(),
        )
        .map_err(|e| Error::TokenError(e.to_string()))?;

        let user_id = Uuid::parse_str(&token_data.claims.sub)
            .map_err(|e| Error::TokenError(e.to_string()))?;

        let _ = self.repo.find_session_by_token(&self.db, token).await?;

        Ok(user_id)
    }
}