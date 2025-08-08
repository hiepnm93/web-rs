use axum::{
    extract::Request,
    http::{header, StatusCode},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

#[derive(Clone)]
pub struct Auth {
    pub user_id: Uuid,
}

pub async fn auth_middleware(
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Extract token as owned String to end immutable borrow before mutable use
    let token = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(|s| s.to_owned());

    if let Some(token) = token {
        // Use a scoped immutable borrow to access state and verify token
        let user_id = {
            let state = req
                .extensions()
                .get::<crate::state::ServerState>()
                .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

            match state.users.verify_token(&token).await {
                Ok(uid) => uid,
                Err(_) => return Err(StatusCode::UNAUTHORIZED),
            }
        };

        // Insert auth info using a separate mutable borrow
        req.extensions_mut().insert(Auth { user_id });
        return Ok(next.run(req).await);
    }

    Err(StatusCode::UNAUTHORIZED)
}