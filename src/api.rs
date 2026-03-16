use std::sync::Arc;
use axum::{Router,routing::get,extract::State,response::Json};
use tower_http::services::ServeDir;

use crate::tracker::AircraftTracker;
use crate::models::AircraftState;
use crate::metrics;
use crate::health;

pub fn router(tracker: Arc<AircraftTracker>) -> Router {

    Router::new()
        .route("/aircraft", get(get_aircraft))
        .route("/metrics", get(metrics_handler))
        .route("/health", get(health::health))
        .nest_service("/", ServeDir::new("static"))
        .with_state(tracker)
}

async fn get_aircraft(
    State(tracker): State<Arc<AircraftTracker>>
) -> Json<Vec<AircraftState>> {

    Json(tracker.all())
}

async fn metrics_handler() -> String {
    metrics::gather()
}