//! Optical focus is independent of semantic focus and hit testing. The result
//! is a logical-pixel blur radius, not a shader, raster effect or accessibility rule.
use crate::{camera::Camera, spatial::Point3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Focus {
    enabled: bool,
    depth: f64,
    sharp_half_width: f64,
    falloff: f64,
    max_blur_px: f64,
}
impl Focus {
    pub fn new(
        enabled: bool,
        depth: f64,
        sharp_half_width: f64,
        falloff: f64,
        max_blur_px: f64,
    ) -> Option<Self> {
        (depth.is_finite()
            && depth > 0.
            && sharp_half_width.is_finite()
            && sharp_half_width >= 0.
            && falloff.is_finite()
            && falloff > 0.
            && max_blur_px.is_finite()
            && max_blur_px >= 0.)
            .then_some(Self {
                enabled,
                depth,
                sharp_half_width,
                falloff,
                max_blur_px,
            })
    }
    pub fn depth(self) -> f64 {
        self.depth
    }
    pub fn enabled(self) -> bool {
        self.enabled
    }
    /// Explicitly refocus on a world point; never infer optics from graph state.
    pub fn at_point(self, camera: Camera, point: Point3) -> Option<Self> {
        let depth = camera.depth(point)?;
        if !camera.clip().contains(depth) {
            return None;
        }
        Self::new(
            self.enabled,
            depth,
            self.sharp_half_width,
            self.falloff,
            self.max_blur_px,
        )
    }
    /// Smoothstep from the sharp slab to maximum blur. Front and back are
    /// symmetric in optical depth. Disabled focus is exactly sharp.
    pub fn blur_at_depth(self, depth: f64) -> Option<f64> {
        if !depth.is_finite() || depth <= 0. {
            return None;
        }
        if !self.enabled {
            return Some(0.);
        }
        let t = ((depth - self.depth).abs() - self.sharp_half_width) / self.falloff;
        let t = t.clamp(0., 1.);
        Some(self.max_blur_px * (t * t * (3. - 2. * t)))
    }
}
