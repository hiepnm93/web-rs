use ntex::web::{self, HttpResponse};
use serde_json::json;

/// Health check endpoint
#[utoipa::path(
    get,
    path = "/api/v1/health",
    responses(
        (status = 200, description = "Service is healthy", body = serde_json::Value)
    ),
    tag = "Health"
)]
pub async fn health_check() -> Result<HttpResponse, ntex::web::Error> {
    let response_json = json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "service": "web-rs",
        "version": env!("CARGO_PKG_VERSION")
    });
    Ok(HttpResponse::Ok().json(&response_json))
}

/// Readiness check endpoint
#[utoipa::path(
    get,
    path = "/api/v1/health/ready",
    responses(
        (status = 200, description = "Service is ready", body = serde_json::Value)
    ),
    tag = "Health"
)]
pub async fn readiness_check() -> Result<HttpResponse, ntex::web::Error> {
    // In a real application, you might check database connectivity, external services, etc.
    let response_json = json!({
        "status": "ready",
        "timestamp": chrono::Utc::now().to_rfc3339()
    });
    Ok(HttpResponse::Ok().json(&response_json))
}

pub fn health_routes() -> web::Scope<ntex::web::DefaultError> {
    web::scope("/health")
        .route("", web::get().to(health_check))
        .route("/ready", web::get().to(readiness_check))
}
