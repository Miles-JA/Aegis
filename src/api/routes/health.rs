use serde_json::{json, Value};
use axum::Json;

pub async fn health_check() -> Json<Value> {

    let role = std::env::var("NODE_ROLE").unwrap_or_else(|_| "unknown".to_string());

    Json(json!({
        "Status": "ok",
        "Node": role,
    }))
}