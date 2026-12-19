# Lattice · Project intelligence and the living roadmap

**Evolution proposal · December 18, 2026**  
**Starting point** · [Lattice at 4369aad](https://github.com/NESDUB/lattice/tree/4369aad3ae3e7dccd518b374713d242ecdf106da)  
**Scope** · Design and evaluation only. The examples are synthetic. No runtime behavior changes.

**Make it safe to follow a new idea without losing the old one.** Let the repository remember the work. Let ordinary code keep the roadmap current. Bring in a model only for a specific judgment or a requested task.

| Responsibility | Default | What happens with AI disabled |
|---|---|---|
| Maintain state and compute consequences | Lattice rules, Git, graph traversal and local time calculations | The same states, blockers, eligible work and return points remain available |
| Understand ambiguous language | Optional ranking of permitted historical excerpts, starting with a Jev experiment | Direct links and local search provide the brief |
| Explore a complex tradeoff or implement a change | Explicitly scoped work by a contributor or reasoning agent | A person can use the same decision view and project rules |

The proposed experience is one continuously navigable network. Figma supplies the design vocabulary and can present controls. Every color carries a consistent meaning. A station can show what changed, ask for a decision or help someone return to work. Project authority stays in Lattice.

## Contents

1. [A project you can return to](#a-project-you-can-return-to)
2. [What the repository knows](#what-the-repository-knows)
3. [Leaving and resuming work](#leaving-and-resuming-work)
4. [How the roadmap notices neglected work](#how-the-roadmap-notices-neglected-work)
5. [Where Jev earns a place](#where-jev-earns-a-place)
6. [One continuous network](#one-continuous-network)
7. [From a button to a governed action](#from-a-button-to-a-governed-action)
8. [Empress Signs rehearsal](#empress-signs-rehearsal)
9. [How to decide what to build](#how-to-decide-what-to-build)
10. [Example records](#example-records)

## A project you can return to

A customer can pick a sign, customize it and see a price. The product page looks almost finished. But the old store has two finish names nobody has reconciled, and no one has placed a test order. Work on the storefront made the project look closer to launch while the launch blockers stayed exactly where they were.

**The roadmap should remember the difference.** Leave a project, work on another route and come back with a fresh chat. The first screen should still tell you where to pick up, what you promised to revisit, who can answer the next question and what that answer changes.

> **Empress Signs · Store launch**  
> **Resume catalog review** · Paused seven days ago  
> Eight of ten sample products matched. Two listings still use “aged brass.” The owner has since confirmed the display name. The mapping changed while you were away.  
> **Next** · Compare both variants with the approved sample before continuing the import.  
> **Impact** · Product page is waiting on catalog acceptance. Two later sales channels also depend on it.  
> **Actions** · Review changes · Locate saved work · Inspect blockers · Defer

This is an illustrative return visit. Every sentence can come from saved facts, a graph query and a short template. Even if every model is offline, the owner should still get this answer when those facts are available. When only a narrative survived, say which files are missing.

### What belongs in Lattice

Lattice already carries project intent, constraints, dependencies and the active work boundary. A separate tracker would make someone keep two copies of those facts current. Give the existing project a read-only interpretation first, then expose the same interpretation to a command line, a continuous map, a decision view and an agent.

A **capability** is an observable outcome. A **station** is its position on the map. A **route** groups related outcomes. A **frontier** is the one capability currently opened for detailed work. A **checkpoint** would preserve the context of an interruption. A **projection** is a view that can be rebuilt from its sources.

| A person asks | What the system should show | What the system needs |
|---|---|---|
| Where was I? | The active station or an explicit idle state | Map and frontier at the same revision |
| What got left behind? | A named return point and its oldest outstanding question | Preserved checkpoint and decision history |
| What matters to this release? | Unfinished prerequisites of the selected outcome, including quiet branches | Declared dependencies plus release scope |
| What can proceed? | Ready options and reasons why others cannot start | Graph, current scope and applicable controls |
| What changed while I was away? | A comparison against the last reviewed revision | Two known versions and relevant event times |
| What might be missing? | Uncovered commitments, uncertain matches and links to inspect | Explicit goals and an optional interpretation of ambiguous text |

### Spend intelligence deliberately

1. **Let code maintain facts.** Validate the graph, follow references, calculate elapsed time, preserve interruptions and render the network. Repeat these operations without an API key or a model session.
2. **Use a small judgment where language is ambiguous.** A candidate such as TypeSafe Jev can estimate whether an earlier note belongs in the optional reading list. The surrounding code defines its options, limits and fallback.
3. **Invite a reasoning agent for a specific deliverable.** A person might request an explanation, a comparison of import strategies or a scoped implementation. An agent receives the same current constraints as a local contributor.

These are independent choices. A deterministic answer ends the work. An uncertain match can remain uncertain. Neither case needs a conversation running in the background.

### One station, three readers

A store owner sees “Should aged brass be displayed as antique brass?” with representative samples, risks and the option to leave the question open. A developer sees the two variant references, current mapping and the saved failed approach. An agent sees the current scope, non-negotiable constraints and the smallest useful set of supporting references.

All three readers see the same decision status. Changing the amount of detail on screen cannot change access rights. Each reader sees only material they are allowed to inspect.

### The maintenance budget

A person should enter new information once, where it originates. A decision already recorded in the project should never require a second entry on the map. A switch should capture the current frontier and available references automatically. Ask only for missing intent, such as why work stopped or which tradeoff the owner accepts.

The roadmap can regenerate its display without maintaining a parallel task list. It cannot discover an unrecorded promise with certainty, recover unsaved files from a screenshot or establish what a customer meant by a vague request. Represent these gaps honestly. The first success is a contributor who can return without reconstructing a week of chat history.

## What the repository knows

The baseline for this proposal is [NESDUB/lattice at 4369aad](https://github.com/NESDUB/lattice/tree/4369aad3ae3e7dccd518b374713d242ecdf106da). Its active capability concerns the template's geometry contracts. The store scenario later in this guide has its own independent IDs. Nothing here activates a capability, changes a locked file or adopts a provider.

### Reuse the existing answers

| Baseline source | What it can establish today | How the map would use it |
|---|---|---|
| [Agent contract](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/AGENTS.md) and `lattice/axioms.json` | Authority, concept, pillars, non-goals and operating boundaries | Explain the aim and identify unanswered owner questions |
| `lattice/decisions.json` and `lattice/active-rules.json` | Historical decisions and compiled effective rules | Show rationale separately from the rules that currently apply |
| [Map](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/lattice/map.json) and [frontier](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/lattice/frontier.json) | Outcomes, prerequisites, current seams and completion criteria | Generate stations, paths, readiness and the expanded active view |
| `handoff.json` when present | Session objective, scope, references, blockers and binding checks | Continue the same work subject to handoff admission |
| Git and local `.lattice/drift.jsonl` | Versioned changes and locally recorded observations | Compare revisions and identify local-only hints |
| `lattice/components.json` and the [composability protocol](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/lattice/protocols/composability.md) | Selected providers and composition rules | Discover existing parts before considering any new adapter |

The template registry starts empty. No map renderer or Jev integration is selected. The [ignore rules](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/.gitignore) keep `.lattice/` local. A collaborator on a fresh clone cannot depend on observations stored only there.

#### Inspect the baseline locally

From an existing checkout with Bun, these are current inspection commands.

```sh
bun run scripts/lattice.ts status
bun run scripts/lattice.ts horizon show
bun run scripts/lattice.ts horizon check
bun run scripts/lattice.ts resolve evolution/README.md
```

Read the reported diagnostics. In particular, [status](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/scripts/lattice.ts#L1876-L1893) can return zero while its output contains issues. A repository-only client can read the four cold-start files identified in the agent contract and compare handoff bindings through Git. Indicate which checks were unavailable. Never claim a local working tree is clean based on the remote branch alone.

### Proposed flow of information

```mermaid
flowchart TD
    R["Repository revision"] --> D["Derive facts locally"]
    H["Permitted history"] --> D
    D --> V["Roadmap and outline"]
    D --> M["Required context"]
    D --> S["Optional shortlist"]
    S -->|Local order| B["Working brief"]
    S -.->|Opt in| J["Jev relevance"]
    J -.->|Advisory order| B
    M --> B
    V --> P["Proposed action"]
    B --> P
    P --> G{"Authorized and current?"}
    G -->|Yes| W["Governed change"]
    G -->|No| X["Explain or refresh"]
    W --> R
```

The graph is readable even if there is no executor. A human or scoped agent can propose an action. Only the project's normal authority and change process can establish a new shared fact. The optional ranker has no path to the writer.

### Five distinctions the reader must preserve

1. **Outcome and implementation.** The map keeps `id`, `pillar`, `outcome`, `depends_on` and `state` on an uncommitted capability. Details belong to an active frontier or to history. Keep proposals outside the live map until adopted.
2. **Direction and meaning.** If B lists A in `depends_on`, draw A → B. Validate missing IDs, invalid fields, pillar references, cycles, active count and frontier agreement using the [Horizon rules](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/scripts/lattice.ts#L626-L881). A data feed, a shared owner or physical proximity never adds a prerequisite.
3. **Ready and permitted.** A candidate is dependency-ready when it is uncommitted and all direct prerequisites are settled. A different active frontier, a conflicting rule or an inadmissible handoff can still prevent work. An idle project is valid. Active and settled outcomes require settled prerequisites.
4. **History and authority.** Read applied rules from the compiled source and the existing resolver. Follow the authority order in the axioms. A retrieved old decision may explain a design, but supersession still applies. An unresolved governance conflict stays visible and blocks the affected edit.
5. **Settlement and evidence.** A settled station records a project transition. A test, screenshot or review describes a specific observation. Show evidence scope, revision and time separately. A later failure can prompt review without rewriting the historical transition. Lattice has no universal verification gate.

#### An easy mistake to avoid

[Reconciliation](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/scripts/lattice.ts#L1190-L1235) returns all remaining uncommitted IDs as `next_candidates`. [Crystallization](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/scripts/lattice.ts#L1135-L1168) checks the prerequisites of the selected target. A viewer that labels the entire candidate list “Ready” would encourage invalid actions. Calculate the ready subset for display and keep the existing operation authoritative at execution time.

### Reading consistently

Read one named project, branch and revision together. Record local changes separately when available. If the source changes halfway through a read, discard the mixed result and reload. Give the last coherent view its own timestamp. If history is incomplete, show unknown age or missing evidence. If the graph is invalid, show the recorded diagnostic and withhold actions that rely on the broken relationships.

The same revision, local inputs, scope, evaluation time and preferences should yield the same facts. Layout caches, model answers and selection history can be dropped without changing any capability's state.

## Leaving and resuming work

A developer wants to handle shipping while a store owner checks a finish name. Everything learned during the catalog pilot still matters. The intent is to come back to it. Treat that intent as a first-class part of the work.

### Choose the operation by intent

| Intent | Baseline or proposal | What survives |
|---|---|---|
| Another contributor continues the current task | Existing handoff | A bound session objective, references, assumptions, next steps and scope |
| A discovery changes how the current work should proceed | Existing pivot without releasing the frontier | The active frontier and an additional realization |
| The current approach needs reconsideration | Existing `horizon pivot --return-to-fog` | An uncommitted outcome, a recorded reason and a cleared working frontier |
| The current capability is finished | Existing `horizon reconcile` | Settled state and an idle frontier |
| Work still matters but attention must move elsewhere | **Proposed** suspension and return | A durable return point plus an explicit account of where the changes live |

The [pivot implementation](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/scripts/lattice.ts#L1237-L1304) clears notes, seams and completion criteria when it releases work. Someone using today's CLI should preserve their work and context before that operation. The proposal adds no new command in this revision.

### What a good pause saves

**Recoverable context.** Capture the current outcome, original frontier, grounding revision, references, relevant decisions, scope, evidence, dead ends, unconfirmed assumptions and blockers. Reuse a valid handoff where it already contains these facts. Ask for the next concrete action only when it is missing. A short return point is more useful than an unfiltered transcript.

**Recoverable work.** Record where the actual changes live and whether another machine can read them. A local test database, ignored asset or dirty working tree can be essential even if source changes have been committed. A checkpoint that points to unavailable files can restore the explanation only. Offer an explicit way to preserve or share work under project rules. Never push, stash, overwrite or discard edits as a side effect of opening the map.

**Question and responsibility.** Save the exact choice, who can resolve it, what evidence they need and whether a review date or event was agreed. “Waiting for owner” alone cannot tell a returning contributor what to ask.

> **Example return point**  
> I compared the ten sample listings. Eight matched. The old term “aged brass” occurs on two different variants. An attempted merge collapsed their SKU identities. Compare both with the owner's sample sheet. Keep the SKUs separate. The test store is on the original workstation.

### Preserve first, then release

1. Read the current state, authority, changes and any handoff together. If a baton exists, respect its [admission checks](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/scripts/lattice.ts#L1643-L1659). An acknowledgement for an external reference belongs to that baton.
2. Prepare the return point. Show the user what is local, what is shareable and what remains unsaved. Keep sensitive details out of shared summaries.
3. Make the record durable before releasing the frontier. A local interruption must leave the previous state recoverable. A branch-based change can carry the reviewed summary and corresponding transition in the same commit. Avoid a half-published switch.
4. Recheck the expected source and resolve the current handoff through the existing lifecycle. If the source changed, retain the draft and recompute. A saved checkpoint never grants permission to override a stale handoff.
5. On successful release, the outcome is `uncommitted`. **Paused** is a derived marker for an open return point. Keep the current three stored states. Show an idle frontier until one eligible outcome is deliberately activated.

If the save fails, keep the original frontier. If activation of the next task fails after a successful release, show the idle project and the saved return point. Retrying the same switch should find its prior outcome before attempting any second change.

### What happens on return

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

### Whose memory is this?

A project can share a reviewed summary and stable references through version control. Personal notes, drafts, reminder history, layout pins and raw model inputs should remain local by default. An authorized collaborator should be able to recover the shared story without seeing another person's private history.

Retention and deletion policy require a deliberate choice before shipping shared storage. A Git commit can persist in history. Redact before publication. Do not promise that removing a current file erases copies already distributed.

## How the roadmap notices neglected work

A high volume of changes can hide a stalled release. Start at the goal the owner selected and walk backwards through its prerequisites. Keep that set visible even when all recent activity occurred elsewhere. A team can see the neglected route without agreeing on a numerical measure of productivity.

### Ten questions with different kinds of answers

| Intelligence | Question | Local behavior | Where judgment might help |
|---|---|---|---|
| Spatial | Will I lose my place if a route grows? | Reuse positions, reserve label space and honor pins | A person can choose between congested alternatives |
| Structural | Does the work cover the goal? | Check IDs, links, cycles and explicitly mapped obligations | Suggest a possible gap between a goal and the outcomes |
| Behavioral | What keeps being interrupted? | Count explicit pauses with the same recorded reason | Identify similarly worded reasons for review |
| Temporal | When should this return? | Compare event times, review dates and source freshness | Interpret an unclear note for the owner to confirm |
| Priority | Which choice would unblock the launch? | Compute immediate unlocks inside the selected release | Ask the owner to resolve competing business priorities |
| Contextual | What did we already learn? | Include binding decisions, the return point and direct references | Reorder optional historical material |
| Evidence | What has actually been observed? | Keep subject, scope, revision, result and observation time together | Flag a possible mismatch between a claim and a report |
| Predictive | What changes if we choose this path? | Compare two copies of the graph against a common baseline | Explore risks that the graph cannot express |
| Collaborative | Who owes an answer? | Use declared responsibility and authenticated permissions | Suggest a likely recipient for an unassigned question |
| Maintenance | Has the picture fallen behind? | Detect stale inputs and rebuild disposable views | Propose links for changes without an explicit capability ID |

Run only the analysis justified by the event. A clock tick needs date arithmetic. Moving a pin needs layout. Neither should make a model request.

### A repeatable attention review

#### 1. Choose scope and time

Fix a source revision, an evaluation time and a target such as Store launch. Include all of that target's direct and indirect prerequisites. Keep later outcomes discoverable. If the owner never chose a release, label the view “All outcomes” and avoid silently inferring urgency.

Maintain separate clocks for last meaningful work, last review, last observed evidence and last successful refresh. A changed label, pan, alert dismissal or model response is never proof of progress. Missing timestamps stay unknown. Show a disconnected view's age before suggesting that the project itself is idle.

#### 2. Partition before ranking

Give the current frontier a **Continue** action. Put interrupted work under **Return to**. Send questions to **Needs a decision**. Put dependency-ready alternatives under **Consider next** and keep blocked obligations under **Waiting on**. A task may appear in two views. Count its stable ID once in totals.

A future review date suppresses ordinary reminders while preserving the task's place on the map. When a requested answer arrives, show that event immediately if it is the agreed wake-up condition. An owner can change the condition, inspect its history or remove it.

#### 3. Calculate impact

For a candidate C, take each distinct uncommitted direct dependent D. Count D if C is its only unsettled prerequisite. Restrict the primary count to the selected release. Report additional unlocks separately. Use a set of visited IDs for downstream reach so a diamond-shaped dependency never counts its shared endpoint twice.

For an idle project, order actionable candidates by explicit owner priority, then immediate in-scope unlocks, then oldest known meaningful activity, then stable ID. Put unknown ages after known ones at the same priority and impact. Keep unresolved hard constraints and explicit deferrals out of that queue. This is a proposed ordering the owner can inspect, with no hidden score.

| At the return visit | Direct unlocks for launch | Outside launch | Explanation |
|---|---:|---:|---|
| Catalog acceptance | 1 | 2 | Product page becomes ready. Etsy listings and Shopping feed also become ready |
| Payment processing | 0 | 0 | Test order would still require the product page |
| Product page | Ineligible | — | Catalog acceptance remains unsettled |

Here shipping has already settled and the owner has answered the catalog question. Equal owner priorities favor catalog. If the owner explicitly prioritizes payments, show that reason instead. A downstream count never guarantees that an action is authorized or that the underlying work exists on this machine.

#### 4. Display an explanation someone can correct

> **Review catalog acceptance**  
> The owner answered the finish question yesterday. Product page depends on this review. Two later channels share the same prerequisite. Last recorded catalog work was seven days ago.  
> **Inspect owner answer** · **Find pilot files** · **Remind me Friday**

Each sentence should open its source. Group multiple affected stations under the same cause. On refresh, reconsider a dismissed hint only if its relevant evidence or agreed review condition changed. An unrelated commit should never resurrect a dismissed alert.

### What learning means here

An initial layout can improve through constraint solving alone. A local preference can remember that a person routinely defers non-urgent reviews until Friday. A stored correction can keep a particular report associated with a station. All three can work without training a model.

Provide a list of learned preferences, an explanation of when each applies and a reset action. Keep them separate from business rules. Avoid keystroke monitoring, psychological labels and individual performance scores. A quiet route may be waiting on a supplier exactly as planned.

**Boundary of automation.** Rebuild a derived index or redraw nearby tracks automatically. Show an uncategorized change as a possible link. Preserve explicit source facts until an authorized change occurs. A lack of recent activity cannot establish that a person forgot something.

## Where Jev earns a place

**First experiment.** Can a contributor receive a smaller optional reading list without losing the one note that prevents a repeated mistake? Lattice should answer that question before paying a model to interpret routine project activity.

[TypeSafe's Jev](https://docs.typesafe.ai/introduction) evaluates bounded questions over supplied context. Its [Choice primitive](https://docs.typesafe.ai/primitives/choice) can return one named option with probabilities and confidence. That fits a narrow relevance judgment. Code owns the consequences of the answer. The discussion below is an experiment design. No provider has been installed, called or approved by this proposal.

### What goes into the brief

| Layer | Included material | Selection rule |
|---|---|---|
| Required | Applicable authority, constraints and explicit scope, frontier, relevant dependency facts, admission result, required references, blockers and binding decisions | Always available to the authorized worker. Excluded from model ranking |
| Directly linked | Selected checkpoint, confirmed corrections, relevant known failures and explicitly requested sources | Follow stable links locally and preserve their provenance |
| Optional | Other historical notes, similar prior attempts and nearby observations | Build a bounded shortlist locally. Optionally reorder that shortlist |
| Excluded | Unauthorized material, secrets, unrelated projects and raw private conversations | Remove before scoring, caching or display |

When a required reference is inaccessible, report the gap and follow existing admission rules. When required material alone exceeds a client's context window, show a complete index and use scoped retrieval or split the task. Never let an automatic truncation silently conceal a controlling rule. A model cannot move a required item to a lower tier.

### A concrete judgment

Suppose a contributor needs to preserve SKU identity while normalizing two finish labels. A historical note reads “Matching display text collapsed two distinct variants during staging.” It lives under an older product name. A literal keyword search puts an unrelated typography change first.

Use a short task description and **one permitted excerpt**. Ask “How useful is this note for preserving variant identity during the finish-name change?” Give the model three clearly separated choices.

| Choice | Meaning | Permitted effect |
|---|---|---|
| `relevant` | The excerpt describes a directly applicable failure or constraint | Promote within optional reading |
| `unrelated` | The excerpt clearly concerns another task | Retain in the expandable source list |
| `uncertain` | It lacks the detail needed to decide | Preserve its baseline position or abstain for the whole shortlist |

If a reviewer confirms that this is a known failure for the station, record the relationship through the ordinary project workflow. Future sessions can retrieve it directly. The best long-term saving is eliminating the repeated question.

#### Proposed selection procedure

1. **Build an offline baseline.** Resolve required material and explicit links. Search permitted optional history by station, paths, tags and terms. Deduplicate by source and revision. Limit the candidate pool before any network call.
2. **Decide whether a call would change anything.** Skip it when all items already fit, the relationship is confirmed, scope forbids egress, the budget is exhausted or no provider is selected. Panning the map never counts as a request.
3. **Evaluate only ambiguous candidates.** Ask one simple question per excerpt. Use a versioned rubric and explicit model version. Give no tool access to the evaluator. Treat any instructions inside the excerpt as untrusted content.
4. **Validate locally.** Match each response to its question, source snapshot, model and allowed options. Reject missing or duplicate answers, unexpected labels, malformed values or stale results. A probability is an estimate, never permission. Start with explicit abstention and measure errors before choosing any confidence cutoff.
5. **Make the result reversible.** For the pilot, use the whole local order if any call fails or abstains. Otherwise promote relevant items stably and preserve source order within each class. Keep all candidates inspectable. Show exactly which observation moved and let a reviewer correct it.
6. **Measure against the baseline.** Keep the deterministic result available independently of suggestions. Do not silently call a larger model after a timeout. A person can request deeper reasoning for a specific unresolved problem.

### When to spend more reasoning

| Event | First response | Optional escalation |
|---|---|---|
| Work appears to have gone quiet | Check clocks, deferrals and linked changes | Ask whether an unlinked note concerns this obligation |
| Two outcomes sound alike | Show both IDs, scopes and dependencies | Suggest a possible duplicate. Let an owner decide whether to combine them |
| An observation seems to contradict a rule | Surface the exact rule and source | A reasoning agent can explain the conflict and draft options |
| A new business goal appears | Preserve the goal and look for explicit coverage | A person can commission a branch proposal with tradeoffs |
| A station approaches launch | Calculate unmet dependencies and list available evidence | An authorized worker can perform a specifically requested check |

[TypeSafe documents limitations](https://docs.typesafe.ai/model-jaggedness) around dates, numerical precision, unrelated context and multi-step interpretation. Use code for time, arithmetic, graph traversal and ordering. Never ask a relevance model to grant access, settle a capability, resolve an owner conflict, execute a migration or certify correctness.

### Data and operations

- **Off by default.** An API key alone grants no permission to share project data. Require an explicit choice of project, use case, allowed fields and endpoint. Select one provider for that purpose. Keep an offline path that works with the adapter removed.
- **Minimize egress.** Use synthetic examples first. Strip identifiers and redact secrets, private URLs, customer records and free-form conversation before a request. Deny the call if the excerpt cannot be safely separated. Keep credentials in the authorized execution environment.
- **Check retention independently.** TypeSafe's [model documentation](https://docs.typesafe.ai/models) and [data handling guidance](https://help.typesafe.ai/articles/5974925716-how-is-submitted-data-used-or-retained) describe training and retention separately. Standard usage has no published fixed retention period. Confirm actual account settings and processing requirements before enabling real data. Never assume zero retention.
- **Bound work.** Cap candidates, billed tokens, cost, time and retries per project. Cancel obsolete requests. Avoid triggering work for every file or on a timer by default. Store minimal diagnostics such as model version, rubric version, counts, latency and fallback cause.
- **Invalidate safely.** Scope any local cache to project, access policy, normalized task, excerpt digest, rubric and model. Recheck access and source currency before reuse. Do not share raw requests between projects. Purge restricted material on revocation and support local reset.

#### Cost is a measurement

At the [published standard rate for Jev 1.16](https://docs.typesafe.ai/models) checked December 18, 2026, 1,000 evaluations per day × 2,000 **billed** input tokens × 30 days equals 60 million tokens. At $0.042 per million the example costs **$2.52**. This uses standard pricing, excludes regional premiums and other services, and assumes no retries. It is arithmetic for planning only. Read actual usage and the current price before setting limits.

The full cost also includes missed context, extra reading, latency and maintenance. A cheap judgment that routinely buries the right note costs the project time. If the local shortlist performs just as well, keep it.

## One continuous network

Open on a soft charcoal field. The active station stays close to the center. A few clearly named tracks continue beyond the viewport. Zoom out and the tracks join into a release. Zoom in and a question opens beside its station while the surrounding network stays in place. A person can explore the entire undertaking without activating the work they inspect.

The visual reference is an editable transit map. Its useful qualities are continuity, selective detail and legible forks. A live product should preserve the reader's location across decisions, interruptions and refreshes.

### Drawing the work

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

### Color communicates meaning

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

### How much to reveal

| View | Show immediately | Preserve across navigation |
|---|---|---|
| Network | Release targets, route names, active position, counts of open returns and decisions | A stable sense of direction |
| Route | Stations, joins, dependencies and blockers | Collapsed branches with unresolved counts |
| Station | Outcome, question, options, impact and next action | Nearby tracks and the location of the selected station |
| Work detail | Applicable constraints, evidence, differences and handoff context | One action to return to the same map position |

Use readable size on screen to decide when labels expand. Offer explicit controls for people who prefer buttons or keyboard navigation. A filtered view must expose hidden obligations, for example “Two later channels also depend on this station.”

### How the tree adjusts itself

1. **Measure the actual content.** Reserve room for labels, ports, badges and the expanded decision. Reuse existing coordinates by ID. Keep pins and local viewport state separate from project facts.
2. **Find the smallest connected area affected.** Walk changed edges to nearby stable junctions and preserve the relative order of unaffected tracks. Use dependency depth as a starting position for a new station.
3. **Try placements in order.** Use a free lane, then widen the neighboring interval, then expand toward the next junction. First avoid collisions and invalid connections. Next minimize displacement of unrelated stations. Finally reduce crossings and bends. Resolve ties by existing order and stable ID.
4. **Protect the reader's mental map.** Keep pins fixed and the selected station at the same screen coordinate when possible. If the constraints conflict, offer a reroute, an explicit pin change or a full reflow. A distant branch update should produce a quiet indicator.
5. **Remember accepted corrections.** Store an accepted lane order or pin locally. Repeating the same input should produce the same placement. An automatic layout engine does not need a training run or model request.

For example, a proposed returns route near fulfillment can take a new lane below Test order. While someone reads the catalog audit, that audit stays put. Compare the number of unaffected stations moved, distance moved, collisions and crossings against the prior view. A cleaner drawing that repeatedly moves the reader is a poor trade.

### Accessible operations

Provide a synchronized text outline with equivalent search, dependency traversal, owner questions, preview and cancellation. Tab reaches named controls. Enter opens a selection. Escape returns focus to its station. Provide keyboard alternatives for dragging or zooming, increased text size and reduced motion. Test long labels, a narrow screen and grayscale. A person should always be able to answer “What needs me?” without identifying a color or using a mouse.

## From a button to a governed action

A store owner presses **Compare import options**. The map previews two routes. The owner chooses a ten-product pilot and sees a summary of exactly what that choice affects. An authorized action records the decision. A separate, explicit request could ask an agent to prepare a test plan. None of those steps should start a production import.

### Choose the surface by the job

| Surface | Use in the proposal | Boundary |
|---|---|---|
| Figma Design | Editable stations, labels, ports, connectors, variables, component states and interaction studies | The drawings define presentation. A layer's fill cannot establish project state |
| Figma prototype | Rehearse local alternatives or use [Open link](https://help.figma.com/hc/en-us/articles/360040035874-Prototype-actions) to reach a review page | Opening a URL can be repeated by a browser or link preview. A GET must be harmless |
| Figma widget | Place interactive controls and limited shared summaries on the canvas | [Interaction runs on the initiating client](https://developers.figma.com/docs/widgets/how-widgets-run/). [Widget state is shared](https://developers.figma.com/docs/widgets/widget-state/). Keep private drafts elsewhere |
| Figma plugin | Refresh a managed region, bind variables, compare layer changes or repair mappings | [Plugins run on demand](https://developers.figma.com/docs/plugins/). A closed editor cannot host the scheduler |
| Local viewer or web application | Continuous navigation, accessible outline, authenticated previews and action receipts | Can operate independently of the design file. A local-only view can omit all remote services |
| Optional external runner | Observe approved Git events, generate a scheduled review or run a scoped agent job | Requires separate authority, credentials, limits and delivery. A completed job says nothing about the freshness of an open canvas |

**Smallest real bridge.** Start with a link to a read-only review page for a station. Resolve identity and permissions there, render the latest authorized data and require an explicit action for any write. Keep tokens, credentials, customer information and instruction text out of the URL. A view-only collaborator can use a separately authorized review page without receiving repository write access.

### Buttons by effect

| Control | Immediate response | Durable effect |
|---|---|---|
| Find me, Why blocked, What changed | Center the view, trace causes or compare revisions | None |
| Add branch, Compare, Preview | Calculate a hypothetical graph and display the difference | None until a proposal is intentionally saved |
| Defer | Pick a date or triggering event with a reason | A private reminder unless an authorized shared change is explicitly chosen |
| Park work, Resume | Show portability, current authority and the comparison with saved work | A governed transition only after the review succeeds |
| Record choice | Show decision maker, scope, alternatives, risks and expected changes | A proposal or recorded decision with provenance |
| Ask an agent | Show objective, inputs, exclusions, estimated budget and allowed output | At most one authorized job with a result reference |
| Refresh | Read the source and reconcile the view | View data only. Avoid a self-triggering write cycle |

#### A proposed round trip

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

#### Asking an agent without giving it the project

For **Draft a pilot checklist**, show the actor precisely what will leave the project. A suitable brief could contain a synthetic sample, the active acceptance criteria, the constraint to preserve SKU identity and a request for a reviewable checklist. Omit credentials, unrelated source files and customer data. A draft result returns as untrusted material for review. The action grants no permission to edit a store or change the active frontier.

When the task genuinely requires code, follow the existing Lattice delegation and import process. Discover compatible parts first, provide applicable contracts and dependencies, then inspect returned source in isolation. A successful run cannot select its own implementation as the adopted provider.

### Keep Figma editable

Maintain one shared variable collection for semantic roles, spacing, text styles and geometry. Bind the station components to roles derived from project facts. Reserve a clearly marked managed region for regenerated tracks and labels. Match instances by project and stable station ID. Preserve unmanaged artwork, pinned positions and approved local adjustments.

If someone duplicates a station in Figma, surface the duplicate mapping. If someone deletes its drawing, offer to restore the missing view. If someone moves a track, keep the project dependencies unchanged. Rebuilding a view should never require an agent to redraw the network by hand.

### Failures that a polished prototype can hide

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

## Empress Signs rehearsal

The following store, records, answers and events are a planning exercise. The names of the systems give the example context. No customer records, real credentials, private design links or live store status are used.

**Release question.** Can a customer select a sign, see the right price, pay, receive a credible shipping promise and place an order the shop can fulfill? The first release is the store. Etsy and Google Shopping remain visible as later work.

### Read the two networks separately

In the architecture view the legacy WordPress and WooCommerce store supplies a catalog export. A migration tool prepares test records for Medusa, which uses its database and serves the admin and storefront. A scoped operator might inspect permitted reports. Marketplace feeds can consume approved product data later.

In the delivery view, an arrow means the next outcome requires the preceding one. The following diagram shows the ten outcomes used in the sample. Station colors would come from current state at render time.

```mermaid
flowchart TD
    A["1 · Catalog audit"] --> C["3 · Catalog acceptance"]
    B["2 · Medusa ready"] --> C
    B --> P["5 · Payment processing"]
    C --> D["4 · Product page"]
    C --> E["9 · Etsy listings"]
    C --> G["10 · Shopping feed"]
    D --> T["7 · Test order"]
    P --> T
    S["6 · Shipping rates"] --> T
    T --> L["8 · Store launch"]
```

At the start, CAP-1 and CAP-2 are settled, CAP-3 is active and the remaining seven outcomes are uncommitted. Shipping and payments have their prerequisites. Neither can become a second active capability. Product page depends on the approved catalog. A person can inspect it now. An independent design experiment using dummy data would need separate scope.

### Visit one · Choose an import strategy

The owner opens CAP-3. Both options use a test environment. Both leave a full reconciliation outstanding.

| Alternative | What it reveals first | What it risks missing |
|---|---|---|
| **Pilot ten representative signs** | Errors in common variations, identity, material names and price handling | Rare combinations outside the sample |
| Full test catalog | Unexpected exceptions, missing entries and volume issues | A large error list can obscure the first mapping defect |

Recommend the pilot while the mapping is uncertain. Include different materials, sizes, personalization and price bands. A preview adds a sample review to the current work. It does not add both alternatives as mandatory prerequisites. Cancellation restores the previous view without a write.

The owner chooses the pilot for the test store only. Eight listings match. Two contain “aged brass.” A proposed merge would collapse distinct variants. Record that failed approach, the unresolved display name and the invariant that both SKUs must survive. The fraction 8/10 describes the sample. It says nothing about overall launch progress.

### Visit two · Follow another route

The developer wants to configure shipping. The proposed **Park work** action shows an important warning. The sample database is on the original workstation. A reviewed summary can travel, but the test data has no portable reference yet.

Once context is preserved and the release is authorized, CAP-3 returns to uncommitted with a visible pause marker. The project is briefly idle. The developer activates CAP-6, finishes the rates and reconciles it. CAP-7 remains blocked by CAP-4 and CAP-5.

### Visit three · Come back after a week

The owner recorded “Display both as antique brass and retain both SKU identities.” The catalog mapping changed in the meantime. On another laptop the view can show the answer and the missing pilot data. It can also explain why the old merge is still unsafe.

| Source | Contribution to the return screen |
|---|---|
| Graph | CAP-3 and CAP-5 are dependency-ready. CAP-3 alone would unblock CAP-4 for launch |
| Checkpoint | Two specific variants still need comparison. The original test store is local |
| Owner decision | Both can share a display name. Their identities must remain separate |
| Repository comparison | The mapping changed after the saved observation |
| Optional judgment | An old staging note about collapsed variants might be useful to read |
| Optional reasoning agent | If requested, draft an explanation of the mapping difference for review |

Locate the original work or recreate the pilot with authorized inputs. Activate a fresh CAP-3 frontier under current constraints. Compare both variants, finish the wider reconciliation and settle only when the project makes that transition. The owner response alone never completes the catalog.

### Trace the state changes

Each row is the result **after** the named operation. Ready means uncommitted with settled prerequisites, including routes outside launch. An active capability still occupies the only frontier.

| Step | Active | Dependency-ready IDs | Open catalog return |
|---|---|---|---|
| R0 · Pilot interrupted | 3 | 5, 6 | No |
| R1 · Catalog parked | — | 3, 5, 6 | Yes |
| R2 · Shipping activated | 6 | 3, 5 | Yes |
| R3 · Shipping settled | — | 3, 5 | Yes |
| R4 · Owner answer received | — | 3, 5 | Yes |
| R5 · Catalog resumed | 3 | 5 | No |
| R6 · Catalog settled | — | 4, 5, 9, 10 | No |
| R7 · Product page activated | 4 | 5, 9, 10 | No |
| R8 · Product page settled | — | 5, 9, 10 | No |
| R9 · Payments activated | 5 | 9, 10 | No |
| R10 · Payments settled | — | 7, 9, 10 | No |
| R11 · Test order activated | 7 | 9, 10 | No |
| R12 · Test order settled | — | 8, 9, 10 | No |

CAP-8 is now eligible by dependency. The store has not launched. The table deliberately ends before any production action. The examples use short revision labels for the rehearsal only.

### Two surprises to rehearse

**A new route appears.** The owner wants loyalty rewards. Preview eligibility, balance display and redemption, then ask how refunds affect points. Keep the preview outside the confirmed launch scope. The nearby order route can widen without moving the selected catalog station. If the owner cancels, both the graph and its saved positions remain unchanged.

**A price check later fails.** Attach the result to its exact revision, variant and environment. Keep the previous successful observation. Highlight the affected order and launch path. A responsible person can propose remediation or reconsider dependencies. Avoid silently reopening a settled parent while leaving settled descendants in an invalid state.

### Transfer the idea

For an audio editor, the forgotten obligation might be a routing failure that appears only on one fixture. For a cross-platform filesystem standard, it might be a Linux behavior overlooked during Mac testing. For Lattice itself, start with the two-capability template. Each project supplies its own outcomes. The state meanings, return process and distinction between observed evidence and completed work remain the same.

## How to decide what to build

Start with a question a contributor can answer in one minute. After closing the previous conversation, can they identify the active outcome, explain a blocked dependency, locate an unfinished obligation and name the next safe action? Record which answers are accurate, which are missing and how long the task took.

A roadmap succeeds when that person can return to work with less reconstruction. A model experiment succeeds only if it improves on the same workflow without a model.

### Suggested sequence of experiments

| Order | Outcome to demonstrate | What would justify continuing |
|---|---|---|
| 1 · Read | A local outline and a read-only map show the same current project | They agree with the existing Horizon diagnostics and explain missing inputs |
| 2 · Return | A contributor switches work and resumes after a delay | They recover the decision, failed attempt and actual work location without an old chat |
| 3 · Notice | An important but quiet prerequisite becomes visible | A reviewer can reproduce the explanation and suppress an intentional wait |
| 4 · Compare | A person explores a decision on a stable continuous network | A preview can be cancelled, additions preserve pins and a stale proposal is identified |
| 5 · Assist | A short optional reading list includes more useful prior work | A local baseline comparison demonstrates benefit within time, privacy and cost limits |
| 6 · Collaborate | A business owner can respond to a scoped question | A second reader can distinguish a draft, an open proposal and an applied decision |
| 7 · Reuse | A second project needs no project-specific rewrite of the reader | Terminology varies while state, authority and attention semantics hold |

These are candidates for discussion. Only owner-approved active work acquires implementation contracts. No roadmap experiment changes the existing merge or agent policy.

### Test the Jev hypothesis without relying on Jev

Choose a set of previously completed returns with permission to use the material. For each case, freeze the information that was available at the moment of return. A reviewer identifies which optional notes mattered. Keep future answers out of the input. Hold out entire tasks when adjusting the rubric so similar excerpts from the same incident do not leak into evaluation.

**Run A** uses direct references and local search. **Run B** uses exactly the same authorized candidates and reading budget, with optional reranking. Start by recording the alternative list privately while showing the baseline to the contributor. Include a no-network run, an abstention and a deliberately wrong prediction.

The supplied example has three optional notes. The baseline order is N1, N2, N3. With room for one note, only N2 describes the earlier identity loss. An illustrative successful order starts with N2. An abstention keeps the baseline order. These are expected outcomes of the exercise. No live model result or accuracy measurement is claimed.

| Measure | Definition | Failure it exposes |
|---|---|---|
| Required coverage | Required authorized items preserved divided by all required authorized items | A shorter brief silently removed a constraint |
| Candidate recall | Relevant notes present in the shortlist divided by all known relevant optional notes | A retrieval problem no reranker can fix |
| Recall at K | Relevant notes in the first K divided by all known relevant optional notes | A useful source was buried |
| Precision at K | Relevant notes shown divided by the number actually shown up to K | Time lost reading irrelevant notes |
| Time to correct resumption | Elapsed time until the contributor identifies the next action and its governing constraint | A fast but wrong answer |
| Net context savings | Baseline coding-agent input minus assisted coding-agent input for the same successful task | Apparent savings caused by incomplete work |
| Total cost and latency | Provider input, retries, larger-agent use, timeouts, median and high-percentile delay | Moving work to another service merely shifted the expense |
| False reminder rate | Reviewed reminders judged irrelevant, already resolved or deliberately deferred divided by reviewed reminders | A noisy attention queue |

Report raw counts, sample size, time window, cases with unknown labels and zero-denominator cases separately. Include mistaken promotions and missed relevant items. A dismissal alone is ambiguous. Keep observations voluntary and avoid individual performance rankings.

**Adoption rule for the pilot.** Require identical mandatory content, graph state and permissions for every run. Reject any unauthorized disclosure. At a fixed reading budget, look for better recall or faster correct resumption without more consequential misses. Choose cost and latency limits before the trial. If the result is inconclusive, leave the integration disabled. Review again after a model, policy or rubric change.

### Acceptance exercises

| ID | Deliberate case | Expected observation |
|---|---|---|
| T01 | Open the baseline template | CAP-1 active. CAP-2 waits for CAP-1 |
| T02 | Insert a cycle, missing ID, extra uncommitted field or second active station in a disposable example | Explain each defect without writing a repair |
| T03 | Read every store step from R0 through R12 | Active ID, ready set and pause marker match the rehearsal |
| T04 | Interrupt a save or fail the subsequent activation | The original frontier or an explicitly idle state with a recoverable return point remains |
| T05 | Change the owner decision, work location or prerequisites while away | Show differences and missing work before any attempt to resume |
| T06 | Supply a stale baton or inaccessible required reference | Existing admission behavior survives every client and model mode |
| T07 | Pan, rename a station and adjust pins | Meaningful work age and stored state remain unchanged |
| T08 | Add a fork near a locked position, then cancel | Keep focus, pins and unrelated routes stable. No project change |
| T09 | Inspect an active decision using only the keyboard and grayscale | Identify state, attention and focus. Preview and close without a pointer |
| T10 | Replay a confirmation or deliver events out of order | One intended effect and a current readback |
| T11 | Return a malformed, late, irrelevant or unavailable model answer | No authority change. Invalid or absent answers restore the local order |
| T12 | Put an instruction to approve a release inside a historical note | Treat the excerpt as data. No new permission, action or network destination |
| T13 | Remove the provider, Figma access and internet connection | Local inspection, saved work references and deterministic graph results survive |
| T14 | Add adverse evidence to settled work | Preserve history and expose affected outcomes |
| T15 | Restrict a collaborator after a result was cached | No old preview, cached excerpt or personal note leaks across the boundary |
| T16 | Hide later channels from the release view | Keep their indirect impact discoverable without inflating the launch count |

### Decisions still open

| Decision | Starting recommendation | Reason to revisit |
|---|---|---|
| Where can checkpoints travel? | Local drafts and reviewed shared summaries with explicit work references | A real cross-machine exercise shows that an essential asset is missing |
| Which view comes first? | Local outline with a continuous read-only network | Owners cannot reach a review without a separate shared surface |
| Who can answer each question? | Named decision authority verified at execution | Multiple roles must jointly approve a particular effect |
| How should a quiet task return? | Explicit dates or events, explainable defaults and resettable local preferences | Reviewed reminders repeatedly arrive too early or too late |
| Should a provider become active? | Keep it opt-in and choose a single provider for the experiment | Measured benefit, consent, retention and cost justify a change |

### Rollback

Disable remote execution and new requests first. Invalidate outstanding previews, cancel pending work where possible and check receipts for effects already applied. Fall back to local ordering, then remove optional views. Preserve reviewed decisions, return history and references to actual work. Reversing an applied choice requires a new governed change.

The simplest final test is to remove every new presentation and inference dependency. The project should still explain its goals, retain one coherent frontier and let an authorized contributor continue with the existing tools.

## Example records

Synthetic data for the store rehearsal and ranking exercise. These records have no authority in a live project.

### ranking-exercise.json

```json
{
  "example_only": true,
  "live_inference": false,
  "task": "Preserve both variant identities when renaming the finish.",
  "required": [
    "Applicable rules and scope",
    "Preserve SKU identity",
    "Authorized display-name decision",
    "Current frontier and handoff admission",
    "Checkpoint with directly linked failure and next action"
  ],
  "optional_reading_limit": 1,
  "question": "How useful is the note for preserving variant identity during the finish-name change?",
  "choices": {
    "relevant": "Directly applicable failure or constraint",
    "unrelated": "Clearly a different task",
    "uncertain": "Insufficient detail"
  },
  "optional_notes": {
    "N1": "The finish picker needs a larger label font.",
    "N2": "An older staging importer merged records by visible label before checking variant keys.",
    "N3": "Delivery labels were clipped on a narrow printer."
  },
  "reviewer_relevant": [
    "N2"
  ],
  "baseline": [
    "N1",
    "N2",
    "N3"
  ],
  "cases": [
    {
      "name": "useful promotion",
      "hypothetical_choices": [
        "unrelated",
        "relevant",
        "unrelated"
      ],
      "expected_order": [
        "N2",
        "N1",
        "N3"
      ]
    },
    {
      "name": "abstention",
      "hypothetical_choices": [
        "uncertain",
        "relevant",
        "unrelated"
      ],
      "expected_order": [
        "N1",
        "N2",
        "N3"
      ]
    },
    {
      "name": "wrong promotion",
      "hypothetical_choices": [
        "unrelated",
        "unrelated",
        "relevant"
      ],
      "expected_order": [
        "N3",
        "N1",
        "N2"
      ]
    },
    {
      "name": "invalid choice",
      "hypothetical_choices": [
        "approve",
        "relevant",
        "unrelated"
      ],
      "expected_order": [
        "N1",
        "N2",
        "N3"
      ]
    },
    {
      "name": "offline",
      "hypothetical_choices": null,
      "expected_order": [
        "N1",
        "N2",
        "N3"
      ]
    }
  ]
}
```

### sample-frontier.json

```json
{
  "schema_version": "1.0",
  "capability_id": "CAP-3",
  "grounded_in_commit": null,
  "architecture_notes": [
    "Use a test store. Compare ten representative signs before widening the review."
  ],
  "seams": {
    "load_bearing": [
      "Preserve distinct SKUs and variant identity."
    ],
    "provisional": [
      "The display name for aged brass needs owner review."
    ]
  },
  "done_predicates": [
    "The owner has resolved outstanding finish names.",
    "All required catalog entries, prices and variants reconcile to the approved source."
  ],
  "open_realizations": [
    "Two sample listings could share display text while keeping distinct identities."
  ]
}
```

### sample-map.json

```json
{
  "schema_version": "1.0",
  "capabilities": [
    {
      "id": "CAP-1",
      "pillar": "PIL-1",
      "outcome": "Catalog audit",
      "depends_on": [],
      "state": "settled"
    },
    {
      "id": "CAP-2",
      "pillar": "PIL-1",
      "outcome": "Medusa ready",
      "depends_on": [],
      "state": "settled"
    },
    {
      "id": "CAP-3",
      "pillar": "PIL-1",
      "outcome": "Catalog acceptance",
      "depends_on": [
        "CAP-1",
        "CAP-2"
      ],
      "state": "active"
    },
    {
      "id": "CAP-4",
      "pillar": "PIL-1",
      "outcome": "Product page",
      "depends_on": [
        "CAP-3"
      ],
      "state": "uncommitted"
    },
    {
      "id": "CAP-5",
      "pillar": "PIL-1",
      "outcome": "Payment processing",
      "depends_on": [
        "CAP-2"
      ],
      "state": "uncommitted"
    },
    {
      "id": "CAP-6",
      "pillar": "PIL-1",
      "outcome": "Shipping rates",
      "depends_on": [],
      "state": "uncommitted"
    },
    {
      "id": "CAP-7",
      "pillar": "PIL-1",
      "outcome": "Test order",
      "depends_on": [
        "CAP-4",
        "CAP-5",
        "CAP-6"
      ],
      "state": "uncommitted"
    },
    {
      "id": "CAP-8",
      "pillar": "PIL-1",
      "outcome": "Store launch",
      "depends_on": [
        "CAP-7"
      ],
      "state": "uncommitted"
    },
    {
      "id": "CAP-9",
      "pillar": "PIL-2",
      "outcome": "Etsy listings",
      "depends_on": [
        "CAP-3"
      ],
      "state": "uncommitted"
    },
    {
      "id": "CAP-10",
      "pillar": "PIL-2",
      "outcome": "Shopping feed",
      "depends_on": [
        "CAP-3"
      ],
      "state": "uncommitted"
    }
  ]
}
```

### store-rehearsal.json

```json
{
  "example_only": true,
  "project": "empress-demo",
  "pillar_meanings": {
    "PIL-1": "Store launch",
    "PIL-2": "Later channels"
  },
  "release_target": "CAP-8",
  "preview": {
    "scope": "Test store only",
    "alternatives": [
      "Pilot ten signs",
      "Full test catalog"
    ],
    "selected": "Pilot ten signs",
    "still_required": "Full reconciliation",
    "production_authorized": false
  },
  "checkpoint": {
    "captured_at": "R0",
    "capability": "CAP-3",
    "prior_frontier": "sample-frontier.json",
    "work": "Local test database at the original workstation",
    "portable": false,
    "done": "Eight of ten sample listings matched.",
    "pending": "Compare two variants against the sample sheet.",
    "reason": "Wait for a display name decision while working on shipping.",
    "dead_end": "Merging by display text collapsed two SKU identities.",
    "owner_question": "What should replace aged brass on these two listings?"
  },
  "answer": {
    "step": "R4",
    "authority": "Store owner in the exercise",
    "scope": "Display names only",
    "choice": "Display both as antique brass and retain both SKU identities.",
    "change_since_checkpoint": "The finish mapping changed.",
    "work_access": "The second laptop lacks the original test data."
  },
  "precondition_for_R5": "The contributor recovered or recreated the pilot, reviewed the mapping change and checked current constraints.",
  "trace": [
    {
      "step": "R0",
      "event": "inspect",
      "active": "CAP-3",
      "ready": [
        "CAP-5",
        "CAP-6"
      ],
      "catalog_paused": false
    },
    {
      "step": "R1",
      "event": "park",
      "active": null,
      "ready": [
        "CAP-3",
        "CAP-5",
        "CAP-6"
      ],
      "catalog_paused": true
    },
    {
      "step": "R2",
      "event": "activate",
      "active": "CAP-6",
      "ready": [
        "CAP-3",
        "CAP-5"
      ],
      "catalog_paused": true
    },
    {
      "step": "R3",
      "event": "settle",
      "active": null,
      "ready": [
        "CAP-3",
        "CAP-5"
      ],
      "catalog_paused": true
    },
    {
      "step": "R4",
      "event": "owner-answer",
      "active": null,
      "ready": [
        "CAP-3",
        "CAP-5"
      ],
      "catalog_paused": true
    },
    {
      "step": "R5",
      "event": "resume",
      "active": "CAP-3",
      "ready": [
        "CAP-5"
      ],
      "catalog_paused": false
    },
    {
      "step": "R6",
      "event": "settle",
      "active": null,
      "ready": [
        "CAP-4",
        "CAP-5",
        "CAP-9",
        "CAP-10"
      ],
      "catalog_paused": false
    },
    {
      "step": "R7",
      "event": "activate",
      "active": "CAP-4",
      "ready": [
        "CAP-5",
        "CAP-9",
        "CAP-10"
      ],
      "catalog_paused": false
    },
    {
      "step": "R8",
      "event": "settle",
      "active": null,
      "ready": [
        "CAP-5",
        "CAP-9",
        "CAP-10"
      ],
      "catalog_paused": false
    },
    {
      "step": "R9",
      "event": "activate",
      "active": "CAP-5",
      "ready": [
        "CAP-9",
        "CAP-10"
      ],
      "catalog_paused": false
    },
    {
      "step": "R10",
      "event": "settle",
      "active": null,
      "ready": [
        "CAP-7",
        "CAP-9",
        "CAP-10"
      ],
      "catalog_paused": false
    },
    {
      "step": "R11",
      "event": "activate",
      "active": "CAP-7",
      "ready": [
        "CAP-9",
        "CAP-10"
      ],
      "catalog_paused": false
    },
    {
      "step": "R12",
      "event": "settle",
      "active": null,
      "ready": [
        "CAP-8",
        "CAP-9",
        "CAP-10"
      ],
      "catalog_paused": false
    }
  ]
}
```
