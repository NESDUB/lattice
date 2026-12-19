//! Fundamental 2D geometry in design-space units.

use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const ORIGIN: Self = Self::new(0.0, 0.0);
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
    pub fn distance(self, other: Self) -> f64 {
        (other - self).length()
    }
    pub fn lerp(self, other: Self, t: f64) -> Self {
        self + (other - self) * t
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector {
    pub x: f64,
    pub y: f64,
}

impl Vector {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }
    pub fn cross(self, other: Self) -> f64 {
        self.x * other.y - self.y * other.x
    }
    pub fn length(self) -> f64 {
        self.x.hypot(self.y)
    }
    pub fn unit(self) -> Option<Self> {
        let length = self.length();
        if !length.is_finite() || length == 0.0 {
            return None;
        }
        Some(Self::new(self.x / length, self.y / length))
    }
    pub fn normal(self) -> Self {
        Self::new(-self.y, self.x)
    }
}

impl Add<Vector> for Point {
    type Output = Self;
    fn add(self, v: Vector) -> Self {
        Self::new(self.x + v.x, self.y + v.y)
    }
}
impl Sub<Point> for Point {
    type Output = Vector;
    fn sub(self, p: Point) -> Vector {
        Vector::new(self.x - p.x, self.y - p.y)
    }
}
impl Sub<Vector> for Point {
    type Output = Self;
    fn sub(self, v: Vector) -> Self {
        Self::new(self.x - v.x, self.y - v.y)
    }
}
impl Add for Vector {
    type Output = Self;
    fn add(self, v: Self) -> Self {
        Self::new(self.x + v.x, self.y + v.y)
    }
}
impl Mul<f64> for Vector {
    type Output = Self;
    fn mul(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s)
    }
}

/// Like the existing TypeScript BoundingBox contract, zero-size bounds are
/// valid, dimensions are nonnegative, and containment includes the boundary.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    min: Point,
    max: Point,
}

impl Bounds {
    pub fn from_xywh(x: f64, y: f64, width: f64, height: f64) -> Option<Self> {
        if width < 0.0 || height < 0.0 || !width.is_finite() || !height.is_finite() {
            return None;
        }
        Self::from_corners(Point::new(x, y), Point::new(x + width, y + height))
    }

    pub fn from_corners(min: Point, max: Point) -> Option<Self> {
        if !min.is_finite()
            || !max.is_finite()
            || max.x < min.x
            || max.y < min.y
            || !(max.x - min.x).is_finite()
            || !(max.y - min.y).is_finite()
        {
            return None;
        }
        Some(Self { min, max })
    }
    pub fn enclosing(a: Point, b: Point) -> Option<Self> {
        if !a.is_finite() || !b.is_finite() {
            return None;
        }
        Self::from_corners(
            Point::new(a.x.min(b.x), a.y.min(b.y)),
            Point::new(a.x.max(b.x), a.y.max(b.y)),
        )
    }
    pub fn min(self) -> Point {
        self.min
    }
    pub fn max(self) -> Point {
        self.max
    }
    pub fn width(self) -> f64 {
        self.max.x - self.min.x
    }
    pub fn height(self) -> f64 {
        self.max.y - self.min.y
    }
    pub fn center(self) -> Point {
        self.min.lerp(self.max, 0.5)
    }
    pub fn contains(self, p: Point) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }
    pub fn union(self, other: Self) -> Option<Self> {
        Self::from_corners(
            Point::new(self.min.x.min(other.min.x), self.min.y.min(other.min.y)),
            Point::new(self.max.x.max(other.max.x), self.max.y.max(other.max.y)),
        )
    }
}
