use axum::{Router, routing::get, Json};
use serde_json::json;

pub fn routes() -> Router {
    Router::new().route("/hello", get(hello_handler))
}

async fn hello_handler() -> Json<serde_json::Value> {
    Json(json!({ "message": "Hello from v1" }))
}
