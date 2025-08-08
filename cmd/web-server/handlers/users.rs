use crate::{middleware::auth::Auth, state::ServerState};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Extension, Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use users_service::{
    CreateUserInput, GetUserInput, RequestContext, UpdateUserInput, UserResponse,
};
use uuid::Uuid;
use utoipa::{ToSchema, IntoParams};

pub fn router(state: Arc<ServerState>) -> Router {
    Router::new()
        .route("/", post(create_user).get(list_users))
        .route("/:id", get(get_user).put(update_user).delete(delete_user))
        .route("/me", get(get_current_user))
        .with_state(state)
}

#[derive(Deserialize, ToSchema, IntoParams)]
pub struct ListUsersQuery {
    #[serde(default = "default_limit")]
    limit: i64,
    #[serde(default)]
    offset: i64,
}

fn default_limit() -> i64 {
    20
}

#[utoipa::path(
    post,
    path = "/api/users",
    tag = "users",
    request_body = CreateUserInput,
    responses(
        (status = 201, description = "User created successfully", body = UserResponse),
        (status = 400, description = "Invalid input", body = ErrorResponse),
        (status = 409, description = "User already exists", body = ErrorResponse)
    )
)]
pub async fn create_user(
    State(state): State<Arc<ServerState>>,
    Json(input): Json<CreateUserInput>,
) -> Result<impl IntoResponse, ErrorResponse> {
    let ctx = RequestContext {
        user_id: None,
        client_ip: None,
    };

    let user = state.users.create_user(ctx, input).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

#[utoipa::path(
    get,
    path = "/api/users/{id}",
    tag = "users",
    params(
        ("id" = Uuid, Path, description = "User ID")
    ),
    security(
        ("bearer" = [])
    ),
    responses(
        (status = 200, description = "User found", body = UserResponse),
        (status = 404, description = "User not found", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    )
)]
pub async fn get_user(
    Extension(auth): Extension<Auth>,
    State(state): State<Arc<ServerState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<UserResponse>, ErrorResponse> {
    let ctx = RequestContext {
        user_id: Some(auth.user_id),
        client_ip: None,
    };

    let user = state.users.get_user(ctx, GetUserInput { id }).await?;
    Ok(Json(user))
}

#[utoipa::path(
    get,
    path = "/api/users/me",
    tag = "users",
    security(
        ("bearer" = [])
    ),
    responses(
        (status = 200, description = "Current user", body = UserResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    )
)]
pub async fn get_current_user(
    Extension(auth): Extension<Auth>,
    State(state): State<Arc<ServerState>>,
) -> Result<Json<UserResponse>, ErrorResponse> {
    let user = state.users.get_user_by_id(auth.user_id).await?;
    Ok(Json(user))
}

#[utoipa::path(
    put,
    path = "/api/users/{id}",
    tag = "users",
    params(
        ("id" = Uuid, Path, description = "User ID")
    ),
    security(
        ("bearer" = [])
    ),
    request_body = UpdateUserInput,
    responses(
        (status = 200, description = "User updated successfully", body = UserResponse),
        (status = 404, description = "User not found", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    )
)]
pub async fn update_user(
    Extension(auth): Extension<Auth>,
    State(state): State<Arc<ServerState>>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateUserInput>,
) -> Result<Json<UserResponse>, ErrorResponse> {
    let ctx = RequestContext {
        user_id: Some(auth.user_id),
        client_ip: None,
    };

    let user = state.users.update_user(ctx, id, input).await?;
    Ok(Json(user))
}

#[utoipa::path(
    delete,
    path = "/api/users/{id}",
    tag = "users",
    params(
        ("id" = Uuid, Path, description = "User ID")
    ),
    security(
        ("bearer" = [])
    ),
    responses(
        (status = 204, description = "User deleted successfully"),
        (status = 404, description = "User not found", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    )
)]
pub async fn delete_user(
    Extension(auth): Extension<Auth>,
    State(state): State<Arc<ServerState>>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ErrorResponse> {
    let ctx = RequestContext {
        user_id: Some(auth.user_id),
        client_ip: None,
    };

    state.users.delete_user(ctx, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/users",
    tag = "users",
    params(
        ListUsersQuery
    ),
    responses(
        (status = 200, description = "List of users", body = Vec<UserResponse>),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse)
    )
)]
pub async fn list_users(
    State(state): State<Arc<ServerState>>,
    Query(params): Query<ListUsersQuery>,
) -> Result<Json<Vec<UserResponse>>, ErrorResponse> {
    let ctx = RequestContext {
        user_id: None,
        client_ip: None,
    };

    let users = state.users.list_users(ctx, params.limit, params.offset).await?;
    Ok(Json(users))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    pub error: String,
}

impl From<users_service::Error> for ErrorResponse {
    fn from(err: users_service::Error) -> Self {
        ErrorResponse {
            error: err.to_string(),
        }
    }
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> axum::response::Response {
        let status = StatusCode::INTERNAL_SERVER_ERROR;
        (status, Json(self)).into_response()
    }
}