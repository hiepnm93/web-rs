use crate::{middleware::auth::Auth, state::ServerState};
use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Extension, Json, Router,
};
use std::sync::Arc;
use users_service::{LoginInput, LoginResponse, RefreshTokenInput, RequestContext, CreateUserInput, UserResponse};

use super::users::ErrorResponse;

pub fn router(state: Arc<ServerState>) -> Router {
    Router::new()
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/register", post(register))
        .route("/refresh", post(refresh_token))
        .with_state(state)
}

#[utoipa::path(
    post,
    path = "/api/auth/login",
    tag = "auth",
    request_body = LoginInput,
    responses(
        (status = 200, description = "Login successful", body = LoginResponse),
        (status = 401, description = "Invalid credentials", body = ErrorResponse)
    )
)]
pub async fn login(
    State(state): State<Arc<ServerState>>,
    Json(input): Json<LoginInput>,
) -> Result<Json<LoginResponse>, ErrorResponse> {
    let ctx = RequestContext {
        user_id: None,
        client_ip: None,
    };

    let response = state.users.login(ctx, input).await?;
    Ok(Json(response))
}

#[utoipa::path(
    post,
    path = "/api/auth/logout",
    tag = "auth",
    security(
        ("bearer" = [])
    ),
    responses(
        (status = 204, description = "Logout successful"),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    )
)]
pub async fn logout(
    Extension(auth): Extension<Auth>,
    State(state): State<Arc<ServerState>>,
) -> Result<StatusCode, ErrorResponse> {
    let ctx = RequestContext {
        user_id: Some(auth.user_id),
        client_ip: None,
    };

    state.users.logout(ctx).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/auth/register",
    tag = "auth",
    request_body = CreateUserInput,
    responses(
        (status = 201, description = "Registration successful", body = UserResponse),
        (status = 400, description = "Invalid input", body = ErrorResponse),
        (status = 409, description = "User already exists", body = ErrorResponse)
    )
)]
pub async fn register(
    State(state): State<Arc<ServerState>>,
    Json(input): Json<users_service::CreateUserInput>,
) -> Result<impl IntoResponse, ErrorResponse> {
    let ctx = RequestContext {
        user_id: None,
        client_ip: None,
    };

    let user = state.users.create_user(ctx, input).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

#[utoipa::path(
    post,
    path = "/api/auth/refresh",
    tag = "auth",
    request_body = RefreshTokenInput,
    responses(
        (status = 200, description = "Token refreshed successfully", body = LoginResponse),
        (status = 401, description = "Invalid refresh token", body = ErrorResponse)
    )
)]
pub async fn refresh_token(
    State(state): State<Arc<ServerState>>,
    Json(input): Json<RefreshTokenInput>,
) -> Result<Json<LoginResponse>, ErrorResponse> {
    let ctx = RequestContext {
        user_id: None,
        client_ip: None,
    };

    let response = state.users.refresh_token(ctx, input).await?;
    Ok(Json(response))
}