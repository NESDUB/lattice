//! Renderer-independent spatial coordinates and orientation for the canvas.
//! World x is right, y is down, z points toward the viewer. Angles are radians.
//! Orientation applies roll about Z, yaw about Y, then pitch about X, matching
//! the design specimen's fixed-order pose. This is a rigid rotation, not layout.
use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
impl Point3 {
    pub const ORIGIN: Self = Self::new(0., 0., 0.);
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    pub fn is_finite(self) -> bool {
        [self.x, self.y, self.z].iter().all(|v| v.is_finite())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
impl Vector3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    pub fn is_finite(self) -> bool {
        [self.x, self.y, self.z].iter().all(|v| v.is_finite())
    }
}
impl Add<Vector3> for Point3 {
    type Output = Point3;
    fn add(self, v: Vector3) -> Point3 {
        Point3::new(self.x + v.x, self.y + v.y, self.z + v.z)
    }
}
impl Sub<Point3> for Point3 {
    type Output = Vector3;
    fn sub(self, p: Point3) -> Vector3 {
        Vector3::new(self.x - p.x, self.y - p.y, self.z - p.z)
    }
}
impl Mul<f64> for Vector3 {
    type Output = Vector3;
    fn mul(self, t: f64) -> Vector3 {
        Vector3::new(self.x * t, self.y * t, self.z * t)
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Orientation {
    pitch: f64,
    yaw: f64,
    roll: f64,
}
impl Orientation {
    pub const IDENTITY: Self = Self {
        pitch: 0.,
        yaw: 0.,
        roll: 0.,
    };
    /// Restrict tilt to a non-edge-on range in the headless camera. UI presets
    /// may choose a narrower limit.
    pub fn new(pitch: f64, yaw: f64, roll: f64) -> Option<Self> {
        ([pitch, yaw, roll].iter().all(|v| v.is_finite())
            && pitch.abs() < std::f64::consts::FRAC_PI_2
            && yaw.abs() < std::f64::consts::FRAC_PI_2)
            .then_some(Self { pitch, yaw, roll })
    }
    pub fn pitch(self) -> f64 {
        self.pitch
    }
    pub fn yaw(self) -> f64 {
        self.yaw
    }
    pub fn roll(self) -> f64 {
        self.roll
    }
    pub fn rotate(self, v: Vector3) -> Vector3 {
        rotate_x(rotate_y(rotate_z(v, self.roll), self.yaw), self.pitch)
    }
    pub fn inverse_rotate(self, v: Vector3) -> Vector3 {
        rotate_z(rotate_y(rotate_x(v, -self.pitch), -self.yaw), -self.roll)
    }
}
fn rotate_x(v: Vector3, a: f64) -> Vector3 {
    let (s, c) = a.sin_cos();
    Vector3::new(v.x, c * v.y - s * v.z, s * v.y + c * v.z)
}
fn rotate_y(v: Vector3, a: f64) -> Vector3 {
    let (s, c) = a.sin_cos();
    Vector3::new(c * v.x + s * v.z, v.y, -s * v.x + c * v.z)
}
fn rotate_z(v: Vector3, a: f64) -> Vector3 {
    let (s, c) = a.sin_cos();
    Vector3::new(c * v.x - s * v.y, s * v.x + c * v.y, v.z)
}
