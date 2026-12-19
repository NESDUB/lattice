# Phase 5 — Autonomous layout study

[Original network](https://www.figma.com/design/Xus6ZbRF4Mb5qU6fLe7UGZ?node-id=33-167) · [Branch added](https://www.figma.com/design/Xus6ZbRF4Mb5qU6fLe7UGZ?node-id=32-58) · [Branch collapsed](https://www.figma.com/design/Xus6ZbRF4Mb5qU6fLe7UGZ?node-id=33-328)

![Native Figma expanded graph](expanded.png)

These three editable snapshots share one world origin, one preset, the established semantic palette and the Phase 4 station/action masters. The three frames demonstrate states of an eventual single infinite canvas; they are not a slideshow-based product architecture. The synthetic labels illustrate Empress Signs migration, not authoritative project progress.

| Change | Visible stations | Retained positions moved | Routes |
|---|---:|---:|---:|
| Original | 8 | — | 8 |
| Add storefront and checkout | 10 | 0 | 11 |
| Collapse storefront | 9 | 0 | 9 |
| Restore storefront (Rust fixture) | 10 | 0 | 11 |

The extra route from Checkout to Catalog ready is deliberately planned. Catalog ready remains after all dependencies in all states, including when Checkout is hidden. On insertion the original two workstreams remain in place, with the new branch occupying an available lane. Collapse retains the hidden descendant's slot and restores the exact same geometry.

## Visual proof and prototype

![Original network](before.png)

![Collapsed branch](collapsed.png)

Open Original network in Figma and use Present to try the preview action, then Collapse / Expand 1. The five native `ON_CLICK → NAVIGATE_TO` interactions with 220 ms Smart Animate were verified by reading them back from Figma. Playback was not independently exercised. They navigate precomputed snapshots; Figma is not executing Rust or updating real Lattice project facts.

The Figma audit records 27 visible station instances across the three frames, all linked to the same master, all at their exact Rust coordinates, and 28 analytic route vectors with zero measured centerline bounding-box difference. Routes use the existing semantic color/stroke variables and planned dash pattern. Label right extents and branch actions were checked against the station footprint. The three snapshots are editable native components, text and vectors; no raster content inside the frames. Exported PNGs are review evidence only.

## Reproduction

From `chain/`, with Rust installed:

```sh
python3 examples/spatial-layout/generate-fixture.py
python3 examples/spatial-layout/check-figma-fixture.py
cargo test --workspace --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
```

- `specimen.json`: synthetic graph facts and operations.
- [spatial-layout-v1.json](../../presets/spatial-layout-v1.json): provisional tuning, shared with the Rust solver.
- `generate-fixture.py`: supplies JSON parameters and topology to the dependency-free Rust example, validates deltas and exact restoration, and writes `layout-fixture.json`.
- `check-figma-fixture.py`: checks current fixture positions and bounds against the saved native audit. It is not a live Figma query.
- `core/examples/layout_fixture.rs`: outputs node coordinates, bounds, route lengths and analytic SVG path commands using the core. Python does not generate geometry.
- `create-layout-study.js`: native Figma adapter. Prepend as constants `fixture` (layout-fixture.json), `primitiveSpec`, `primitiveRefs`, `geometry` (existing Phase 2 JSON), `graphSpec`, `graphRefs` (Phase 4), `spatialPreset` (Phase 3), and `caseName` (one of before, expanded, collapsed). On first call omit `studyPageId`; next calls supply the returned page ID. This creates one snapshot per call and refuses duplicates. It places existing station/action instances; dynamic path vectors reflect the Rust output, rather than introducing redundant route masters.
- `wire-study.js`: prepend `studyPageId` and `views`, mapping each case to returned `mapId` and `controls`. Arranges frames and wires the five prototype interactions. Refuses duplicate interactions.
- `figma-refs.json`: saved native version, graph frame/component IDs, route geometry audit, font and image audit, controls and interaction IDs. New replay generates new IDs. The actual recipes were executed in stages; no separate clean-page replay was performed.

## Validation

62 Rust tests (17 new), including 32 deterministic varied dependency DAG fixtures, topology validation, clearance, exact restoration, stable checkpoint hints, planned ownership and cross-dependency treatment, and layout deltas. Formatting, clippy with warnings denied, wasm32 target check and release build pass. The Figma snapshots were exported and visually inspected. For algorithm and limitations see [the layout contract](../../layout/README.md).
