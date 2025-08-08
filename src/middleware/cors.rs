use ntex_cors::{Cors, CorsFactory};

pub fn cors_middleware() -> CorsFactory<()> {
    Cors::default()
}
