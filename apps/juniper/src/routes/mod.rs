pub mod health;

use axum::Router;

pub fn router() -> Router {
    Router::new().route("/health/live", axum::routing::get(health::live))
}
