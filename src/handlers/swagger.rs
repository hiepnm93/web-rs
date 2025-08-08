use crate::models::{LoginRequest, LoginResponse, CreateUserRequest, UpdateUserRequest, UserResponse};
use ntex::web::{self, HttpResponse};
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::handlers::auth::login,
        crate::handlers::auth::register,
        crate::handlers::auth::logout,
        crate::handlers::users::get_me,
        crate::handlers::users::get_user_by_id,
        crate::handlers::users::update_me,
        crate::handlers::users::update_user,
        crate::handlers::users::delete_user,
        crate::handlers::users::list_users,
        crate::handlers::health::health_check,
        crate::handlers::health::readiness_check,
    ),
    components(
        schemas(LoginRequest, LoginResponse, CreateUserRequest, UpdateUserRequest, UserResponse)
    ),
    tags(
        (name = "Authentication", description = "User authentication endpoints"),
        (name = "Users", description = "User management endpoints"),
        (name = "Health", description = "Service health check endpoints")
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.as_mut().unwrap();
        components.add_security_scheme(
            "bearer_auth",
            utoipa::openapi::security::SecurityScheme::Http(
                utoipa::openapi::security::Http::new(
                    utoipa::openapi::security::HttpAuthScheme::Bearer,
                )
            ),
        );
    }
}

pub fn swagger_routes() -> web::Scope<ntex::web::DefaultError> {
    web::scope("/api-doc")
        .route("/openapi.json", web::get().to(serve_openapi))
        .route("/", web::get().to(serve_swagger_ui))
        .route("/swagger-ui", web::get().to(serve_swagger_ui))
}

async fn serve_openapi() -> Result<HttpResponse, ntex::web::Error> {
    let openapi = ApiDoc::openapi();
    Ok(HttpResponse::Ok()
        .content_type("application/json")
        .json(&openapi))
}

async fn serve_swagger_ui() -> Result<HttpResponse, ntex::web::Error> {
    let html = r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>API Documentation</title>
    <link rel="stylesheet" type="text/css" href="https://unpkg.com/swagger-ui-dist@5.9.0/swagger-ui.css" />
    <style>
        html {
            box-sizing: border-box;
            overflow: -moz-scrollbars-vertical;
            overflow-y: scroll;
        }
        *, *:before, *:after {
            box-sizing: inherit;
        }
        body {
            margin:0;
            background: #fafafa;
        }
    </style>
</head>
<body>
    <div id="swagger-ui"></div>
    <script src="https://unpkg.com/swagger-ui-dist@5.9.0/swagger-ui-bundle.js"></script>
    <script src="https://unpkg.com/swagger-ui-dist@5.9.0/swagger-ui-standalone-preset.js"></script>
    <script>
        window.onload = function() {
            const ui = SwaggerUIBundle({
                url: '/api-doc/openapi.json',
                dom_id: '#swagger-ui',
                deepLinking: true,
                presets: [
                    SwaggerUIBundle.presets.apis,
                    SwaggerUIStandalonePreset
                ],
                plugins: [
                    SwaggerUIBundle.plugins.DownloadUrl
                ],
                layout: "StandaloneLayout"
            });
        };
    </script>
</body>
</html>
    "#;

    Ok(HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(html))
}
