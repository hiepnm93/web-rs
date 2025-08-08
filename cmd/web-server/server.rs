use crate::{config::Config, handlers, middleware, state::ServerState};
use anyhow::Result;
use axum::Router;
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use tracing::info;

pub async fn run(config: Config) -> Result<()> {
    let port = config.port;
    let state = Arc::new(ServerState::new(config).await?);

    let app = create_app(state);

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    info!("Server running on http://0.0.0.0:{}", port);

    axum::serve(listener, app).await?;

    Ok(())
}

pub fn create_app(state: Arc<ServerState>) -> Router {
    Router::new()
        .nest("/api", handlers::api_router(state.clone()))
        .nest("/api-doc", swagger_ui_router())
        .layer(middleware::cors::cors_layer(&state.config.cors_origin))
        .layer(TraceLayer::new_for_http())
}

fn swagger_ui_router() -> Router {
    use axum::routing::get;
    use crate::openapi::{serve_openapi, serve_swagger_ui};
    
    Router::new()
        .route("/openapi.json", get(serve_openapi))
        .route("/", get(serve_swagger_ui))
        .route("/swagger-ui", get(serve_swagger_ui))
}