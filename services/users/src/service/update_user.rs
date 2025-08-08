use crate::{
    errors::Error,
    model::{UpdateUserInput, UserResponse},
    service::{RequestContext, UsersService},
};
use uuid::Uuid;
use tracing::instrument;

impl UsersService {
    #[instrument(skip_all)]
    pub async fn update_user(
        &self,
        ctx: RequestContext,
        user_id: Uuid,
        input: UpdateUserInput,
    ) -> Result<UserResponse, Error> {
        if let Some(ctx_user_id) = ctx.user_id {
            if ctx_user_id != user_id {
                return Err(Error::Unauthorized);
            }
        } else {
            return Err(Error::Unauthorized);
        }

        let user = self.repo.update_user(
            &self.db,
            user_id,
            input.full_name,
            input.is_active,
        ).await?;

        Ok(user.into())
    }
}