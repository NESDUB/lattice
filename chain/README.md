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

