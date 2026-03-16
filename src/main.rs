mod stream_ingest;
mod tracker;
mod models;
mod api;
mod alerts;
mod metrics;
mod health;
mod kalman;

use std::sync::Arc;
use tracker::AircraftTracker;

#[tokio::main]
async fn main() {

    tracing_subscriber::fmt::init();

    let tracker = Arc::new(AircraftTracker::new());

    let ingest_tracker = tracker.clone();

    tokio::spawn(async move {
        stream_ingest::run_stream_ingest(ingest_tracker).await;
    });

    let app = api::router(tracker);

    let addr = "0.0.0.0:8080".parse().unwrap();

    println!("Server running at http://{}", addr);

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}