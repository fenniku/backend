use axum::Json;
use serde_json::{Value, json};

/// Returns the server's liveness status.
pub async fn live() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}
