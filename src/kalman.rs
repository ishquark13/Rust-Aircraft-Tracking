use nalgebra::{Matrix4, Vector4};

pub struct KalmanFilter {
    pub x: Vector4<f64>,
    pub p: Matrix4<f64>,
    pub f: Matrix4<f64>,
    pub q: Matrix4<f64>,
    pub h: Matrix4<f64>,
    pub r: Matrix4<f64>,
}

impl KalmanFilter {

    pub fn new(x: f64, y: f64) -> Self {

        Self {
            x: Vector4::new(x,y,0.0,0.0),
            p: Matrix4::identity() * 1000.0,

            f: Matrix4::new(
                1.0,0.0,1.0,0.0,
                0.0,1.0,0.0,1.0,
                0.0,0.0,1.0,0.0,
                0.0,0.0,0.0,1.0
            ),

            q: Matrix4::identity() * 0.1,
            h: Matrix4::identity(),
            r: Matrix4::identity() * 5.0,
        }
    }

    pub fn predict(&mut self) {
        self.x = self.f * self.x;
        self.p = self.f * self.p * self.f.transpose() + self.q;
    }

    pub fn update(&mut self, z: Vector4<f64>) {

        let y = z - self.h * self.x;

        let s = self.h * self.p * self.h.transpose() + self.r;

        let k = self.p * self.h.transpose() * s.try_inverse().unwrap();

        self.x = self.x + k * y;

        self.p = (Matrix4::identity() - k * self.h) * self.p;
    }
}