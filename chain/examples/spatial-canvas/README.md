# Phase 3 — Spatial canvas

[Open the editable Figma spatial canvas study](https://www.figma.com/design/Xus6ZbRF4Mb5qU6fLe7UGZ?node-id=11-57) in the existing Framework primitive library. The saved version is **Phase 3 — Spatial canvas v1**.

![Flat plan, perspective, and optional focal-depth views](canvas-study.png)

## What this phase establishes

The renderer-independent camera looks at an unbounded, initially flat world plane containing the project's graph. Pan, zoom, tilt and focus only affect presentation. They do not relocate graph nodes, change Lattice dependencies, or alter the capability states. The synthetic graph in this study is not a project record. Application chrome is untouched.

| Rust module | Responsibility |
|---|---|
| `spatial.rs` | World points, vectors and invertible fixed-order 3D orientation |
| `viewport.rs` | Logical dimensions and independent device-pixel ratio |
| `camera.rs` | Orthographic and perspective projection, positive optical depth clipping, world-plane picking, pan, cursor-anchored zoom, plan fit, visible plane bounds |
| `grid.rs` | Origin-aligned grid points within requested bounds and a bounded adaptive sampling budget |
| `focus.rs` | Explicit focal depth, sharp slab, bounded smoothstep blur, opt-out |

Phase 1's 2D geometry, paths, transforms and named anchors remain the source of planar geometry. An adapter will lift their world coordinates into `Point3(x,y,planeZ)`; scene `z_index` is still deterministic drawing order, not physical elevation. The camera never writes to a scene or a dependency graph. It returns positions and optical measurements rather than invoking GPU or platform APIs.

## Coordinate and optics contract

Design units: x right, y down, positive z toward the viewer. Angles are radians in Rust and degrees in the JSON preset/Figma. Orient world-relative vectors in the order roll(Z), yaw(Y), pitch(X). Positive pitch causes the top edge of a planar canvas to recede. Screen coordinates use logical CSS pixels with the viewport center as the optical principal point. Device pixel ratio affects only backing-store allocation and screen-to-device conversion.

For point `p` and camera target `t`, let `q = R(p - t)` for the orientation R. Let D be positive camera distance and Z be zoom in logical pixels per design unit at the target plane:

- Optical depth: `d = D - q.z`. The inclusive near/far interval is checked before projection.
- Orthographic projected scale: `Z`.
- Perspective projected scale: `D * Z / d`.
- Projected logical point: `viewport.center + (q.x, q.y) * scale`.

D is not graph z-order. Zoom changes magnification, not the world scale or the eye/target distance. Distance and projection mode are independently tunable. Inverse picking constructs the view ray, inverse-rotates it into the world and intersects a caller-specified z plane. Pan preserves the grabbed point; zoom preserves the picked world point under the cursor when both rays intersect the plane inside the clip range. A partly visible plane at a horizon/clip edge returns no full visible bounds; partial frustum clipping and tessellation are renderer work.

The grid is procedural: an origin-aligned lattice, generated only inside requested world bounds. Sampling may coarsen by doubling the step to stay under a caller-provided budget; it does not shift the origin. There is no allocated infinite image. The Figma specimen draws a finite, oversized edit-friendly vector grid to illustrate the plane; the Rust sampler supplies the future unbounded experience.

Focus is explicitly selected optical depth, not the semantic Focus/Active role. The selected point resolves to optical depth. Depth within the sharp half-width is blur-free; beyond it the normalized excess depth is clamped to [0,1], eased with smoothstep and multiplied by the maximum radius. Disabling focus produces zero blur. Use the camera's logical outputs for picking and screen-facing labels, independent of blur and pixel ratio.

## Provisional tuning

The JSON in [presets/spatial-canvas-v1.json](../../presets/spatial-canvas-v1.json) is the single reference for the design specimen. Preset ranges are proposed interaction bounds, **not** finalized constraints enforced by the core. The Rust interfaces enforce finite inputs, positive sizes/distance/zoom, a non-edge-on orientation range and valid clip intervals. Values remain adjustable.

| Parameter | Study default |
|---|---|
| Logical viewport | 448 × 560 per specimen |
| World plane | z = 0 |
| Grid step | 40 design units (matching Phase 2) |
| Camera distance | 760 units |
| Plan view | 0° pitch, orthographic |
| Perspective / focal depth | 48° pitch, perspective |
| Zoom | 1× (target-plane logical px per design unit) |
| Suggested zoom range | 0.125× to 8× |
| Suggested tilt ranges | pitch/yaw −65° to +65° individually; roll −180° to +180° |
| Optical clip | near 1, far 100000 |
| Sharp half-width | 35 world-depth units |
| Focus falloff | 145 depth units |
| Maximum blur | 4 logical pixels |

The canvas background and dot color are bound to the existing meaning-based semantic variables. Grid dot opacity is a visual tuning parameter; it is not a second palette. Status rings retain their original semantic colors/geometry independent of camera, and focus blur does not obscure labels.

## Figma implementation and shared fixture

- `specimen.json`: synthetic graph placements by existing primitive family, variant, named anchor, clockwise rotation and sample point. No new master components.
- `camera-fixture.json`: generated by the real Rust camera and focus modules; projected attachment points, depth, scale and radius for every sample in every view.
- `generate-fixture.py`: feeds the preset and specimen points to the dependency-free Rust example `core/examples/camera_specimen.rs`, checks plane-picking round trips and emits the fixture. No projection formula is repeated in Python or the Figma recipe.
- `create-canvas-study.js`: native Figma creation recipe using the existing Phase 2 master/variable references; places native instances by named anchor and applies the native perspective/tilt. Text is screen-facing, using Rust's projected attachment points. For this centered 1× planar specimen, Figma's perspective distance is D. The recipe intentionally rejects other target/zoom/plane configurations; the Rust core supports those independently. A general Figma camera adapter is not implemented.
- `figma-refs.json`: saved design version, page/atlas IDs, per-view instance and label references, and audited pose and effect values.
- `canvas-study.png`: actual visual result. This is review evidence, never an imported design layer.

Native Figma tilted views are editable design specimens, not a live Rust-driven renderer. For the optical example, Figma layer blur is applied per primitive using the Rust depth at that primitive's representative sample. Radii below 0.10 are intentionally omitted. Native Figma blur is applied in its compositing pipeline and its final screen-space appearance is not claimed to be pixel-identical to a future GPU depth-of-field shader. Routes with varying depth use one sample for the Figma study; a future renderer can sample continuously. Screen-facing labels are precisely projected from their anchor and remain unblurred; no automatic label-collision solver is implemented.

To reproduce on a fresh empty page in the existing Figma file, generate the fixture, then prepend `preset`, `specimen`, `primitiveSpec` (Phase 2 primitives.json), `geometry` (Phase 2 geometry.json), `refs` (Phase 2 figma-refs.json), `pageId`, and `cameraFixture` data to the recipe before running via the Plugin API. Re-resolve IDs if a file is copied. The original creation and label correction were executed and visually reviewed; the consolidated replay recipe passed JavaScript syntax checking but was not replayed into another live page.

## Verification

From `chain/`:

```sh
cargo fmt --all -- --check
cargo test --workspace --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo check --workspace --locked --offline --target wasm32-unknown-unknown
cargo build --workspace --locked --offline --release --target wasm32-unknown-unknown
python3 examples/spatial-canvas/generate-fixture.py --check
```

30 native tests passed (14 original, 16 spatial tests). Formatting, clippy, WebAssembly target check and optimized library build passed. Fixture output regenerated byte-for-byte; 36 projected points successfully picked back onto the world plane. Figma verified: 39 linked primitive instances (13 per view), 18 screen-facing labels within their viewports, native perspective poses, no blur in two views, and eight applied focus effects matching the Rust fixture to within 0.00001. Visual review confirms the labels no longer foreshorten with the plane.

Phase 3 does not include a runtime WebGL renderer, browser input bindings, graph layout/routing, live interaction, animation, a depth-of-field shader, or any final product controls. The next composition phase can build larger graph elements on these stable coordinate and viewport contracts before integrating a renderer.
