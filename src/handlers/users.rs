use crate::{
    AppState,
    models::{UpdateUserRequest},
    services::{auth::AuthService, user::UserService},
    middleware::auth::extract_claims,
};
use ntex::web::{self, HttpResponse};
use uuid::Uuid;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ListUsersQuery {
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

/// Get current user profile
#[utoipa::path(
    get,
    path = "/api/v1/users/me",
    responses(
        (status = 200, description = "User profile", body = UserResponse),
        (status = 401, description = "Unauthorized")
    ),
    tag = "Users",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn get_me(
    req: web::HttpRequest,
) -> Result<HttpResponse, ntex::web::Error> {
    let app_state = req.app_state::<AppState>().unwrap();
    let claims = extract_claims(&req).await?;

    let auth_service = AuthService::new(&app_state.config, &app_state.cache);
    let user_service = UserService::new(&app_state.database, &auth_service);

    let user = user_service.get_user_by_id(claims.sub).await?;

    Ok(HttpResponse::Ok().json(&user))
}

/// Get user by ID
#[utoipa::path(
    get,
    path = "/api/v1/users/{user_id}",
    params(
        ("user_id" = Uuid, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "User found", body = UserResponse),
        (status = 404, description = "User not found"),
        (status = 401, description = "Unauthorized")
    ),
    tag = "Users",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn get_user_by_id(
    user_id: web::types::Path<Uuid>,
    req: web::HttpRequest,
) -> Result<HttpResponse, ntex::web::Error> {
    let app_state = req.app_state::<AppState>().unwrap();
    // Check authentication
    let _claims = extract_claims(&req).await?;

    let auth_service = AuthService::new(&app_state.config, &app_state.cache);
    let user_service = UserService::new(&app_state.database, &auth_service);

    let user = user_service.get_user_by_id(*user_id).await?;

    Ok(HttpResponse::Ok().json(&user))
}

/// Update current user profile
#[utoipa::path(
    put,
    path = "/api/v1/users/me",
    request_body = UpdateUserRequest,
    responses(
        (status = 200, description = "User updated successfully", body = UserResponse),
        (status = 400, description = "Validation error"),
        (status = 401, description = "Unauthorized")
    ),
    tag = "Users",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn update_me(
    req: web::HttpRequest,
    request: web::types::Json<UpdateUserRequest>,
) -> Result<HttpResponse, ntex::web::Error> {
    let app_state = req.app_state::<AppState>().unwrap();
    let claims = extract_claims(&req).await?;

    let auth_service = AuthService::new(&app_state.config, &app_state.cache);
    let user_service = UserService::new(&app_state.database, &auth_service);

    let user = user_service.update_user(claims.sub, request.into_inner()).await?;

    Ok(HttpResponse::Ok().json(&user))
}

/// Update user by ID
#[utoipa::path(
    put,
    path = "/api/v1/users/{user_id}",
    params(
        ("user_id" = Uuid, Path, description = "User ID")
    ),
    request_body = UpdateUserRequest,
    responses(
        (status = 200, description = "User updated successfully", body = UserResponse),
        (status = 400, description = "Validation error"),
        (status = 404, description = "User not found"),
        (status = 401, description = "Unauthorized")
    ),
    tag = "Users",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn update_user(
    user_id: web::types::Path<Uuid>,
    request: web::types::Json<UpdateUserRequest>,
    req: web::HttpRequest,
) -> Result<HttpResponse, ntex::web::Error> {
    let app_state = req.app_state::<AppState>().unwrap();
    // Check authentication
    let _claims = extract_claims(&req).await?;

    let auth_service = AuthService::new(&app_state.config, &app_state.cache);
    let user_service = UserService::new(&app_state.database, &auth_service);

    let user = user_service.update_user(*user_id, request.into_inner()).await?;

    Ok(HttpResponse::Ok().json(&user))
}

/// Delete user by ID
#[utoipa::path(
    delete,
    path = "/api/v1/users/{user_id}",
    params(
        ("user_id" = Uuid, Path, description = "User ID")
    ),
    responses(
        (status = 204, description = "User deleted successfully"),
        (status = 404, description = "User not found"),
        (status = 401, description = "Unauthorized")
    ),
    tag = "Users",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn delete_user(
    user_id: web::types::Path<Uuid>,
    req: web::HttpRequest,
) -> Result<HttpResponse, ntex::web::Error> {
    let app_state = req.app_state::<AppState>().unwrap();
    // Check authentication
    let _claims = extract_claims(&req).await?;

    let auth_service = AuthService::new(&app_state.config, &app_state.cache);
    let user_service = UserService::new(&app_state.database, &auth_service);

    user_service.delete_user(*user_id).await?;

    Ok(HttpResponse::NoContent().finish())
}

/// List users
#[utoipa::path(
    get,
    path = "/api/v1/users",
    params(
        ("page" = Option<u32>, Query, description = "Page number (default: 1)"),
        ("limit" = Option<u32>, Query, description = "Items per page (default: 10)")
    ),
    responses(
        (status = 200, description = "Users list", body = Vec<UserResponse>),
        (status = 401, description = "Unauthorized")
    ),
    tag = "Users",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn list_users(
    query: web::types::Query<ListUsersQuery>,
    req: web::HttpRequest,
) -> Result<HttpResponse, ntex::web::Error> {
    let app_state = req.app_state::<AppState>().unwrap();
    // Check authentication
    let _claims = extract_claims(&req).await?;

    let auth_service = AuthService::new(&app_state.config, &app_state.cache);
    let user_service = UserService::new(&app_state.database, &auth_service);

    let page = query.page.unwrap_or(1);
    let limit = query.limit.unwrap_or(10);
    let page = std::cmp::max(page, 1) as i64;
    let limit = std::cmp::min(std::cmp::max(limit, 1), 100) as i64;
    let offset = (page - 1) * limit;

    let users = user_service.list_users(offset, limit).await?;

    Ok(HttpResponse::Ok().json(&users))
}

pub fn user_routes() -> web::Scope<ntex::web::DefaultError> {
    web::scope("/users")
        .route("/me", web::get().to(get_me))
        .route("/me", web::put().to(update_me))
        .route("", web::get().to(list_users))
        .route("/{user_id}", web::get().to(get_user_by_id))
        .route("/{user_id}", web::put().to(update_user))
        .route("/{user_id}", web::delete().to(delete_user))
}
