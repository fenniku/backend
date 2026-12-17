pub mod health;

use axum::Router;

use fenniku_core::state::AppState;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health/live", axum::routing::get(health::live))
        .with_state(state)
}
