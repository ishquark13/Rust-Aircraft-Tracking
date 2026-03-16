use dashmap::DashMap;
use nalgebra::Vector4;
use crate::models::AircraftState;
use crate::kalman::KalmanFilter;

pub struct AircraftTracker {

    aircraft: DashMap<String, AircraftState>,
    filters: DashMap<String, KalmanFilter>,
}

impl AircraftTracker {

    pub fn new() -> Self {

        Self {
            aircraft: DashMap::new(),
            filters: DashMap::new(),
        }
    }

    pub fn update(&self, state: AircraftState) {

        let mut filter = self.filters
            .entry(state.icao24.clone())
            .or_insert(KalmanFilter::new(state.lat, state.lon));

        filter.predict();

        let measurement = Vector4::new(
            state.lat,
            state.lon,
            state.velocity,
            state.heading
        );

        filter.update(measurement);

        let mut updated = state.clone();

        updated.lat = filter.x[0];
        updated.lon = filter.x[1];

        self.aircraft.insert(state.icao24.clone(), updated);
    }

    pub fn all(&self) -> Vec<AircraftState> {

        self.aircraft
            .iter()
            .map(|v| v.value().clone())
            .collect()
    }
}