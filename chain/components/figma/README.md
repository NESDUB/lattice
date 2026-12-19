# Chain primitive library — Phase 2

**Design:** [Lattice Chain — Primitive Library](https://www.figma.com/design/Xus6ZbRF4Mb5qU6fLe7UGZ?node-id=4-2) in Framework. The saved version is `Phase 2 — Primitive library v1`. The Figma page includes the specimen atlas and editable master components. These are local component assets, not a published cross-file team library.

![Primitive specimen atlas](primitive-atlas.png)

## Inventory

| Family | Masters / variants | Tunable geometry or property |
| --- | ---: | --- |
| Straight | 2 | Length, orientation, continuity |
| Fillet | 4 | Angle, radius, continuity |
| Junction | 2 | Branch handedness and attachment positions |
| Ring | 3 | Radius, state, stroke and center |
| Capsule | 2 | Length, end radius, stroke, fill |
| Pulse | 4 | Inner and outer radii, semantic role, opacity |
| Anchor | 1 | Named position; authoring-only visual |
| Progress | 5 | Continuous path fraction, shown at five sample values |

The defaults are exploratory design specifications, not new Lattice capability states. No completed stations, controls, trains, application chrome, camera, lighting, shaders, layout solver or runtime actions are in this phase.

## Source and ownership

- `primitives.json` is the primitive-family inventory and provisional design specification (shape dimensions, variants, semantic roles, local anchors and conceptual layer order). Figma masters implement this checked-in version. This is not a registered component interface.
- `geometry.json` is generated from `core/examples/figma_geometry.rs`. It exports the real `ColorRole` palette and exact circular path specimens from `Path::octilinear`; Figma imports the SVG centerlines as editable vectors. Figma may approximate circular arcs internally with Bézier curves; the Rust path remains authoritative.
- `figma-refs.json` records the design file, version, component/variable IDs, and the actual review instances. IDs must be re-resolved when editing a copied file.
- Creation scripts are development recipes for a fresh Figma file with the Plugin API enabled. They are not a runtime adapter. After creation, designers edit the individual masters; review changes and update this spec before implementing equivalent Rust composition. Replaying against an existing library is intentionally rejected.
- The atlas PNG is the checked visual evidence from Figma, not the source geometry.

## Tuning and composition

One Figma unit corresponds to one design unit. Positive x is right and positive y is down. Rust uses clockwise radians; Figma rotation is expressed through its own editor convention. The reference grid is 40 units, route stroke 6, nominal fillet radius 13.6, and parallel-lane gap 8. The path solver limits the effective radius on short adjacent legs.

All visible master-shape solid paints are bound to semantic variables. Public semantic color aliases resolve through the raw values extracted from Rust. The Figma canvas also uses the exact proposed canvas color. There are no brand palettes or theme modes. Width, height, rotation and paths are editable native geometry; stroke weights, capsule end radii and pulse opacity have shared numeric bindings. Grid, lane gap and fillet radius are design-guidance variables: changing them does not rebuild the geometry automatically. Figma native numeric opacity variables use percentages; the manifest uses normalized fractions. CSS code syntax names reserve a future stable mapping; no CSS or web renderer is supplied yet.

Variants expose a discrete visual choice without inventing state. Solid/planned continuity is independent of the capability state; ring variants encode the three canonical states. Decision, blocked, review and focus are separate overlay instances. Pulse is a static two-ring envelope; the runtime motion specification is still deferred. A progress instance represents a sampled continuous coverage fraction, not percentage-completion evidence or a new state. An authoring anchor is a marker for the stored named point; it does not itself create a Figma connector or automation.

All specimen master frames are transparent and use a 128 × 88 local coordinate box, with anchor locations in the manifest. When composing actual paths, connect named anchor coordinates rather than component bounding-box edges. Renderers should use the stored layer order and eventual layout engine, not infer dependencies or spatial relationships from Figma positions. Never show authoring anchors in final application output unless the user requests debug/authoring mode.

## Reproduction and validation

From `chain/`:

```sh
radius=$(python3 -c 'import json; print(json.load(open("components/figma/primitives.json"))["geometryDefaults"]["fillet-radius"])')
cargo run --quiet --locked --offline -p lattice-chain-core --example figma_geometry -- "$radius" > /tmp/chain-geometry.json
cmp /tmp/chain-geometry.json components/figma/geometry.json
cargo test --workspace --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
```

For a fresh empty Figma Design file only, run the scripts in order through the Plugin API:

1. Prepend `const geometry = <geometry.json>; const manifest = <primitives.json>;` to `create-foundations.js`; record the returned collection and variable IDs.
2. Prepend the same data plus `const variableIds = <returned variables>; const pageId = <actual page ID>;` to `create-primitives.js`; record the returned family IDs.
3. Prepend the same inputs plus `const familyIds = <returned families>;` to `create-specimen.js`. Review the atlas and audit semantic bindings.

The original creation batches ran in Figma successfully; the checked-in recipes factor their identical dimensions and opacity conversion into the manifest for reuse. The refactored replay recipe passed JavaScript syntax validation but has not been replayed in a second live Figma file. The production 3D and Figma adapters remain future work.

Phase 2 checks: 23 Figma master components/variants and 23 review instances across eight families; 28 variables across three collections; 35 geometry nodes with zero unbound solid paints. The corrected pulse opacity was read back as 0.4; the final atlas was visually inspected. Rust tests and clippy passed, and regenerated geometry matched byte-for-byte.
