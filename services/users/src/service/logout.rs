use crate::{
    errors::Error,
    service::{RequestContext, UsersService},
};
use tracing::instrument;

impl UsersService {
    #[instrument(skip_all)]
    pub async fn logout(
        &self,
        ctx: RequestContext,
    ) -> Result<(), Error> {
        if let Some(user_id) = ctx.user_id {
            self.repo.delete_user_sessions(&self.db, user_id).await?;
            Ok(())
        } else {
            Err(Error::Unauthorized)
        }
    }

    #[instrument(skip_all)]
    pub async fn logout_by_token(
        &self,
        token: &str,
    ) -> Result<(), Error> {
        let session = self.repo.find_session_by_token(&self.db, token).await?;
        self.repo.delete_session(&self.db, session.id).await?;
        Ok(())
    }
}