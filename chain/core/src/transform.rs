//! Affine transforms are shared by all renderer adapters.

use crate::geometry::{Bounds, Point, Vector};

/// Matrix convention:
/// x' = a*x + c*y + tx, y' = b*x + d*y + ty.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub tx: f64,
    pub ty: f64,
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Transform {
    pub const IDENTITY: Self = Self {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };

    pub fn translation(v: Vector) -> Self {
        Self {
            tx: v.x,
            ty: v.y,
            ..Self::IDENTITY
        }
    }
    pub fn scale(x: f64, y: f64) -> Self {
        Self {
            a: x,
            d: y,
            ..Self::IDENTITY
        }
    }
    pub fn rotation(radians: f64) -> Self {
        let (sin, cos) = radians.sin_cos();
        Self {
            a: cos,
            b: sin,
            c: -sin,
            d: cos,
            ..Self::IDENTITY
        }
    }
    pub fn about(self, pivot: Point) -> Self {
        Self::translation(Vector::new(-pivot.x, -pivot.y))
            .then(self)
            .then(Self::translation(Vector::new(pivot.x, pivot.y)))
    }
    pub fn is_finite(self) -> bool {
        [self.a, self.b, self.c, self.d, self.tx, self.ty]
            .iter()
            .all(|x| x.is_finite())
    }
    pub fn point(self, p: Point) -> Point {
        Point::new(
            self.a * p.x + self.c * p.y + self.tx,
            self.b * p.x + self.d * p.y + self.ty,
        )
    }
    pub fn vector(self, v: Vector) -> Vector {
        Vector::new(self.a * v.x + self.c * v.y, self.b * v.x + self.d * v.y)
    }
    /// First apply self, then next.
    pub fn then(self, next: Self) -> Self {
        Self {
            a: next.a * self.a + next.c * self.b,
            b: next.b * self.a + next.d * self.b,
            c: next.a * self.c + next.c * self.d,
            d: next.b * self.c + next.d * self.d,
            tx: next.a * self.tx + next.c * self.ty + next.tx,
            ty: next.b * self.tx + next.d * self.ty + next.ty,
        }
    }
    pub fn inverse(self) -> Option<Self> {
        let det = self.a * self.d - self.b * self.c;
        if !self.is_finite() || !det.is_finite() || det == 0.0 {
            return None;
        }
        let value = Self {
            a: self.d / det,
            b: -self.b / det,
            c: -self.c / det,
            d: self.a / det,
            tx: (self.c * self.ty - self.d * self.tx) / det,
            ty: (self.b * self.tx - self.a * self.ty) / det,
        };
        value.is_finite().then_some(value)
    }
    /// Conservative axis-aligned bounds of a transformed rectangle.
    pub fn bounds(self, bounds: Bounds) -> Option<Bounds> {
        let min = bounds.min();
        let max = bounds.max();
        let corners = [min, Point::new(min.x, max.y), max, Point::new(max.x, min.y)];
        let mut result = Bounds::enclosing(self.point(min), self.point(min))?;
        for point in corners {
            let mapped = self.point(point);
            result = result.union(Bounds::enclosing(mapped, mapped)?)?;
        }
        Some(result)
    }
}
