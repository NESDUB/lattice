# Lattice Chain

A shared Rust engine for the WebGL and Figma experiences, developed on the `lattice-chain` branch.

This directory is the agreed source location for Chain. Its initial contents establish the folder layout only. There is no engine implementation yet.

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

An empty directory contains a tracking placeholder so that Git preserves the agreed structure. Remove the placeholder when the directory receives source files.
