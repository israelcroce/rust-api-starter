pub mod server;
pub mod v1;
pub mod v2;
pub mod health;

use axum::Router;
use axum::routing::get;

pub fn router() -> Router {
    Router::new()
        .nest("/v1", v1::router())
        .nest("/v2", v2::router())
        .route("/health", get(health::health_check))
}
