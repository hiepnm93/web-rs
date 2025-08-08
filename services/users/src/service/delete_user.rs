use crate::{
    errors::Error,
    service::{RequestContext, UsersService},
};
use uuid::Uuid;
use tracing::instrument;

impl UsersService {
    #[instrument(skip_all)]
    pub async fn delete_user(
        &self,
        ctx: RequestContext,
        user_id: Uuid,
    ) -> Result<(), Error> {
        if let Some(ctx_user_id) = ctx.user_id {
            if ctx_user_id != user_id {
                return Err(Error::Unauthorized);
            }
        } else {
            return Err(Error::Unauthorized);
        }

        self.repo.delete_user_sessions(&self.db, user_id).await?;
        self.repo.delete_user(&self.db, user_id).await?;

        Ok(())
    }
}