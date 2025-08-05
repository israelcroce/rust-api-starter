pub mod hello;

use axum::Router;

pub fn router() -> Router {
    Router::new()
        .merge(hello::routes())
}
