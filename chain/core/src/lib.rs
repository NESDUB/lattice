//! Renderer-independent foundation for Lattice Chain.
//!
//! Coordinates are design units, with x to the right and y down. Positive
//! angles are clockwise in that plane. All angle arguments are in radians.
#![forbid(unsafe_code)]

pub mod anchor;
pub mod camera;
pub mod composition;
pub mod focus;
pub mod geometry;
pub mod grid;
pub mod intent;
pub mod layout;
pub mod parameters;
pub mod path;
pub mod primitive;
pub mod scene;
pub mod semantic;
pub mod spatial;
pub mod transform;
pub mod viewport;
