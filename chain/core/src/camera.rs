//! View state, projection and inverse picking for an unbounded world plane.
//! The target is a world point, not a graph node. No scene is changed by panning,
//! zooming, orbiting, resizing, or selecting a focus depth.
use crate::{
    geometry::{Bounds, Point, Vector},
    spatial::{Orientation, Point3, Vector3},
    viewport::Viewport,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Projection {
    Orthographic,
    Perspective,
}

/// Positive distances from the eye; both endpoints are included.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clip {
    near: f64,
    far: f64,
}
impl Clip {
    pub fn new(near: f64, far: f64) -> Option<Self> {
        (near.is_finite() && far.is_finite() && near > 0. && far > near)
            .then_some(Self { near, far })
    }
    pub fn contains(self, depth: f64) -> bool {
        depth.is_finite() && depth >= self.near && depth <= self.far
    }
    pub fn near(self) -> f64 {
        self.near
    }
    pub fn far(self) -> f64 {
        self.far
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projected {
    pub screen: Point,
    /// Positive optical distance from eye, not semantic or scene z-index.
    pub depth: f64,
    /// Logical pixels per view-plane unit at this depth (not the full projected Jacobian).
    pub scale: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    target: Point3,
    orientation: Orientation,
    projection: Projection,
    distance: f64,
    zoom: f64,
    clip: Clip,
}
impl Camera {
    pub fn new(
        target: Point3,
        orientation: Orientation,
        projection: Projection,
        distance: f64,
        zoom: f64,
        clip: Clip,
    ) -> Option<Self> {
        (target.is_finite()
            && clip.contains(distance)
            && zoom.is_finite()
            && zoom > 0.
            && (distance * zoom).is_finite()
            && distance * zoom > 0.)
            .then_some(Self {
                target,
                orientation,
                projection,
                distance,
                zoom,
                clip,
            })
    }
    pub fn target(self) -> Point3 {
        self.target
    }
    pub fn orientation(self) -> Orientation {
        self.orientation
    }
    pub fn projection(self) -> Projection {
        self.projection
    }
    pub fn distance(self) -> f64 {
        self.distance
    }
    pub fn zoom(self) -> f64 {
        self.zoom
    }
    pub fn clip(self) -> Clip {
        self.clip
    }
    pub fn with_target(self, target: Point3) -> Option<Self> {
        Self::new(
            target,
            self.orientation,
            self.projection,
            self.distance,
            self.zoom,
            self.clip,
        )
    }
    pub fn with_zoom(self, zoom: f64) -> Option<Self> {
        Self::new(
            self.target,
            self.orientation,
            self.projection,
            self.distance,
            zoom,
            self.clip,
        )
    }
    pub fn with_orientation(self, orientation: Orientation) -> Self {
        Self {
            orientation,
            ..self
        }
    }
    pub fn with_projection(self, projection: Projection) -> Self {
        Self { projection, ..self }
    }
    pub fn with_distance(self, distance: f64) -> Option<Self> {
        Self::new(
            self.target,
            self.orientation,
            self.projection,
            distance,
            self.zoom,
            self.clip,
        )
    }
    pub fn depth(self, world: Point3) -> Option<f64> {
        let q = self.orientation.rotate(world - self.target);
        let depth = self.distance - q.z;
        (world.is_finite() && q.is_finite() && depth.is_finite()).then_some(depth)
    }
    /// Unlike viewport containment, clip distance determines projection validity.
    /// Points outside viewport retain their screen coordinates for culling/labels.
    pub fn project(self, viewport: Viewport, world: Point3) -> Option<Projected> {
        let q = self.orientation.rotate(world - self.target);
        let depth = self.distance - q.z;
        if !world.is_finite() || !q.is_finite() || !self.clip.contains(depth) {
            return None;
        }
        let scale = match self.projection {
            Projection::Orthographic => self.zoom,
            Projection::Perspective => self.distance * self.zoom / depth,
        };
        let center = viewport.center();
        let screen = center + Vector::new(q.x * scale, q.y * scale);
        (screen.is_finite() && scale.is_finite() && scale > 0.).then_some(Projected {
            screen,
            depth,
            scale,
        })
    }
    /// Inverse projection onto an explicit world-z plane. Reject rays parallel
    /// to that plane or whose intersection is outside the optical clip interval.
    pub fn screen_to_plane(
        self,
        viewport: Viewport,
        screen: Point,
        plane_z: f64,
    ) -> Option<Point3> {
        if !screen.is_finite() || !plane_z.is_finite() {
            return None;
        }
        let p = screen - viewport.center();
        let (origin, ray) = match self.projection {
            Projection::Perspective => {
                let focal = self.distance * self.zoom;
                (
                    Vector3::new(0., 0., self.distance),
                    Vector3::new(p.x / focal, p.y / focal, -1.),
                )
            }
            Projection::Orthographic => (
                Vector3::new(p.x / self.zoom, p.y / self.zoom, self.distance),
                Vector3::new(0., 0., -1.),
            ),
        };
        let origin = self.target + self.orientation.inverse_rotate(origin);
        let ray = self.orientation.inverse_rotate(ray);
        if !origin.is_finite() || !ray.is_finite() || ray.z.abs() < 1e-12 {
            return None;
        }
        let depth = (plane_z - origin.z) / ray.z;
        if !self.clip.contains(depth) {
            return None;
        }
        let q = origin + ray * depth;
        let result = Point3::new(q.x, q.y, plane_z);
        result.is_finite().then_some(result)
    }
    /// Conservative visible bounds on a world-z plane when all four viewport
    /// corner rays intersect inside the clip range. If a horizon or clip edge
    /// crosses the viewport, return None; adapters must handle partial planes.
    pub fn visible_plane_bounds(self, viewport: Viewport, plane_z: f64) -> Option<Bounds> {
        let corners = [
            Point::ORIGIN,
            Point::new(viewport.width(), 0.),
            Point::new(viewport.width(), viewport.height()),
            Point::new(0., viewport.height()),
        ];
        let first = self.screen_to_plane(viewport, corners[0], plane_z)?;
        let first = Point::new(first.x, first.y);
        let mut bounds = Bounds::enclosing(first, first)?;
        for corner in corners.into_iter().skip(1) {
            let p = self.screen_to_plane(viewport, corner, plane_z)?;
            let p = Point::new(p.x, p.y);
            bounds = bounds.union(Bounds::enclosing(p, p)?)?;
        }
        Some(bounds)
    }
    /// Bring the same picked world point under the new screen position.
    /// Returns None when either screen ray cannot intersect the plane.
    pub fn pan_by(self, viewport: Viewport, from: Point, to: Point, plane_z: f64) -> Option<Self> {
        let a = self.screen_to_plane(viewport, from, plane_z)?;
        let b = self.screen_to_plane(viewport, to, plane_z)?;
        self.with_target(self.target + (a - b))
    }
    /// Change magnification about the cursor without moving its picked world point.
    pub fn zoom_about(
        self,
        viewport: Viewport,
        cursor: Point,
        zoom: f64,
        plane_z: f64,
    ) -> Option<Self> {
        let a = self.screen_to_plane(viewport, cursor, plane_z)?;
        let next = self.with_zoom(zoom)?;
        let b = next.screen_to_plane(viewport, cursor, plane_z)?;
        next.with_target(self.target + (a - b))
    }
    /// Orthographic plan-view fit. Nonzero extents are fitted, a point retains
    /// previous zoom. This resets orientation and projection; it does not move nodes.
    pub fn fit_plan(
        self,
        viewport: Viewport,
        bounds: Bounds,
        plane_z: f64,
        padding: f64,
    ) -> Option<Self> {
        if !plane_z.is_finite() || !padding.is_finite() || padding < 0. {
            return None;
        }
        let w = viewport.width() - 2. * padding;
        let h = viewport.height() - 2. * padding;
        if w <= 0. || h <= 0. {
            return None;
        }
        let mut scale = f64::INFINITY;
        if bounds.width() > 0. {
            scale = scale.min(w / bounds.width());
        }
        if bounds.height() > 0. {
            scale = scale.min(h / bounds.height());
        }
        if bounds.width() == 0. && bounds.height() == 0. {
            scale = self.zoom;
        }
        let center = bounds.center();
        Self::new(
            Point3::new(center.x, center.y, plane_z),
            Orientation::IDENTITY,
            Projection::Orthographic,
            self.distance,
            scale,
            self.clip,
        )
    }
}
