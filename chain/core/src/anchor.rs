//! Named attachment points with optional tangent direction.

use crate::geometry::{Point, Vector};
use crate::transform::Transform;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorError {
    EmptyId,
    InvalidPosition,
    InvalidDirection,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Anchor {
    id: String,
    point: Point,
    direction: Option<Vector>,
}

impl Anchor {
    pub fn new(
        id: impl Into<String>,
        point: Point,
        direction: Option<Vector>,
    ) -> Result<Self, AnchorError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(AnchorError::EmptyId);
        }
        if !point.is_finite() {
            return Err(AnchorError::InvalidPosition);
        }
        let direction = match direction {
            Some(v) => Some(v.unit().ok_or(AnchorError::InvalidDirection)?),
            None => None,
        };
        Ok(Self {
            id,
            point,
            direction,
        })
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn point(&self) -> Point {
        self.point
    }
    pub fn direction(&self) -> Option<Vector> {
        self.direction
    }
    pub fn transformed(&self, transform: Transform) -> Result<Self, AnchorError> {
        Self::new(
            &self.id,
            transform.point(self.point),
            self.direction.map(|v| transform.vector(v)),
        )
    }
}
