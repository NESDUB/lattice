# Phase 4 — Graph component composition

[Native Figma component atlas](https://www.figma.com/design/Xus6ZbRF4Mb5qU6fLe7UGZ?node-id=24-142) · [Vertical prototype](https://www.figma.com/design/Xus6ZbRF4Mb5qU6fLe7UGZ?node-id=24-486)

![Native Figma component atlas](atlas.png)

The components combine existing Phase 2 geometry, Phase 3 spatial foundations and typed graph-local behavior. They are independent of any particular renderer, project, chrome or theme. All work stays on the `lattice-chain` branch; this is a study, not a mutation of a real project.

## Fundamental composition contract

| Family | Native design structure | Rust contract |
| --- | --- | --- |
| Station | Linked ring + optional attention pulse + independent scaled focus pulse + editable label/owner/pause | `Station`, `StationMeasures`, `StationVisual` |
| Route section | Linked straight/progress specimen with named endpoints | `RouteSection`, continuous arc-length `Coverage`, `Continuity` |
| Action | Auto-layout capsule, three semantic treatments, editable label | `ActionTreatment`, role mapping and checked capsule geometry |
| Branch gate | Junction + action + optional route/station child, two variants | `BranchGate`, child count, explicit expansion intent |
| Decision switch | Junction + station + two action choices, three local variants | `DecisionSwitch`, arbitrary option count, stable IDs and explicit choice intents |

Every color uses the established semantic role (no additional color or theme). Neutral labels and owner metadata use Text; metadata is at 72% opacity, not the Uncommitted state role. Status, attention, focus and pause remain distinct; simultaneous attention flags are preserved, with Blocked > Decision > Review selecting only the primary visible envelope. A focus halo is not camera focal depth. The focus scale is provisionally 1.6, and action height 24 with 10 horizontal padding. Route coverage is separate from capability state; the Figma coverage samples are 0, 25, 50, 75 and 100 percent, while Rust supports any finite fraction in [0,1]. Planned (dashed) routes do not accept coverage.

Named attachment points in `graph-spec.json` are expressed in local design units; Figma uses clockwise degrees while the core uses clockwise radians. Attach via the existing affine transform, rather than duplicating geometry. The station local origin in Rust corresponds to the Figma station center; the label offset is relative to that origin. Authoring sizes and sample labels are provisional.

## Local interaction contract

![Native Figma vertical roadmap prototype](prototype.png)

The branch gate shows and hides one example child; the decision switch previews either recommendation or alternative and can clear the choice. Eight native click-to-change-variant interactions use a provisional 220 ms Smart Animate transition. The three initially available interactions were read back on the integrated prototype itself. Open the prototype frame in Figma and use Present to try the interactions. The wiring was audited; playback was not independently exercised.

Rust models immutable presentation snapshots and typed action requests in `core/src/intent.rs`: inspect a capability, set branch expanded to an explicit value, select a decision option, clear a decision selection. IDs refer to the model, not a label, Figma node ID, renderer coordinate or command. These requests neither persist nor execute work. A future Lattice host must authorize, resolve and apply them against authoritative facts before deriving the next snapshot. A recommendation does not preselect a choice. Figma's variants preview local UI only; they do not call an LLM, modify a graph record or update Git.

The fixture uses synthetic catalog migration labels to make the relationships tangible; it is not live Empress Signs progress. Figma's branch variant displays a fixed child, not an autonomous graph reflow. Rust does not yet lay out branches, route around other nodes, generate text meshes, or render the components in WebGL. Decision switch layout is a two-option Figma specimen; Rust supports variable option counts. The complete graph must eventually be on one continuous canvas.

## Sources and reproduction

- `graph-spec.json` is the provisional numeric and semantic composition contract; primitive geometry and palette are referenced from `../figma/primitives.json` and `../figma/geometry.json`.
- `figma-refs.json` records the actual component and variant IDs, property definitions, local style and variable IDs, interaction audit, specimen IDs and saved version. A separate replay in a fresh Figma page produces new IDs.
- `figma-helpers.js` plus the staged recipes build the native source. For each fresh script call, prepend `graphSpec`, `primitiveSpec`, `geometry`, `primitiveRefs` and `pageId` as constants with the matching JSON and target page. Append the helpers, then the stage. Also prepend the returned references from earlier stages as indicated by each stage's header.
  1. `create-foundations.js` → `graphRefs`
  2. `create-atoms.js` → `atomRefs`
  3. `group-actions.js` → `actionRefs`
  4. `create-assemblies.js` → `assemblyRefs`
  5. `group-assemblies.js` → `groupRefs`
  6. `wire-prototype.js` → interaction audit
  7. `create-review.js` → atlas and prototype IDs
- These creation scripts are not an idempotent sync adapter; do not rerun them on the existing graph library. Foundation requires an empty target page and no existing composition collection. The actual operations were executed in stages; the consolidated recipes were syntax checked but not replayed on a separate page.
- `core/src/composition.rs` and `core/src/intent.rs` implement the shared contracts. Numeric measurements are passed by an adapter, not embedded in the geometry algorithm.
- `check-fixture.py` passes the existing JSON design defaults into `core/examples/graph_fixture.rs` and checks all six visible ellipse diameters/opacities and five stroked widths against the recorded Figma readback. It compares the combined active/blocked/focused/paused station; it is not a pixel-perfect renderer test. The fill-only dot has no stroke.

## Validation

- 5 component families; 10 native masters/variants; 5 new numeric variables and 3 shared text styles; no new colors.
- 66 linked instances (including nested instances) in the native atlas; 18 in the vertical prototype.
- All 8 interactions verified by native interaction readback; 3 inherited initial interactions verified on the prototype frame.
- 6 ellipse measurement comparisons passed (including scaled focus shapes).
- 45 Rust integration tests passed, including 15 new composition/intent tests; formatting, clippy, wasm32 target check and optimized wasm target build passed.
- Source screenshots were exported from Figma, not generated mockups.
