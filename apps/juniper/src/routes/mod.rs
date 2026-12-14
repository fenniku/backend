pub mod health;

use axum::Router;

pub fn router() -> Router {
    Router::new().route("/api/health/live", axum::routing::get(health::live))
}
