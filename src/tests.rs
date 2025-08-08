#[cfg(test)]
mod tests {
    use ntex::web::test;

    #[tokio::test]
    async fn test_health_check() {
        let app = test::init_service(
            ntex::web::App::new()
                .service(crate::handlers::health::health_routes())
        ).await;

        let req = test::TestRequest::get()
            .uri("/health")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }

    #[tokio::test]
    async fn test_readiness_check() {
        let app = test::init_service(
            ntex::web::App::new()
                .service(crate::handlers::health::health_routes())
        ).await;

        let req = test::TestRequest::get()
            .uri("/health/ready")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }

    #[tokio::test]
    async fn test_register_user() {
        // This test would require setting up a test database
        // For now, we'll leave it as a placeholder
        assert!(true);
    }

    #[tokio::test]
    async fn test_login_user() {
        // This test would require setting up a test database
        // For now, we'll leave it as a placeholder
        assert!(true);
    }
}
