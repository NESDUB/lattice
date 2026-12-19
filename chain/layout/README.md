# Autonomous spatial intelligence

Phase 5 keeps layout in the renderer-independent Rust core, at [core/src/layout.rs](../core/src/layout.rs), rather than creating another solver in this directory. The renderer consumes positioned stations and analytic paths. This contract is provisional on `lattice-chain`.

## Inputs and outputs

- Stable graph IDs distinguish capabilities from labels and visual positions.
- Optional ownership parent defines ownership hierarchy and collapse visibility. Ownership edges and additional dependency edges define forward ordering. Each edge can be planned (dashed) or solid. Either treatment still participates in ranking; presentation is not the source of project facts.
- `LayoutConfig` specifies uniform conservative station footprint, lane/rank pitch, painted route stroke, clearance, and circular fillet radius. The [provisional preset](../presets/spatial-layout-v1.json) references the existing visual geometry defaults. Adapters must measure labels, overlays and controls to ensure they fit the supplied footprint. Enlarge the envelope and pitches if content grows.
- `solve` accepts a previous in-memory layout, or use `solve_with_hints` with a host-supplied map of stable ID → rank/lane preference. `Layout::lane_hints` exports that minimal checkpoint. No serialization, repository watcher, persistence policy or Lattice integration is assumed.
- `Layout` returns all occupied slots (including hidden), visible analytic routes, visible painted bounds, and changes relative to a previous layout. The result is immutable through its public API.

## Deterministic algorithm

1. Validate unique nodes and edges, existing endpoints, finite feasible geometry, and acyclic dependency topology. The current bounded solver accepts at most 512 nodes and 2,048 combined edges and rejects invalid checkpoints. No silent graph repair.
2. Compute the longest-predecessor rank in a stable topological order. A join is below all its predecessors; an ownership tree and a cross-dependency graph remain distinct. Full graph topology determines rank even when a branch is collapsed.
3. At each rank, first reserve valid prior lanes of surviving nodes in their unchanged rank, then the previous lanes of moved nodes when free. New nodes choose their parent's lane, or the nearest free lane, with deterministic sibling ordering and positive-before-negative ties. This preserves the world origin and avoids global recentering. A topology change that imposes a different rank may cause real displacement, which is reported rather than hidden.
4. Collapse hides descendants along ownership edges only and removes any route with a hidden endpoint. All node slots still participate in allocation and obstacle routing. This preserves layout during expansion and prevents another branch occupying reserved space.
5. Route adjacent ranks through whitespace bands using vertical/horizontal and 45° diagonal segments; longer links use a safe inter-lane channel unless a straight line is unobstructed. The Phase 1 path engine rounds the explicit waypoints with analytic circular fillets. Use its existing arc-length sampling, tangency, hit projection and segment geometry; do not approximate them in a second renderer-specific solver.
6. Audit each emitted path using conservative analytic line/arc bounding boxes against all unrelated station boxes inflated by clearance plus half the route stroke. No sampling-only collision claim. Reject an obstructed route rather than showing it through a label. Station bounds cannot overlap: configuration enforces sufficient whitespace at every rank/lane. Visible bounds include station footprints and half-stroke extents.

`LayoutDelta` reports added, removed, moved and unchanged stable IDs and independently counts visibility changes. It does not execute an action or establish project status.

## Design choices and limits

- Provisional tuning: 310-unit lane pitch, 224-unit rank pitch, 8-unit route clearance, 6-unit route stroke and 13.6-unit circular radius. The input envelope uses asymmetric label space (36 left, 234 right, 42 top, 64 bottom).
- This is a deterministic ranked-DAG layout, not an ML model and not a globally optimal graph drawing algorithm. Cyclic relationships must be handled by a separately defined model or visual layer. The conservative uniform envelope may leave unused whitespace; the solver does not dynamically measure text.
- Node and label collisions and route-to-unrelated-node collisions are checked. Edge-to-edge crossings, unrelated overlapping routes, track bundling and crossing cues are not yet optimized. Shared endpoint trunks are intentional. The bounds audit can reject an overly aggressive configuration even when some alternative route could work.
- Hidden cross-dependencies disappear from the visual view; they are still present in the input graph. Showing collapsed external-dependency summaries is future work.
- Prior lane hints are a preference and not an arbitrary pinning API. A host must retain accepted hints across restarts for history-aware placement. Changing the tuning or dependency ranks can move nodes.
- Layout is headless: no camera motion, animated reflow, live WebGL rendering, Figma plugin runtime, or LLM task execution is implemented in this phase.

See [the native Figma study and reproducibility guide](../examples/spatial-layout/README.md).
