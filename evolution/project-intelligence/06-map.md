# One continuous network

Open on a soft charcoal field. The active station stays close to the center. A few clearly named tracks continue beyond the viewport. Zoom out and the tracks join into a release. Zoom in and a question opens beside its station while the surrounding network stays in place. A person can explore the entire undertaking without activating the work they inspect.

The visual reference is an editable transit map. Its useful qualities are continuity, selective detail and legible forks. A live product should preserve the reader's location across decisions, interruptions and refreshes.

## Drawing the work

| Element | Meaning | Behavior |
|---|---|---|
| Labeled track | Workstream with an explicit reading direction | Follow or isolate the route |
| Station | One stable project and capability ID | Open purpose, current condition and next action |
| Interchange | A shared prerequisite or a join | Trace all incoming dependencies |
| Crossing with a gap | Unrelated tracks pass one another | No relationship is implied |
| Small pause bars | Open return point | Inspect what was saved and where |
| Double ring | An unanswered decision | Compare alternatives and their consequences |
| Dashed spur | A private or pending alternative | Preview without changing the baseline |
| Direction marker | Prerequisite to dependent | Track length conveys no duration |

Switching to an architecture view can show WooCommerce and WordPress feeding migration tools, Medusa, storage, the admin, storefront and external channels. Use separately labeled data flows and show their direction. A database read/write cycle is reasonable there. Importing that cycle into the prerequisite graph would invalidate it.

## Color communicates meaning

Use a single shared semantic vocabulary across projects. Keep routes identifiable by position, names and geometry. Give neither a brand nor a contributor a unique status hue. The following values are proposed rendering samples for the charcoal surface. The meanings stay fixed if accessibility requires a different value.

| Semantic role | Sample | Independent cue |
|---|---|---|
| `surface.canvas` | `#262629` | Quiet field shared by every route |
| `surface.text` | `#F1F2F4` | Direct labels and concise questions |
| `route.neutral` | `#90959E` | Track position, gaps and arrows |
| `station.uncommitted` | `#B7BBC5` | Hollow center |
| `station.active` | `#79B9FF` | Filled center with the Active label |
| `station.settled` | `#6DD9A4` | Check mark and Settled label |
| `attention.decision` | `#FFD074` | Double ring and named question |
| `attention.blocked` | `#FF8B89` | Stop bar and blocker text |
| `attention.review` | `#C9ACFF` | Warning mark and reason |
| `surface.focus` | `#FFFFFF` | Separated outer outline |

Use the center for stored state, a ring for attention and a separate outline for keyboard focus. Leave a dark gap between bright cues. For a filled status symbol, test a charcoal foreground against the actual fill. Never infer that light text is readable on a bright fill. Put labels on the canvas where possible.

If a station has several attention signals, show blocked before decision before review, retain every reason in text and keep the pause marker independent. A selected, active catalog station awaiting a choice has a blue center, amber ring and white outline. A confirmed answer can clear the ring while the center remains blue. It becomes green only after settlement.

## How much to reveal

| View | Show immediately | Preserve across navigation |
|---|---|---|
| Network | Release targets, route names, active position, counts of open returns and decisions | A stable sense of direction |
| Route | Stations, joins, dependencies and blockers | Collapsed branches with unresolved counts |
| Station | Outcome, question, options, impact and next action | Nearby tracks and the location of the selected station |
| Work detail | Applicable constraints, evidence, differences and handoff context | One action to return to the same map position |

Use readable size on screen to decide when labels expand. Offer explicit controls for people who prefer buttons or keyboard navigation. A filtered view must expose hidden obligations, for example “Two later channels also depend on this station.”

## How the tree adjusts itself

1. **Measure the actual content.** Reserve room for labels, ports, badges and the expanded decision. Reuse existing coordinates by ID. Keep pins and local viewport state separate from project facts.
2. **Find the smallest connected area affected.** Walk changed edges to nearby stable junctions and preserve the relative order of unaffected tracks. Use dependency depth as a starting position for a new station.
3. **Try placements in order.** Use a free lane, then widen the neighboring interval, then expand toward the next junction. First avoid collisions and invalid connections. Next minimize displacement of unrelated stations. Finally reduce crossings and bends. Resolve ties by existing order and stable ID.
4. **Protect the reader's mental map.** Keep pins fixed and the selected station at the same screen coordinate when possible. If the constraints conflict, offer a reroute, an explicit pin change or a full reflow. A distant branch update should produce a quiet indicator.
5. **Remember accepted corrections.** Store an accepted lane order or pin locally. Repeating the same input should produce the same placement. An automatic layout engine does not need a training run or model request.

For example, a proposed returns route near fulfillment can take a new lane below Test order. While someone reads the catalog audit, that audit stays put. Compare the number of unaffected stations moved, distance moved, collisions and crossings against the prior view. A cleaner drawing that repeatedly moves the reader is a poor trade.

## Accessible operations

Provide a synchronized text outline with equivalent search, dependency traversal, owner questions, preview and cancellation. Tab reaches named controls. Enter opens a selection. Escape returns focus to its station. Provide keyboard alternatives for dragging or zooming, increased text size and reduced motion. Test long labels, a narrow screen and grayscale. A person should always be able to answer “What needs me?” without identifying a color or using a mouse.
