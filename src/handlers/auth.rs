use crate::{
    AppState, 
    models::{LoginRequest, CreateUserRequest}, 
    services::{auth::AuthService, user::UserService},
    errors::ApiError
};
use ntex::web::{self, HttpResponse};
use serde_json::json;

/// Login endpoint
#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = LoginResponse),
        (status = 401, description = "Invalid credentials"),
        (status = 400, description = "Validation error")
    ),
    tag = "Authentication"
)]
pub async fn login(
    req: web::HttpRequest,
    request: web::types::Json<LoginRequest>,
) -> Result<HttpResponse, ntex::web::Error> {
    // Sửa lại lấy state
    let app_state = req.app_state::<AppState>().unwrap();
    let auth_service = AuthService::new(&app_state.config, &app_state.cache);
    let user_service = UserService::new(&app_state.database, &auth_service);

    // Get user by email
    let user = user_service.get_user_by_email(&request.email).await
        .map_err(|_| ApiError::Validation { 
            message: "Invalid email or password".to_string() 
        })?;

    // Verify password
    let is_valid = auth_service.verify_password(&request.password, &user.password_hash)?;
    if !is_valid {
        return Err(ntex::web::Error::from(ApiError::Validation { 
            message: "Invalid email or password".to_string() 
        }));
    }

    // Check if user is active
    if !user.is_active {
        return Err(ntex::web::Error::from(ApiError::Validation { 
            message: "Account is deactivated".to_string() 
        }));
    }

    // Generate token
    let token = auth_service.generate_token(user.id, &user.email)?;

    // Create response
    let response = auth_service.create_login_response(token, user.into());

    Ok(HttpResponse::Ok().json(&response))
}

/// Register endpoint
#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    request_body = CreateUserRequest,
    responses(
        (status = 201, description = "User registered successfully", body = LoginResponse),
        (status = 400, description = "Validation error")
    ),
    tag = "Authentication"
)]
pub async fn register(
    req: web::HttpRequest,
    request: web::types::Json<CreateUserRequest>,
) -> Result<HttpResponse, ntex::web::Error> {
    // Sửa lại lấy state
    let app_state = req.app_state::<AppState>().unwrap();
    let auth_service = AuthService::new(&app_state.config, &app_state.cache);
    let user_service = UserService::new(&app_state.database, &auth_service);

    // Create user
    let user_response = user_service.create_user(request.into_inner()).await?;

    // Generate token
    let token = auth_service.generate_token(user_response.id, &user_response.email)?;

    // Create response
    let response = auth_service.create_login_response(token, user_response);

    Ok(HttpResponse::Created().json(&response))
}

/// Logout endpoint
#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    responses(
        (status = 200, description = "Logout successful"),
        (status = 401, description = "Unauthorized")
    ),
    tag = "Authentication",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn logout(
    req: web::HttpRequest,
) -> Result<HttpResponse, ntex::web::Error> {
    let app_state = req.app_state::<AppState>().unwrap();
    let auth_service = AuthService::new(&app_state.config, &app_state.cache);

    // Extract token from Authorization header
    let auth_header = req.headers().get("Authorization")
        .ok_or(ApiError::Unauthorized)?;
    
    let auth_str = auth_header.to_str()
        .map_err(|_| ApiError::Unauthorized)?;
    
    let token = if auth_str.starts_with("Bearer ") {
        &auth_str[7..]
    } else {
        return Err(ntex::web::Error::from(ApiError::Unauthorized));
    };

    // Get claims to extract expiration time
    let claims = auth_service.verify_token(token).await?;

    // Blacklist the token
    auth_service.blacklist_token(token, claims.exp).await?;

    let response_json = json!({
        "message": "Logout successful"
    });

    Ok(HttpResponse::Ok().json(&response_json))
}

pub fn auth_routes() -> web::Scope<ntex::web::DefaultError> {
    web::scope("/auth")
        .route("/login", web::post().to(login))
        .route("/register", web::post().to(register))
        .route("/logout", web::post().to(logout))
}
