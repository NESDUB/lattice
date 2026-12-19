//! Read-only spatial composition, independent of the project dependency graph.
//! A parent is a transform relationship. It never creates a Lattice prerequisite.

use crate::anchor::{Anchor, AnchorError};
use crate::geometry::Bounds;
use crate::primitive::Primitive;
use crate::semantic::Status;
use crate::transform::Transform;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: String,
    pub parent: Option<String>,
    pub transform: Transform,
    pub z_index: i32,
    pub primitive: Option<Primitive>,
    pub anchors: Vec<Anchor>,
    pub status: Option<Status>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneError {
    EmptyId,
    DuplicateId(String),
    MissingParent(String),
    ParentCycle(String),
    InvalidTransform(String),
    DuplicateAnchor { node: String, anchor: String },
    UnknownNode(String),
    UnknownAnchor(String),
    InvalidAnchor(AnchorError),
    InvalidBounds(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    nodes: BTreeMap<String, Node>,
    world: BTreeMap<String, Transform>,
}

impl Scene {
    /// Validate the whole snapshot before admitting it. Groups have no
    /// primitive. Transforms and anchors are expressed in parent/local space.
    pub fn new(nodes: Vec<Node>) -> Result<Self, SceneError> {
        let mut indexed = BTreeMap::new();
        for node in nodes {
            if node.id.trim().is_empty() {
                return Err(SceneError::EmptyId);
            }
            if !node.transform.is_finite() {
                return Err(SceneError::InvalidTransform(node.id));
            }
            let mut names = BTreeSet::new();
            for anchor in &node.anchors {
                if !names.insert(anchor.id()) {
                    return Err(SceneError::DuplicateAnchor {
                        node: node.id.clone(),
                        anchor: anchor.id().into(),
                    });
                }
            }
            let id = node.id.clone();
            if indexed.insert(id.clone(), node).is_some() {
                return Err(SceneError::DuplicateId(id));
            }
        }
        let mut world = BTreeMap::new();
        for id in indexed.keys() {
            let mut cursor = id.as_str();
            let mut pending = Vec::new();
            let mut visited = BTreeSet::new();
            let parent_world = loop {
                if let Some(&cached) = world.get(cursor) {
                    break cached;
                }
                if !visited.insert(cursor) {
                    return Err(SceneError::ParentCycle(cursor.into()));
                }
                let node = indexed
                    .get(cursor)
                    .ok_or_else(|| SceneError::MissingParent(cursor.into()))?;
                pending.push(node);
                match &node.parent {
                    Some(parent) => cursor = parent,
                    None => break Transform::IDENTITY,
                }
            };
            let mut accumulated = parent_world;
            for node in pending.into_iter().rev() {
                accumulated = node.transform.then(accumulated);
                if !accumulated.is_finite() {
                    return Err(SceneError::InvalidTransform(node.id.clone()));
                }
                world.insert(node.id.clone(), accumulated);
            }
        }
        Ok(Self {
            nodes: indexed,
            world,
        })
    }
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.get(id)
    }
    pub fn world_transform(&self, id: &str) -> Result<Transform, SceneError> {
        self.world
            .get(id)
            .copied()
            .ok_or_else(|| SceneError::UnknownNode(id.into()))
    }
    /// Bounds of this node's own geometry, excluding descendants and paint.
    pub fn world_bounds(&self, id: &str) -> Result<Option<Bounds>, SceneError> {
        let node = self
            .node(id)
            .ok_or_else(|| SceneError::UnknownNode(id.into()))?;
        match &node.primitive {
            None => Ok(None),
            Some(p) => self
                .world_transform(id)?
                .bounds(p.bounds())
                .map(Some)
                .ok_or_else(|| SceneError::InvalidBounds(id.into())),
        }
    }
    pub fn world_anchor(&self, id: &str, anchor_id: &str) -> Result<Anchor, SceneError> {
        let node = self
            .node(id)
            .ok_or_else(|| SceneError::UnknownNode(id.into()))?;
        let anchor = node
            .anchors
            .iter()
            .find(|a| a.id() == anchor_id)
            .ok_or_else(|| SceneError::UnknownAnchor(anchor_id.into()))?;
        anchor
            .transformed(self.world_transform(id)?)
            .map_err(SceneError::InvalidAnchor)
    }
    /// Flat draw order, sorted by explicit z index, then stable identity.
    pub fn draw_order(&self) -> Vec<&Node> {
        let mut nodes: Vec<_> = self
            .nodes
            .values()
            .filter(|node| node.primitive.is_some())
            .collect();
        nodes.sort_by(|a, b| a.z_index.cmp(&b.z_index).then_with(|| a.id.cmp(&b.id)));
        nodes
    }
}
