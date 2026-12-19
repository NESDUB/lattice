# Lattice Chain

A shared Rust engine for the WebGL and Figma experiences, developed on the `lattice-chain` branch.

## Phase 1 — Foundation

`core/` is a dependency-free Rust library. It implements headless geometry and spatial composition. Figma designs will determine the higher-level components in the next phase. The existing application chrome, renderer code and governance files are unchanged.

| Source | Responsibility |
|---|---|
| `core/src/geometry.rs` | Points, vectors, validated axis-aligned bounds |
| `core/src/transform.rs` | Affine transforms, composition, pivot and inverse |
| `core/src/path.rs` | Octilinear waypoint expansion, circular fillets, arc-length sampling and nearest-point projection |
| `core/src/primitive.rs` | Checked line, circle, rounded rectangle and path geometry |
| `core/src/anchor.rs` | Stable named attachment points with optional directions |
| `core/src/scene.rs` | Validated spatial hierarchy, world transforms, anchors and stable draw order |
| `core/src/semantic.rs` | Independent state, attention, suspension and focus, using the proposed semantic palette |
| `core/src/parameters.rs` | Validated numeric ranges and normalized tuning |

### Conventions and boundaries

- Use design units with x right and y down. Angles are radians, clockwise positive. Use `f64` in the core. Convert to renderer units only in adapters.
- Bounds use the inclusive containment and nonnegative dimensions of the existing `src/schema/geometry.ts` contract. Rust adds checked construction and rejects nonfinite extents. The existing TypeScript contract remains unchanged.
- For paths, retain the octilinear construction and arc-length behavior from the supplied visual harness. Use exact circular arcs instead of its fixed sampled fillets. Paths accept explicit waypoints and a radius. This does not yet solve routing, branch placement or label collisions.
- Fillets clip their tangent trims to avoid overlap. Sampling returns a point and a unit tangent, allowing a future indicator to reuse the same math without inheriting a train-car shape.
- Scene parentage controls local-to-world transforms. It cannot change Lattice capability dependencies. Scene geometry bounds describe only the primitive, excluding paint and descendants.
- The proposed semantic hex values are centralized in `ColorRole::rgba()`. Future adapters should bind roles to this shared source. Paused and focused are independent of the three canonical capability states.
- All crate interfaces are provisional within this branch until approved for reuse. No serialized schema, registered provider, WebAssembly JavaScript bindings or renderer has been adopted yet. The existing component registry is empty and remains unchanged.

### Local checks

From `chain/` with a Rust toolchain (including rustfmt and clippy):

```sh
cargo fmt --all -- --check
cargo test --workspace --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo check --workspace --locked --offline --target wasm32-unknown-unknown
cargo build --workspace --locked --offline --release --target wasm32-unknown-unknown
```

The last two commands require the Rust `wasm32-unknown-unknown` target. A successful target build checks that the library compiles for WebAssembly. A future bindings crate is needed to expose an actual browser API. Unit and integration tests for this crate are in `core/tests/`. The top-level `tests/` is reserved for shared integration work.

## Phase 2 — Figma primitive library

The editable [Figma primitive library](https://www.figma.com/design/Xus6ZbRF4Mb5qU6fLe7UGZ?node-id=4-2) is now established in Framework. See [components/figma/README.md](components/figma/README.md) for the eight primitive families, review atlas, design tokens, native component references and creation recipes. Path specimens and the palette are generated directly from the Rust core. The working design defaults are provisional, not a change to Lattice state or governance.

No higher-level component implementation, WebGL renderer, perspective/camera canvas, motion runtime or Figma adapter is included yet.

## Phase 3 — Spatial canvas foundation

The [Spatial canvas study](https://www.figma.com/design/Xus6ZbRF4Mb5qU6fLe7UGZ?node-id=11-57) uses the same editable primitives in orthographic, perspective, and focal-depth views. The dependency-free core now defines 3D coordinates, viewport/DPR, reversible projection and plane picking, world-aligned grid sampling, camera-only pan/zoom, and optional optical focus. Screen-facing label anchors use a Rust-generated camera fixture.

See [examples/spatial-canvas/README.md](examples/spatial-canvas/README.md) for the verified specimen, provisional camera preset, coordinate conventions, reproducible fixture and limits. This is headless spatial math and a native design study, not a browser engine, shader or final layout.

## Phase 4 — Graph component composition

The editable [Figma graph component atlas](https://www.figma.com/design/Xus6ZbRF4Mb5qU6fLe7UGZ?node-id=24-142) and [vertical graph prototype](https://www.figma.com/design/Xus6ZbRF4Mb5qU6fLe7UGZ?node-id=24-486) compose the existing primitives into stations, route sections, action capsules, expandable branch gates and decision switches. The Rust core exposes renderer-neutral composition, continuous route coverage, named anchor attachment and immutable graph-local action intents.

See [components/graph/README.md](components/graph/README.md) for the shared tuning spec, native component references and interaction audit, creation recipes, geometry comparison fixture and limits. Figma interactions are local variant changes, not Lattice state changes. No autonomous graph layout, browser bindings or WebGL rendering has been implemented yet.

## Phase 5 — Autonomous spatial intelligence

The [native Rust-driven Figma study](https://www.figma.com/design/Xus6ZbRF4Mb5qU6fLe7UGZ?node-id=32-58) shows stable ranked DAG placement and octilinear route generation. Two new stations can be added without displacing the original eight; collapse preserves hidden slots and restores exact geometry. The headless Rust layout module validates topology, reserves prior lanes, supports joins and planned dependencies, computes conservative clearance, and exports minimal stable-ID lane hints for a future host to persist. No LLM is needed for layout recalculation.

See [layout/README.md](layout/README.md) for the solver contract, [examples/spatial-layout/README.md](examples/spatial-layout/README.md) for the native snapshots, reproducible fixture, 5 prototype navigation connections and verified rendering evidence. This remains a ranked-DAG solver with conservative uniform footprints; edge crossing optimization, live renderer bindings and automatic persistence are future work.

## Directory responsibilities
| Directory | Intended responsibility |
|---|---|
| `core/` | Shared geometry and graph primitives |
| `components/` | Composable visual elements and indicators |
| `layout/` | Spatial layout, routing and placement |
| `motion/` | Animation, path sampling and transitions |
| `renderers/webgl/` | WebGL and 3D presentation adapter |
| `renderers/figma/` | Editable Figma presentation adapter |
| `bindings/` | WebAssembly integration |
| `presets/` | Tunable experience configurations |
| `contracts/` | Shared component interfaces as they are adopted |
| `examples/` | Compositions of reusable components |
| `tests/` | Geometry, behavior and renderer consistency tests |

## Direction

- Share the fundamental geometry, spatial behavior and motion across renderers.
- Compose experiences from reusable components and tuning parameters. Keep indicator behavior independent of its appearance.
- Preserve the existing application chrome.
- Keep status colors semantic across experiences.
- Keep the repository's existing governance and composability rules in force. Establish concrete interfaces and implementation only as the relevant work is activated.

The remaining placeholders preserve the agreed folder layout. Replace a placeholder when its phase supplies source files.

