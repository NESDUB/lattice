//! Rounded paths with analytic line and circular-arc segments. The same path
//! supports drawing, moving indicators, attachment queries and hit testing.

use crate::geometry::{Bounds, Point, Vector};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathError {
    InvalidPoint,
    InvalidRadius,
    TooFewPoints,
    InvalidLength,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Segment {
    Line {
        start: Point,
        end: Point,
    },
    Arc {
        center: Point,
        radius: f64,
        start_angle: f64,
        sweep: f64,
    },
}

impl Segment {
    pub fn length(self) -> f64 {
        match self {
            Self::Line { start, end } => start.distance(end),
            Self::Arc { radius, sweep, .. } => radius * sweep.abs(),
        }
    }
    fn at(self, fraction: f64) -> Point {
        match self {
            Self::Line { start, end } => start.lerp(end, fraction),
            Self::Arc {
                center,
                radius,
                start_angle,
                sweep,
            } => {
                let angle = start_angle + fraction * sweep;
                center + Vector::new(angle.cos(), angle.sin()) * radius
            }
        }
    }
    fn tangent(self, fraction: f64) -> Vector {
        match self {
            Self::Line { start, end } => (end - start).unit().unwrap_or_default(),
            Self::Arc {
                start_angle, sweep, ..
            } => {
                let angle = start_angle + fraction * sweep;
                Vector::new(-angle.sin(), angle.cos()) * sweep.signum()
            }
        }
    }
    fn arc_fraction(angle: f64, start: f64, sweep: f64) -> Option<f64> {
        let travel = ((angle - start) * sweep.signum()).rem_euclid(TAU);
        (travel <= sweep.abs()).then(|| travel / sweep.abs())
    }
    pub(crate) fn bounds(self) -> Option<Bounds> {
        let mut result = Bounds::enclosing(self.at(0.0), self.at(1.0))?;
        if let Self::Arc {
            start_angle, sweep, ..
        } = self
        {
            for angle in [0.0, FRAC_PI_2, PI, PI + FRAC_PI_2] {
                if let Some(fraction) = Self::arc_fraction(angle, start_angle, sweep) {
                    let point = self.at(fraction);
                    result = result.union(Bounds::enclosing(point, point)?)?;
                }
            }
        }
        Some(result)
    }
    fn closest_fraction(self, query: Point) -> f64 {
        match self {
            Self::Line { start, end } => {
                let direction = end - start;
                let length = direction.length();
                ((query - start).dot(direction.unit().unwrap_or_default()) / length).clamp(0.0, 1.0)
            }
            Self::Arc {
                center,
                start_angle,
                sweep,
                ..
            } => {
                let offset = query - center;
                if let Some(f) = Self::arc_fraction(offset.y.atan2(offset.x), start_angle, sweep) {
                    return f;
                }
                if query.distance(self.at(0.0)) <= query.distance(self.at(1.0)) {
                    0.0
                } else {
                    1.0
                }
            }
        }
    }
}

/// Drop exact duplicate points while preserving backtracking and station order.
fn clean(points: &[Point]) -> Result<Vec<Point>, PathError> {
    if points.iter().any(|p| !p.is_finite()) {
        return Err(PathError::InvalidPoint);
    }
    let mut result = points.to_vec();
    result.dedup();
    if result.len() < 2 {
        return Err(PathError::TooFewPoints);
    }
    if result.windows(2).any(|p| !p[0].distance(p[1]).is_finite()) {
        return Err(PathError::InvalidLength);
    }
    Ok(result)
}

/// Preserves every waypoint. A mixed-direction displacement is expanded
/// into an axis-aligned leg followed by an exact 45-degree leg.
pub fn expand_octilinear(points: &[Point]) -> Result<Vec<Point>, PathError> {
    let points = clean(points)?;
    let mut result = vec![points[0]];
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let diagonal = dx.abs().min(dy.abs());
        if diagonal > 0.0 && dx.abs() != dy.abs() {
            let bend = Point::new(b.x - dx.signum() * diagonal, b.y - dy.signum() * diagonal);
            if bend != a && bend != b {
                result.push(bend);
            }
        }
        result.push(b);
    }
    Ok(result)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathSample {
    pub point: Point,
    pub tangent: Vector,
    pub distance: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projection {
    pub sample: PathSample,
    pub separation: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    segments: Vec<Segment>,
    cumulative: Vec<f64>,
    bounds: Bounds,
}

fn push_line(segments: &mut Vec<Segment>, start: Point, end: Point) {
    if start != end {
        segments.push(Segment::Line { start, end });
    }
}

impl Path {
    /// Rounds the supplied octilinear route. Radius is in design units.
    pub fn octilinear(points: &[Point], radius: f64) -> Result<Self, PathError> {
        Self::filleted(&expand_octilinear(points)?, radius)
    }

    /// Each corner uses a circular fillet tangent to both legs. A trim
    /// occupies at most 45% of either adjacent segment so neighboring
    /// fillets cannot overlap. Straight or reversal corners stay sharp.
    pub fn filleted(points: &[Point], radius: f64) -> Result<Self, PathError> {
        if !radius.is_finite() || radius < 0.0 {
            return Err(PathError::InvalidRadius);
        }
        let points = clean(points)?;
        let mut segments = Vec::new();
        let mut cursor = points[0];
        for triple in points.windows(3) {
            let (a, b, c) = (triple[0], triple[1], triple[2]);
            let incoming = (b - a).unit().ok_or(PathError::InvalidLength)?;
            let outgoing = (c - b).unit().ok_or(PathError::InvalidLength)?;
            let turn = incoming.cross(outgoing).atan2(incoming.dot(outgoing));
            if radius == 0.0 || turn.abs() < 1e-10 || PI - turn.abs() < 1e-10 {
                push_line(&mut segments, cursor, b);
                cursor = b;
                continue;
            }
            let tangent_factor = (turn.abs() / 2.0).tan();
            let trim = (radius * tangent_factor)
                .min(a.distance(b) * 0.45)
                .min(b.distance(c) * 0.45);
            let actual_radius = trim / tangent_factor;
            let entry = b - incoming * trim;
            let exit = b + outgoing * trim;
            if actual_radius == 0.0 || entry == b || exit == b {
                push_line(&mut segments, cursor, b);
                cursor = b;
                continue;
            }
            let center = entry + incoming.normal() * (actual_radius * turn.signum());
            let radial = entry - center;
            push_line(&mut segments, cursor, entry);
            segments.push(Segment::Arc {
                center,
                radius: actual_radius,
                start_angle: radial.y.atan2(radial.x),
                sweep: turn,
            });
            cursor = exit;
        }
        push_line(
            &mut segments,
            cursor,
            *points.last().ok_or(PathError::TooFewPoints)?,
        );
        let first = segments.first().ok_or(PathError::TooFewPoints)?;
        let mut bounds = first.bounds().ok_or(PathError::InvalidLength)?;
        let mut cumulative = vec![0.0];
        for &segment in &segments {
            let length = segment.length();
            let next = cumulative.last().copied().unwrap_or(0.0) + length;
            if length <= 0.0 || !next.is_finite() || next <= *cumulative.last().unwrap() {
                return Err(PathError::InvalidLength);
            }
            cumulative.push(next);
            bounds = bounds
                .union(segment.bounds().ok_or(PathError::InvalidLength)?)
                .ok_or(PathError::InvalidLength)?;
        }
        Ok(Self {
            segments,
            cumulative,
            bounds,
        })
    }

    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }
    pub fn length(&self) -> f64 {
        *self.cumulative.last().unwrap()
    }
    pub fn bounds(&self) -> Bounds {
        self.bounds
    }

    /// Finite distance is clamped to the path endpoints. At a sharp vertex
    /// the outgoing tangent is returned (the last endpoint uses incoming).
    pub fn sample(&self, distance: f64) -> Option<PathSample> {
        if !distance.is_finite() {
            return None;
        }
        let distance = distance.clamp(0.0, self.length());
        let index = self
            .cumulative
            .partition_point(|&d| d <= distance)
            .saturating_sub(1)
            .min(self.segments.len() - 1);
        let segment = self.segments[index];
        let fraction = ((distance - self.cumulative[index]) / segment.length()).clamp(0.0, 1.0);
        Some(PathSample {
            point: segment.at(fraction),
            tangent: segment.tangent(fraction),
            distance,
        })
    }
    pub fn sample_fraction(&self, fraction: f64) -> Option<PathSample> {
        if !fraction.is_finite() {
            return None;
        }
        self.sample(fraction.clamp(0.0, 1.0) * self.length())
    }
    /// Nearest point, with ties resolved by earliest distance along the route.
    pub fn project(&self, query: Point) -> Option<Projection> {
        if !query.is_finite() {
            return None;
        }
        let mut best: Option<Projection> = None;
        for (i, &segment) in self.segments.iter().enumerate() {
            let fraction = segment.closest_fraction(query);
            let point = segment.at(fraction);
            let separation = point.distance(query);
            if separation.is_finite() && best.as_ref().is_none_or(|p| separation < p.separation) {
                best = Some(Projection {
                    sample: PathSample {
                        point,
                        tangent: segment.tangent(fraction),
                        distance: self.cumulative[i] + fraction * segment.length(),
                    },
                    separation,
                });
            }
        }
        best
    }
}
