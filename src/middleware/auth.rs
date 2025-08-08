use ntex::web::HttpRequest;
use ntex::http::header;
use crate::{AppState, errors::ApiError, models::Claims, services::auth::AuthService};

pub async fn extract_claims(req: &HttpRequest) -> Result<Claims, ApiError> {
    // Extract Authorization header
    let auth_header = req.headers().get(header::AUTHORIZATION)
        .ok_or(ApiError::Unauthorized)?;
    
    let auth_str = auth_header.to_str()
        .map_err(|_| ApiError::Unauthorized)?;
    
    let token = if auth_str.starts_with("Bearer ") {
        &auth_str[7..]
    } else {
        return Err(ApiError::Unauthorized);
    };

    // Get app state from request
    let app_state = req.app_state::<AppState>()
        .ok_or(ApiError::Internal)?;

    let auth_service = AuthService::new(&app_state.config, &app_state.cache);
    let claims = auth_service.verify_token(token).await?;
    Ok(claims)
}

// Helper function to check if a path requires authentication
pub fn requires_auth(path: &str) -> bool {
    !path.starts_with("/api/v1/health") &&
    !path.starts_with("/api/v1/auth/login") &&
    !path.starts_with("/api/v1/auth/register") &&
    !path.starts_with("/api-doc") &&
    !path.starts_with("/swagger")
}
