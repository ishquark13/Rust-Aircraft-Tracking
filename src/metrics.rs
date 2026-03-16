use prometheus::{Encoder,IntGauge,TextEncoder};
use lazy_static::lazy_static;

lazy_static!{
pub static ref AIRCRAFT_COUNT:IntGauge=
IntGauge::new("tracked_aircraft","Tracked aircraft").unwrap();
}

pub fn gather()->String{

let encoder=TextEncoder::new();
let metrics=prometheus::gather();

let mut buffer=Vec::new();

encoder.encode(&metrics,&mut buffer).unwrap();

String::from_utf8(buffer).unwrap()
}