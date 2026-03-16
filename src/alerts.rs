use crate::models::AircraftState;
use geo::{point,HaversineDistance};

pub fn proximity_alert(a:&AircraftState,b:&AircraftState)->Option<f64>{

let p1=point!(x:a.lon,y:a.lat);
let p2=point!(x:b.lon,y:b.lat);

let distance=p1.haversine_distance(&p2);

if distance<5000.0{
Some(distance)
}else{
None
}
}