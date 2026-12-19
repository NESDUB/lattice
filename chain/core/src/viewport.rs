//! Logical viewport dimensions and the backing-store pixel ratio. Camera math
//! is exclusively in logical pixels, so Retina rendering cannot move a node.
use crate::geometry::{Bounds, Point};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    width: f64,
    height: f64,
    device_pixel_ratio: f64,
}
impl Viewport {
    pub fn new(width: f64, height: f64, device_pixel_ratio: f64) -> Option<Self> {
        if ![width, height, device_pixel_ratio]
            .iter()
            .all(|x| x.is_finite() && *x > 0.)
            || !(width * device_pixel_ratio).is_finite()
            || !(height * device_pixel_ratio).is_finite()
        {
            return None;
        }
        Some(Self {
            width,
            height,
            device_pixel_ratio,
        })
    }
    pub fn width(self) -> f64 {
        self.width
    }
    pub fn height(self) -> f64 {
        self.height
    }
    pub fn device_pixel_ratio(self) -> f64 {
        self.device_pixel_ratio
    }
    pub fn center(self) -> Point {
        Point::new(self.width / 2., self.height / 2.)
    }
    pub fn bounds(self) -> Bounds {
        Bounds::from_xywh(0., 0., self.width, self.height).expect("checked viewport")
    }
    /// Exact logical-to-physical conversion; integer rounding/allocation is an adapter concern.
    pub fn physical_size(self) -> (f64, f64) {
        (
            self.width * self.device_pixel_ratio,
            self.height * self.device_pixel_ratio,
        )
    }
    pub fn physical_point(self, point: Point) -> Option<Point> {
        let p = Point::new(
            point.x * self.device_pixel_ratio,
            point.y * self.device_pixel_ratio,
        );
        p.is_finite().then_some(p)
    }
}
