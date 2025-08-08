use crate::{errors::Error, model::Session, repository::{Queryer, UsersRepository}};
use uuid::Uuid;
use tracing::instrument;

impl UsersRepository {
    #[instrument(skip_all)]
    pub async fn create_session<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
        session: &Session,
    ) -> Result<(), Error> {
        const QUERY: &str = "INSERT INTO sessions (id, user_id, token, refresh_token, expires_at, created_at)
            VALUES ($1, $2, $3, $4, $5, $6)";

        sqlx::query(QUERY)
            .bind(session.id)
            .bind(session.user_id)
            .bind(&session.token)
            .bind(&session.refresh_token)
            .bind(session.expires_at)
            .bind(session.created_at)
            .execute(db)
            .await?;

        Ok(())
    }

    #[instrument(skip_all)]
    pub async fn find_session_by_token<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
        token: &str,
    ) -> Result<Session, Error> {
        const QUERY: &str = "SELECT * FROM sessions WHERE token = $1 AND expires_at > NOW()";

        let session = sqlx::query_as::<_, Session>(QUERY)
            .bind(token)
            .fetch_one(db)
            .await?;

        Ok(session)
    }

    #[instrument(skip_all)]
    pub async fn find_session_by_refresh_token<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
        refresh_token: &str,
    ) -> Result<Session, Error> {
        const QUERY: &str = "SELECT * FROM sessions WHERE refresh_token = $1";

        let session = sqlx::query_as::<_, Session>(QUERY)
            .bind(refresh_token)
            .fetch_one(db)
            .await?;

        Ok(session)
    }

    #[instrument(skip_all)]
    pub async fn delete_session<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
        id: Uuid,
    ) -> Result<(), Error> {
        const QUERY: &str = "DELETE FROM sessions WHERE id = $1";

        sqlx::query(QUERY)
            .bind(id)
            .execute(db)
            .await?;

        Ok(())
    }

    #[instrument(skip_all)]
    pub async fn delete_user_sessions<'c, Q: Queryer<'c>>(
        &self,
        db: Q,
        user_id: Uuid,
    ) -> Result<(), Error> {
        const QUERY: &str = "DELETE FROM sessions WHERE user_id = $1";

        sqlx::query(QUERY)
            .bind(user_id)
            .execute(db)
            .await?;

        Ok(())
    }
}