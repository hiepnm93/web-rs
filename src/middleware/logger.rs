use ntex::web::HttpRequest;
use std::time::Instant;

pub fn log_request(req: &HttpRequest, start_time: Instant) {
    let method = req.method();
    let path = req.path();
    let duration = start_time.elapsed();
    
    tracing::info!(
        method = %method,
        path = %path,
        duration_ms = duration.as_millis(),
        "Request completed"
    );
}
