use axum::{Router, routing::get};

pub fn router() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
}

async fn root() -> &'static str {
    "welcome to rusttube"
}

async fn health() -> &'static str {
    "healthy"
}
