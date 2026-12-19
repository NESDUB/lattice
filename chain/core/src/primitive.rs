//! Basic geometry reusable by later Figma-designed components. Geometry
//! contains no paint, material or camera state.

use crate::geometry::{Bounds, Point};
use crate::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveError {
    InvalidGeometry,
    InvalidRadius,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Geometry {
    Line { start: Point, end: Point },
    Circle { center: Point, radius: f64 },
    RoundedRect { bounds: Bounds, radius: f64 },
    Path(Path),
}

/// Construct through the checked factories and inspect via `geometry`.
#[derive(Debug, Clone, PartialEq)]
pub struct Primitive {
    geometry: Geometry,
    bounds: Bounds,
}

impl Primitive {
    pub fn line(start: Point, end: Point) -> Result<Self, PrimitiveError> {
        let bounds = Bounds::enclosing(start, end).ok_or(PrimitiveError::InvalidGeometry)?;
        Ok(Self {
            geometry: Geometry::Line { start, end },
            bounds,
        })
    }
    pub fn circle(center: Point, radius: f64) -> Result<Self, PrimitiveError> {
        if !radius.is_finite() || radius < 0.0 {
            return Err(PrimitiveError::InvalidRadius);
        }
        let bounds = Bounds::from_corners(
            Point::new(center.x - radius, center.y - radius),
            Point::new(center.x + radius, center.y + radius),
        )
        .ok_or(PrimitiveError::InvalidGeometry)?;
        Ok(Self {
            geometry: Geometry::Circle { center, radius },
            bounds,
        })
    }
    /// A zero radius is a rectangle. A radius of half the shortest side
    /// produces a capsule without requiring a separate geometry algorithm.
    pub fn rounded_rect(bounds: Bounds, radius: f64) -> Result<Self, PrimitiveError> {
        if !radius.is_finite() || radius < 0.0 || radius > bounds.width().min(bounds.height()) * 0.5
        {
            return Err(PrimitiveError::InvalidRadius);
        }
        Ok(Self {
            geometry: Geometry::RoundedRect { bounds, radius },
            bounds,
        })
    }
    pub fn path(path: Path) -> Self {
        Self {
            bounds: path.bounds(),
            geometry: Geometry::Path(path),
        }
    }
    pub fn bounds(&self) -> Bounds {
        self.bounds
    }
    pub fn geometry(&self) -> &Geometry {
        &self.geometry
    }
}
