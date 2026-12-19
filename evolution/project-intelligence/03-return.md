# Leaving and resuming work

A developer wants to handle shipping while a store owner checks a finish name. Everything learned during the catalog pilot still matters. The intent is to come back to it. Treat that intent as a first-class part of the work.

## Choose the operation by intent

| Intent | Baseline or proposal | What survives |
|---|---|---|
| Another contributor continues the current task | Existing handoff | A bound session objective, references, assumptions, next steps and scope |
| A discovery changes how the current work should proceed | Existing pivot without releasing the frontier | The active frontier and an additional realization |
| The current approach needs reconsideration | Existing `horizon pivot --return-to-fog` | An uncommitted outcome, a recorded reason and a cleared working frontier |
| The current capability is finished | Existing `horizon reconcile` | Settled state and an idle frontier |
| Work still matters but attention must move elsewhere | **Proposed** suspension and return | A durable return point plus an explicit account of where the changes live |

The [pivot implementation](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/scripts/lattice.ts#L1237-L1304) clears notes, seams and completion criteria when it releases work. Someone using today's CLI should preserve their work and context before that operation. The proposal adds no new command in this revision.

## What a good pause saves

**Recoverable context.** Capture the current outcome, original frontier, grounding revision, references, relevant decisions, scope, evidence, dead ends, unconfirmed assumptions and blockers. Reuse a valid handoff where it already contains these facts. Ask for the next concrete action only when it is missing. A short return point is more useful than an unfiltered transcript.

**Recoverable work.** Record where the actual changes live and whether another machine can read them. A local test database, ignored asset or dirty working tree can be essential even if source changes have been committed. A checkpoint that points to unavailable files can restore the explanation only. Offer an explicit way to preserve or share work under project rules. Never push, stash, overwrite or discard edits as a side effect of opening the map.

**Question and responsibility.** Save the exact choice, who can resolve it, what evidence they need and whether a review date or event was agreed. “Waiting for owner” alone cannot tell a returning contributor what to ask.

> **Example return point**  
> I compared the ten sample listings. Eight matched. The old term “aged brass” occurs on two different variants. An attempted merge collapsed their SKU identities. Compare both with the owner's sample sheet. Keep the SKUs separate. The test store is on the original workstation.

## Preserve first, then release

1. Read the current state, authority, changes and any handoff together. If a baton exists, respect its [admission checks](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/scripts/lattice.ts#L1643-L1659). An acknowledgement for an external reference belongs to that baton.
2. Prepare the return point. Show the user what is local, what is shareable and what remains unsaved. Keep sensitive details out of shared summaries.
3. Make the record durable before releasing the frontier. A local interruption must leave the previous state recoverable. A branch-based change can carry the reviewed summary and corresponding transition in the same commit. Avoid a half-published switch.
4. Recheck the expected source and resolve the current handoff through the existing lifecycle. If the source changed, retain the draft and recompute. A saved checkpoint never grants permission to override a stale handoff.
5. On successful release, the outcome is `uncommitted`. **Paused** is a derived marker for an open return point. Keep the current three stored states. Show an idle frontier until one eligible outcome is deliberately activated.

If the save fails, keep the original frontier. If activation of the next task fails after a successful release, show the idle project and the saved return point. Retrying the same switch should find its prior outcome before attempting any second change.

## What happens on return

A returning contributor opens a comparison. The original context remains intact while the current project supplies the rules.

| Finding | What the person sees | Safe continuation |
|---|---|---|
| Same relevant inputs | Last completed action and saved next step | Offer fresh activation if eligible |
| Files or decisions changed | Affected references and the current rule alongside the old assumption | Revise the next step under the current rule |
| Another capability is active | Both the active work and the requested return point | Stay, finish or deliberately park the active work |
| An unsettled prerequisite was added | The full dependency path and its first unresolved stations | Inspect those prerequisites without activating the blocked task |
| Original machine unavailable | A readable narrative and named missing assets | Locate or reconstruct the work before claiming it was restored |
| A capability was split, renamed or retired | Original ID, history and possible successors | Preserve identity across renames. Require a deliberate mapping for a split |
| Outcome already settled | Historical checkpoint and any unresolved discrepancy | Inspect or propose corrective work |
| Stale baton, governance drift or missing acknowledgement | Exact admission status and source | Resolve the existing restriction before editing |

Create the resumed frontier from current authority, current dependencies and reviewed prior knowledge. Record which return point it used. An older checkpoint can remain useful evidence even after its pending marker is cleared. Never restore a stale session as if its old permissions still applied.

## Whose memory is this?

A project can share a reviewed summary and stable references through version control. Personal notes, drafts, reminder history, layout pins and raw model inputs should remain local by default. An authorized collaborator should be able to recover the shared story without seeing another person's private history.

Retention and deletion policy require a deliberate choice before shipping shared storage. A Git commit can persist in history. Redact before publication. Do not promise that removing a current file erases copies already distributed.
