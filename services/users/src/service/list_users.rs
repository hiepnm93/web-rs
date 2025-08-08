use crate::{
    errors::Error,
    model::UserResponse,
    service::{RequestContext, UsersService},
};
use tracing::instrument;

impl UsersService {
    #[instrument(skip_all)]
    pub async fn list_users(
        &self,
        _ctx: RequestContext,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<UserResponse>, Error> {
        let users = self.repo.list_users(&self.db, limit, offset).await?;
        
        Ok(users.into_iter().map(|u| u.into()).collect())
    }

    #[instrument(skip_all)]
    pub async fn count_users(
        &self,
        _ctx: RequestContext,
    ) -> Result<i64, Error> {
        self.repo.count_users(&self.db).await
    }
}