use utoipa::OpenApi;
use axum::{response::Html, Json};
use users_service::{UserResponse, CreateUserInput, UpdateUserInput, LoginInput, LoginResponse, RefreshTokenInput};
use crate::handlers::{health::HealthResponse, users::{ErrorResponse, ListUsersQuery}};

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::handlers::users::create_user,
        crate::handlers::users::get_user,
        crate::handlers::users::get_current_user,
        crate::handlers::users::update_user,
        crate::handlers::users::delete_user,
        crate::handlers::users::list_users,
        crate::handlers::auth::login,
        crate::handlers::auth::logout,
        crate::handlers::auth::register,
        crate::handlers::auth::refresh_token,
        crate::handlers::health::health_check,
    ),
    components(
        schemas(
            UserResponse,
            CreateUserInput,
            UpdateUserInput,
            LoginInput,
            LoginResponse,
            RefreshTokenInput,
            ErrorResponse,
            HealthResponse,
            ListUsersQuery,
        )
    ),
    tags(
        (name = "users", description = "User management endpoints"),
        (name = "auth", description = "Authentication endpoints"),
        (name = "health", description = "Health check endpoints"),
    ),
    info(
        title = "Web RS API",
        version = "1.0.0",
        description = "RESTful API for Web RS application",
        contact(
            name = "API Support",
            email = "support@example.com",
        ),
        license(
            name = "MIT",
        )
    ),
    servers(
        (url = "http://localhost:3000", description = "Local development server"),
        (url = "https://api.example.com", description = "Production server"),
    )
)]
pub struct ApiDoc;

pub async fn serve_openapi() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

pub async fn serve_swagger_ui() -> Html<String> {
    Html(axum_swagger_ui::swagger_ui("/openapi.json"))
}