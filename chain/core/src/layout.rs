//! Deterministic, renderer-neutral vertical DAG layout.
//! Ownership controls visibility, dependencies control rank, and stable IDs
//! preserve lane preferences. The solver never modifies project facts.
use crate::{
    composition::Continuity,
    geometry::{Bounds, Point},
    intent::GraphId,
    path::Path,
};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_NODES: usize = 512;
pub const MAX_EDGES: usize = 2048;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutError {
    LimitExceeded,
    DuplicateNode(GraphId),
    MissingNode(GraphId),
    DuplicateEdge(GraphId, GraphId),
    Cycle,
    InvalidConfig,
    InvalidHint(GraphId),
    InvalidGeometry,
    RouteObstructed(GraphId, GraphId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutNode {
    pub id: GraphId,
    /// An ownership edge is also a forward dependency. It is not inferred
    /// from the rendered layout or from other dependency edges.
    pub parent: Option<GraphId>,
    /// Presentation continuity of the ownership edge, if one exists.
    pub parent_continuity: Continuity,
    /// Lower order gets first preference for its parent's continuation lane.
    pub order: i32,
    pub collapsed: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dependency {
    pub from: GraphId,
    pub to: GraphId,
    pub planned: bool,
}

/// Conservative occupied box relative to the station marker, including its
/// visible label, all overlays and any graph-local control. Adapters measure
/// content and must increase these extents if it exceeds this envelope.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Footprint {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutConfig {
    pub footprint: Footprint,
    pub lane_pitch: f64,
    pub rank_pitch: f64,
    /// Space remaining outside the route's painted stroke.
    pub clearance: f64,
    pub route_stroke: f64,
    pub fillet_radius: f64,
}
impl LayoutConfig {
    pub fn validate(self) -> Result<Self, LayoutError> {
        let f = self.footprint;
        let values = [
            f.left,
            f.right,
            f.top,
            f.bottom,
            self.lane_pitch,
            self.rank_pitch,
            self.clearance,
            self.route_stroke,
            self.fillet_radius,
        ];
        if values.iter().any(|v| !v.is_finite() || *v < 0. || *v > 1e6)
            || [f.left, f.right, f.top, f.bottom, self.route_stroke]
                .iter()
                .any(|v| *v <= 0.)
            || self.lane_pitch <= f.left + f.right + 2. * self.margin()
            || self.rank_pitch <= f.top + f.bottom + 2. * self.margin()
        {
            return Err(LayoutError::InvalidConfig);
        }
        Ok(self)
    }
    fn margin(self) -> f64 {
        self.clearance + self.route_stroke * 0.5 + 1e-6
    }
    fn box_at(self, p: Point) -> Result<Bounds, LayoutError> {
        let f = self.footprint;
        Bounds::from_corners(
            Point::new(p.x - f.left, p.y - f.top),
            Point::new(p.x + f.right, p.y + f.bottom),
        )
        .ok_or(LayoutError::InvalidGeometry)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Placement {
    pub id: GraphId,
    pub rank: usize,
    pub lane: i32,
    pub center: Point,
    pub occupied: Bounds,
    pub visible: bool,
    /// All owned descendants hidden by this node when collapsed and visible.
    pub hidden_descendants: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeKind {
    Ownership,
    Dependency,
}
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutRoute {
    pub from: GraphId,
    pub to: GraphId,
    pub kind: EdgeKind,
    pub continuity: Continuity,
    /// Unrounded octilinear waypoints, useful for inspection and replay.
    pub waypoints: Vec<Point>,
    pub path: Path,
}
/// Minimal persistence seam: world position is recomputed from the current
/// graph and tuning; a host need only retain rank/lane hints by stable ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaneHint {
    pub rank: usize,
    pub lane: i32,
}
pub type LaneHints = BTreeMap<GraphId, LaneHint>;

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    slots: BTreeMap<GraphId, Placement>,
    routes: Vec<LayoutRoute>,
    bounds: Option<Bounds>,
}
impl Layout {
    pub fn placements(&self) -> &BTreeMap<GraphId, Placement> {
        &self.slots
    }
    pub fn lane_hints(&self) -> LaneHints {
        self.slots
            .iter()
            .map(|(id, slot)| {
                (
                    id.clone(),
                    LaneHint {
                        rank: slot.rank,
                        lane: slot.lane,
                    },
                )
            })
            .collect()
    }
    pub fn routes(&self) -> &[LayoutRoute] {
        &self.routes
    }
    /// Visible footprint and stroke bounds only; collapsed slots are retained
    /// independently, so a camera may choose to keep its prior view.
    pub fn bounds(&self) -> Option<Bounds> {
        self.bounds
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutDelta {
    pub added: usize,
    pub removed: usize,
    pub moved: usize,
    pub unchanged: usize,
    pub visibility_changed: usize,
}
impl Layout {
    pub fn delta_from(&self, previous: &Self) -> LayoutDelta {
        let mut d = LayoutDelta {
            added: 0,
            removed: 0,
            moved: 0,
            unchanged: 0,
            visibility_changed: 0,
        };
        for (id, slot) in &self.slots {
            match previous.slots.get(id) {
                None => d.added += 1,
                Some(old) => {
                    if slot.center == old.center {
                        d.unchanged += 1;
                    } else {
                        d.moved += 1;
                    }
                    if slot.visible != old.visible {
                        d.visibility_changed += 1;
                    }
                }
            }
        }
        d.removed = previous
            .slots
            .keys()
            .filter(|id| !self.slots.contains_key(*id))
            .count();
        d
    }
}

#[derive(Clone, Copy)]
struct Edge {
    kind: EdgeKind,
    planned: bool,
}

/// Recompute from authoritative graph facts, optionally using a prior layout
/// as a stable-lane preference. No global recentering, random seed or AI.
pub fn solve(
    nodes: &[LayoutNode],
    dependencies: &[Dependency],
    config: LayoutConfig,
    previous: Option<&Layout>,
) -> Result<Layout, LayoutError> {
    let hints = previous.map(Layout::lane_hints).unwrap_or_default();
    solve_with_hints(nodes, dependencies, config, &hints)
}

/// Restore stable preferences from a host-provided checkpoint. This is not
/// an on-disk format or a persistence implementation.
pub fn solve_with_hints(
    nodes: &[LayoutNode],
    dependencies: &[Dependency],
    config: LayoutConfig,
    hints: &LaneHints,
) -> Result<Layout, LayoutError> {
    let cfg = config.validate()?;
    if hints.len() > MAX_NODES {
        return Err(LayoutError::LimitExceeded);
    }
    for (id, hint) in hints {
        if hint.rank >= MAX_NODES || hint.lane.unsigned_abs() as usize > MAX_NODES {
            return Err(LayoutError::InvalidHint(id.clone()));
        }
    }
    if nodes.len() > MAX_NODES || dependencies.len() > MAX_EDGES {
        return Err(LayoutError::LimitExceeded);
    }
    let mut by_id = BTreeMap::new();
    for n in nodes {
        if by_id.insert(n.id.clone(), n).is_some() {
            return Err(LayoutError::DuplicateNode(n.id.clone()));
        }
    }
    let mut edges = BTreeMap::new();
    let mut add = |from: &GraphId, to: &GraphId, edge: Edge| -> Result<(), LayoutError> {
        for id in [from, to] {
            if !by_id.contains_key(id) {
                return Err(LayoutError::MissingNode(id.clone()));
            }
        }
        if edges.insert((from.clone(), to.clone()), edge).is_some() {
            return Err(LayoutError::DuplicateEdge(from.clone(), to.clone()));
        }
        Ok(())
    };
    for n in nodes {
        if let Some(parent) = &n.parent {
            add(
                parent,
                &n.id,
                Edge {
                    kind: EdgeKind::Ownership,
                    planned: n.parent_continuity == Continuity::Planned,
                },
            )?;
        }
    }
    for e in dependencies {
        add(
            &e.from,
            &e.to,
            Edge {
                kind: EdgeKind::Dependency,
                planned: e.planned,
            },
        )?;
    }
    if edges.len() > MAX_EDGES {
        return Err(LayoutError::LimitExceeded);
    }
    let mut rank: BTreeMap<_, usize> = by_id.keys().map(|id| (id.clone(), 0)).collect();
    let mut incoming = rank.clone();
    let mut outgoing: BTreeMap<GraphId, Vec<GraphId>> = BTreeMap::new();
    for (from, to) in edges.keys() {
        *incoming.get_mut(to).expect("validated endpoint") += 1;
        outgoing.entry(from.clone()).or_default().push(to.clone());
    }
    let mut ready: BTreeSet<_> = incoming
        .iter()
        .filter(|(_, count)| **count == 0)
        .map(|(id, _)| id.clone())
        .collect();
    let mut topo = Vec::new();
    while let Some(id) = ready.pop_first() {
        for to in outgoing.get(&id).into_iter().flatten() {
            let next = rank[&id] + 1;
            let r = rank.get_mut(to).expect("validated endpoint");
            *r = (*r).max(next);
            let count = incoming.get_mut(to).expect("validated endpoint");
            *count -= 1;
            if *count == 0 {
                ready.insert(to.clone());
            }
        }
        topo.push(id);
    }
    if topo.len() != nodes.len() {
        return Err(LayoutError::Cycle);
    }

    // Ownership visibility is independent of dependencies. Hidden nodes still
    // participate in ranks, lane reservations, and obstacle corridors.
    let mut visible = BTreeMap::new();
    let mut descendants: BTreeMap<_, usize> = by_id.keys().map(|id| (id.clone(), 0)).collect();
    for id in &topo {
        let show = by_id[id]
            .parent
            .as_ref()
            .is_none_or(|p| visible[p] && !by_id[p].collapsed);
        visible.insert(id.clone(), show);
    }
    for id in topo.iter().rev() {
        if let Some(parent) = &by_id[id].parent {
            let count = descendants[id] + 1;
            *descendants.get_mut(parent).expect("validated parent") += count;
        }
    }
    let mut rows: BTreeMap<usize, Vec<GraphId>> = BTreeMap::new();
    for (id, r) in &rank {
        rows.entry(*r).or_default().push(id.clone());
    }
    let mut slots: BTreeMap<GraphId, Placement> = BTreeMap::new();
    for (r, ids) in &mut rows {
        // Deterministic ordering within rank, prioritizing prior occupants at
        // the same rank over moved occupants and new nodes.
        ids.sort_by_key(|id| (by_id[id].order, id.clone()));
        let mut occupied = BTreeSet::new();
        let mut assigned = BTreeMap::new();
        for unchanged_rank in [true, false] {
            for id in ids.iter() {
                if let Some(p) = hints.get(id) {
                    if (p.rank == *r) == unchanged_rank && occupied.insert(p.lane) {
                        assigned.insert(id.clone(), p.lane);
                    }
                }
            }
        }
        // Parent lane first, then nearest unoccupied lane (positive before
        // negative ties). No restriction from unrelated rows.
        for id in ids.iter() {
            if !assigned.contains_key(id) {
                let preferred = by_id[id].parent.as_ref().map_or(0, |p| slots[p].lane);
                let lane = free_lane(preferred, &occupied);
                occupied.insert(lane);
                assigned.insert(id.clone(), lane);
            }
            let lane = assigned[id];
            let center = Point::new(f64::from(lane) * cfg.lane_pitch, *r as f64 * cfg.rank_pitch);
            let show = visible[id];
            slots.insert(
                id.clone(),
                Placement {
                    id: id.clone(),
                    rank: *r,
                    lane,
                    center,
                    occupied: cfg.box_at(center)?,
                    visible: show,
                    hidden_descendants: if show && by_id[id].collapsed {
                        descendants[id]
                    } else {
                        0
                    },
                },
            );
        }
    }
    let mut bounds = None;
    let mut routes = Vec::new();
    for p in slots.values().filter(|p| p.visible) {
        extend(&mut bounds, p.occupied)?;
    }
    for ((from, to), edge) in edges {
        let (a, b) = (&slots[&from], &slots[&to]);
        if !a.visible || !b.visible {
            continue;
        }
        let waypoints = route_points(a, b, &slots, cfg);
        let path = Path::filleted(&waypoints, cfg.fillet_radius)
            .map_err(|_| LayoutError::InvalidGeometry)?;
        // Conservative segment-box audit (no sampling gaps). Endpoints are
        // intentionally inside their own station boxes.
        for p in slots.values().filter(|p| p.id != from && p.id != to) {
            let obstacle = inflate(p.occupied, cfg.clearance + cfg.route_stroke * 0.5)?;
            if path
                .segments()
                .iter()
                .any(|s| s.bounds().is_none_or(|b| intersects(b, obstacle)))
            {
                return Err(LayoutError::RouteObstructed(from, to));
            }
        }
        extend(&mut bounds, inflate(path.bounds(), cfg.route_stroke * 0.5)?)?;
        routes.push(LayoutRoute {
            from,
            to,
            kind: edge.kind,
            continuity: if edge.planned {
                Continuity::Planned
            } else {
                Continuity::Solid
            },
            waypoints,
            path,
        });
    }
    Ok(Layout {
        slots,
        routes,
        bounds,
    })
}

fn free_lane(preferred: i32, used: &BTreeSet<i32>) -> i32 {
    if !used.contains(&preferred) {
        return preferred;
    }
    for d in 1..=MAX_NODES as i32 {
        for alternative in [preferred + d, preferred - d] {
            if alternative.abs() <= MAX_NODES as i32 && !used.contains(&alternative) {
                return alternative;
            }
        }
    }
    unreachable!("bounded nodes")
}
fn extend(acc: &mut Option<Bounds>, b: Bounds) -> Result<(), LayoutError> {
    *acc = Some(match *acc {
        Some(a) => a.union(b).ok_or(LayoutError::InvalidGeometry)?,
        None => b,
    });
    Ok(())
}
fn inflate(b: Bounds, m: f64) -> Result<Bounds, LayoutError> {
    Bounds::from_corners(
        Point::new(b.min().x - m, b.min().y - m),
        Point::new(b.max().x + m, b.max().y + m),
    )
    .ok_or(LayoutError::InvalidGeometry)
}
fn intersects(a: Bounds, b: Bounds) -> bool {
    a.min().x <= b.max().x
        && a.max().x >= b.min().x
        && a.min().y <= b.max().y
        && a.max().y >= b.min().y
}

/// Two 45-degree turns in the whitespace band between ranked rows.
/// With a narrow gap the diagonals shorten rather than enter an obstacle.
fn bridge(points: &mut Vec<Point>, x0: f64, x1: f64, y0: f64, y1: f64) {
    if x0 == x1 {
        return;
    }
    let mid = (y0 + y1) * 0.5;
    let d = ((x1 - x0).abs() * 0.5).min((y1 - y0) * 0.45);
    let sign = (x1 - x0).signum();
    points.extend([
        Point::new(x0, mid - d),
        Point::new(x0 + sign * d, mid),
        Point::new(x1 - sign * d, mid),
        Point::new(x1, mid + d),
    ]);
}
fn route_points(
    a: &Placement,
    b: &Placement,
    slots: &BTreeMap<GraphId, Placement>,
    c: LayoutConfig,
) -> Vec<Point> {
    let (x0, x1) = (a.center.x, b.center.x);
    let f = c.footprint;
    let band = |rank: usize| {
        let y = rank as f64 * c.rank_pitch;
        (
            y + f.bottom + c.margin(),
            y + c.rank_pitch - f.top - c.margin(),
        )
    };
    let mut points = vec![a.center];
    let (lo, hi) = band(a.rank);
    if b.rank == a.rank + 1 {
        bridge(&mut points, x0, x1, lo, hi);
    } else if x0 != x1
        || slots
            .values()
            .any(|p| p.rank > a.rank && p.rank < b.rank && p.lane == a.lane)
    {
        // A deterministic inter-lane channel is outside every possible node
        // box at all ranks. Prefer a gap adjacent to the destination lane,
        // on the source-facing side. For same-lane skips use the right gap.
        let gap = (c.lane_pitch - f.left - f.right) * 0.5;
        let channel = if x0 < x1 {
            x1 - f.left - gap
        } else {
            x1 + f.right + gap
        };
        bridge(&mut points, x0, channel, lo, hi);
        let (lo, hi) = band(b.rank - 1);
        bridge(&mut points, channel, x1, lo, hi);
    }
    points.push(b.center);
    points.dedup();
    points
}
