//! World-aligned, on-demand grid. No finite canvas texture or array is stored.
//! Coarsening keeps the same world origin, so panning does not reset the grid.
use crate::geometry::{Bounds, Point};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridError {
    InvalidStep,
    InvalidBudget,
    Unrepresentable,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    step: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct GridSample {
    pub step: f64,
    pub points: Vec<Point>,
}
impl Grid {
    pub fn new(step: f64) -> Result<Self, GridError> {
        if !step.is_finite() || step <= 0. {
            return Err(GridError::InvalidStep);
        }
        Ok(Self { step })
    }
    pub fn step(self) -> f64 {
        self.step
    }
    /// Return grid intersections in inclusive bounds, coarsening by powers of
    /// two to honor a caller-selected budget. The hard cap prevents pathological
    /// memory allocations regardless of viewport or zoom.
    pub fn sample(self, bounds: Bounds, budget: usize) -> Result<GridSample, GridError> {
        if budget == 0 || budget > 1_000_000 {
            return Err(GridError::InvalidBudget);
        }
        let min = bounds.min();
        let max = bounds.max();
        let mut step = self.step;
        // Floating-point indices above 2^53 cannot reliably enumerate neighbors.
        // Coarsen rather than dropping points or accumulating offset error.
        for _ in 0..2100 {
            let a = (min.x / step).ceil();
            let b = (max.x / step).floor();
            let c = (min.y / step).ceil();
            let d = (max.y / step).floor();
            if [a, b, c, d]
                .iter()
                .all(|v| v.is_finite() && v.abs() < 9_007_199_254_740_992.)
            {
                let nx = (b - a + 1.).max(0.);
                let ny = (d - c + 1.).max(0.);
                if nx == 0. || ny == 0. {
                    return Ok(GridSample {
                        step,
                        points: Vec::new(),
                    });
                }
                if nx * ny <= budget as f64 {
                    let nx = nx as usize;
                    let ny = ny as usize;
                    let mut points = Vec::with_capacity(nx * ny);
                    for y in 0..ny {
                        for x in 0..nx {
                            let p = Point::new((a + x as f64) * step, (c + y as f64) * step);
                            if !p.is_finite() {
                                return Err(GridError::Unrepresentable);
                            }
                            // Guard against multiplication roundoff at the edges.
                            if bounds.contains(p) {
                                points.push(p);
                            }
                        }
                    }
                    return Ok(GridSample { step, points });
                }
            }
            step *= 2.;
            if !step.is_finite() {
                break;
            }
        }
        Err(GridError::Unrepresentable)
    }
}
