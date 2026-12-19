# From a button to a governed action

A store owner presses **Compare import options**. The map previews two routes. The owner chooses a ten-product pilot and sees a summary of exactly what that choice affects. An authorized action records the decision. A separate, explicit request could ask an agent to prepare a test plan. None of those steps should start a production import.

## Choose the surface by the job

| Surface | Use in the proposal | Boundary |
|---|---|---|
| Figma Design | Editable stations, labels, ports, connectors, variables, component states and interaction studies | The drawings define presentation. A layer's fill cannot establish project state |
| Figma prototype | Rehearse local alternatives or use [Open link](https://help.figma.com/hc/en-us/articles/360040035874-Prototype-actions) to reach a review page | Opening a URL can be repeated by a browser or link preview. A GET must be harmless |
| Figma widget | Place interactive controls and limited shared summaries on the canvas | [Interaction runs on the initiating client](https://developers.figma.com/docs/widgets/how-widgets-run/). [Widget state is shared](https://developers.figma.com/docs/widgets/widget-state/). Keep private drafts elsewhere |
| Figma plugin | Refresh a managed region, bind variables, compare layer changes or repair mappings | [Plugins run on demand](https://developers.figma.com/docs/plugins/). A closed editor cannot host the scheduler |
| Local viewer or web application | Continuous navigation, accessible outline, authenticated previews and action receipts | Can operate independently of the design file. A local-only view can omit all remote services |
| Optional external runner | Observe approved Git events, generate a scheduled review or run a scoped agent job | Requires separate authority, credentials, limits and delivery. A completed job says nothing about the freshness of an open canvas |

**Smallest real bridge.** Start with a link to a read-only review page for a station. Resolve identity and permissions there, render the latest authorized data and require an explicit action for any write. Keep tokens, credentials, customer information and instruction text out of the URL. A view-only collaborator can use a separately authorized review page without receiving repository write access.

## Buttons by effect

| Control | Immediate response | Durable effect |
|---|---|---|
| Find me, Why blocked, What changed | Center the view, trace causes or compare revisions | None |
| Add branch, Compare, Preview | Calculate a hypothetical graph and display the difference | None until a proposal is intentionally saved |
| Defer | Pick a date or triggering event with a reason | A private reminder unless an authorized shared change is explicitly chosen |
| Park work, Resume | Show portability, current authority and the comparison with saved work | A governed transition only after the review succeeds |
| Record choice | Show decision maker, scope, alternatives, risks and expected changes | A proposal or recorded decision with provenance |
| Ask an agent | Show objective, inputs, exclusions, estimated budget and allowed output | At most one authorized job with a result reference |
| Refresh | Read the source and reconcile the view | View data only. Avoid a self-triggering write cycle |

### A proposed round trip

```mermaid
sequenceDiagram
    participant U as Owner
    participant V as Viewer
    participant L as Lattice executor
    participant R as Repository
    U->>V: Preview pilot
    V->>L: Request impact at known revision
    L->>R: Read current scope and rules
    L-->>V: Show differences and exclusions
    U->>V: Confirm this choice
    V->>L: Submit once with operation identity
    L->>R: Recheck authority and base
    alt Changed or denied
        L-->>V: Preserve draft and explain
    else Authorized and current
        L->>R: Submit governed change
        R-->>L: Proposal or recorded revision
        L-->>V: Show actual status and source
    end
```

Bind the preview to project, branch, capability, actor, scope, revision and intended effects. Reauthenticate through the execution environment. A caller-supplied name, editable layer, URL or model response cannot prove authority. Recheck effective rules and any handoff restriction against current state before acting.

Follow the repository's branch and review workflow. An open pull request is pending. Only show a decision as applied to a given branch when a readback of that branch contains the change. Preserve earlier decisions when a later choice supersedes them.

### Asking an agent without giving it the project

For **Draft a pilot checklist**, show the actor precisely what will leave the project. A suitable brief could contain a synthetic sample, the active acceptance criteria, the constraint to preserve SKU identity and a request for a reviewable checklist. Omit credentials, unrelated source files and customer data. A draft result returns as untrusted material for review. The action grants no permission to edit a store or change the active frontier.

When the task genuinely requires code, follow the existing Lattice delegation and import process. Discover compatible parts first, provide applicable contracts and dependencies, then inspect returned source in isolation. A successful run cannot select its own implementation as the adopted provider.

## Keep Figma editable

Maintain one shared variable collection for semantic roles, spacing, text styles and geometry. Bind the station components to roles derived from project facts. Reserve a clearly marked managed region for regenerated tracks and labels. Match instances by project and stable station ID. Preserve unmanaged artwork, pinned positions and approved local adjustments.

If someone duplicates a station in Figma, surface the duplicate mapping. If someone deletes its drawing, offer to restore the missing view. If someone moves a track, keep the project dependencies unchanged. Rebuilding a view should never require an agent to redraw the network by hand.

## Failures that a polished prototype can hide

| Event | Required response for a working integration |
|---|---|
| Two people answer the same question | Keep both proposals. Recalculate the later one against the accepted state |
| Confirmation times out | Look up the original operation before retrying. Return the same receipt for the same request. Reject conflicting reuse of the identity |
| Job is cancelled after partial work | Show actual recorded effects and remaining steps. Avoid promising an automatic undo |
| Connection drops | Keep the draft explicitly unsent. Revalidate access and recompute differences on reconnect |
| A late event follows a newer one | Read the current source again. Never overwrite a fresher view with an older payload |
| Provider is down or budget reached | Use the deterministic brief. Leave the optional job visibly unavailable |
| Scheduled review runs while Figma is closed | Publish only to the approved destination. Show the new revision on the next successful refresh |

Start with manual refresh. Add event-driven reads only for relevant changes, coalesce duplicates and ignore outputs the integration generated itself. A time-based review should run local rules first. None of this requires a persistent coding agent.
