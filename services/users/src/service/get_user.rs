use crate::{
    errors::Error,
    model::{GetUserInput, UserResponse},
    service::{RequestContext, UsersService},
};
use tracing::instrument;

impl UsersService {
    #[instrument(skip_all)]
    pub async fn get_user(
        &self,
        ctx: RequestContext,
        input: GetUserInput,
    ) -> Result<UserResponse, Error> {
        if let Some(user_id) = ctx.user_id {
            if user_id != input.id {
                return Err(Error::Unauthorized);
            }
        } else {
            return Err(Error::Unauthorized);
        }

        let user = self.repo.find_user_by_id(&self.db, input.id).await?;

        Ok(user.into())
    }

    #[instrument(skip_all)]
    pub async fn get_user_by_id(
        &self,
        id: uuid::Uuid,
    ) -> Result<UserResponse, Error> {
        let user = self.repo.find_user_by_id(&self.db, id).await?;
        Ok(user.into())
    }
}