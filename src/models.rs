use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AircraftState {
    pub icao24: String,
    pub lat: f64,
    pub lon: f64,
    pub velocity: f64,
    pub heading: f64,
    pub altitude: f64,
    pub last_update: u64
}