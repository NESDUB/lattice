# What the repository knows

The baseline for this proposal is [NESDUB/lattice at 4369aad](https://github.com/NESDUB/lattice/tree/4369aad3ae3e7dccd518b374713d242ecdf106da). Its active capability concerns the template's geometry contracts. The store scenario later in this guide has its own independent IDs. Nothing here activates a capability, changes a locked file or adopts a provider.

## Reuse the existing answers

| Baseline source | What it can establish today | How the map would use it |
|---|---|---|
| [Agent contract](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/AGENTS.md) and `lattice/axioms.json` | Authority, concept, pillars, non-goals and operating boundaries | Explain the aim and identify unanswered owner questions |
| `lattice/decisions.json` and `lattice/active-rules.json` | Historical decisions and compiled effective rules | Show rationale separately from the rules that currently apply |
| [Map](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/lattice/map.json) and [frontier](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/lattice/frontier.json) | Outcomes, prerequisites, current seams and completion criteria | Generate stations, paths, readiness and the expanded active view |
| `handoff.json` when present | Session objective, scope, references, blockers and binding checks | Continue the same work subject to handoff admission |
| Git and local `.lattice/drift.jsonl` | Versioned changes and locally recorded observations | Compare revisions and identify local-only hints |
| `lattice/components.json` and the [composability protocol](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/lattice/protocols/composability.md) | Selected providers and composition rules | Discover existing parts before considering any new adapter |

The template registry starts empty. No map renderer or Jev integration is selected. The [ignore rules](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/.gitignore) keep `.lattice/` local. A collaborator on a fresh clone cannot depend on observations stored only there.

### Inspect the baseline locally

From an existing checkout with Bun, these are current inspection commands.

```sh
bun run scripts/lattice.ts status
bun run scripts/lattice.ts horizon show
bun run scripts/lattice.ts horizon check
bun run scripts/lattice.ts resolve evolution/README.md
```

Read the reported diagnostics. In particular, [status](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/scripts/lattice.ts#L1876-L1893) can return zero while its output contains issues. A repository-only client can read the four cold-start files identified in the agent contract and compare handoff bindings through Git. Indicate which checks were unavailable. Never claim a local working tree is clean based on the remote branch alone.

## Proposed flow of information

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

## Five distinctions the reader must preserve

1. **Outcome and implementation.** The map keeps `id`, `pillar`, `outcome`, `depends_on` and `state` on an uncommitted capability. Details belong to an active frontier or to history. Keep proposals outside the live map until adopted.
2. **Direction and meaning.** If B lists A in `depends_on`, draw A → B. Validate missing IDs, invalid fields, pillar references, cycles, active count and frontier agreement using the [Horizon rules](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/scripts/lattice.ts#L626-L881). A data feed, a shared owner or physical proximity never adds a prerequisite.
3. **Ready and permitted.** A candidate is dependency-ready when it is uncommitted and all direct prerequisites are settled. A different active frontier, a conflicting rule or an inadmissible handoff can still prevent work. An idle project is valid. Active and settled outcomes require settled prerequisites.
4. **History and authority.** Read applied rules from the compiled source and the existing resolver. Follow the authority order in the axioms. A retrieved old decision may explain a design, but supersession still applies. An unresolved governance conflict stays visible and blocks the affected edit.
5. **Settlement and evidence.** A settled station records a project transition. A test, screenshot or review describes a specific observation. Show evidence scope, revision and time separately. A later failure can prompt review without rewriting the historical transition. Lattice has no universal verification gate.

### An easy mistake to avoid

[Reconciliation](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/scripts/lattice.ts#L1190-L1235) returns all remaining uncommitted IDs as `next_candidates`. [Crystallization](https://github.com/NESDUB/lattice/blob/4369aad3ae3e7dccd518b374713d242ecdf106da/scripts/lattice.ts#L1135-L1168) checks the prerequisites of the selected target. A viewer that labels the entire candidate list “Ready” would encourage invalid actions. Calculate the ready subset for display and keep the existing operation authoritative at execution time.

## Reading consistently

Read one named project, branch and revision together. Record local changes separately when available. If the source changes halfway through a read, discard the mixed result and reload. Give the last coherent view its own timestamp. If history is incomplete, show unknown age or missing evidence. If the graph is invalid, show the recorded diagnostic and withhold actions that rely on the broken relationships.

The same revision, local inputs, scope, evaluation time and preferences should yield the same facts. Layout caches, model answers and selection history can be dropped without changing any capability's state.
