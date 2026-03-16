use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpStream;

use crate::tracker::AircraftTracker;
use crate::models::AircraftState;

pub async fn run_stream_ingest(tracker: Arc<AircraftTracker>) {

    let addr = "feed.adsbexchange.com:30003";

    println!("Connecting to ADS-B stream {}", addr);

    let stream = TcpStream::connect(addr).await.unwrap();

    let reader = BufReader::new(stream);

    let mut lines = reader.lines();

    while let Ok(Some(line)) = lines.next_line().await {

        if let Some(state) = parse_sbs_message(&line) {
            tracker.update(state);
        }
    }
}

fn parse_sbs_message(line: &str) -> Option<AircraftState> {

    let fields: Vec<&str> = line.split(',').collect();

    if fields.len() < 17 {
        return None;
    }

    Some(AircraftState {

        icao24: fields[4].to_string(),

        altitude: fields[11].parse().unwrap_or(0.0),
        velocity: fields[12].parse().unwrap_or(0.0),
        heading: fields[13].parse().unwrap_or(0.0),

        lat: fields[14].parse().ok()?,
        lon: fields[15].parse().ok()?,

        last_update: 0
    })
}