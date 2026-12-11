# Lattice

> **A lightweight, zero-dependency harness that gives AI agents a project concept, owner decisions, one active stage of work at a time, and clean handoffs between sessions.**

Works out of the box with **local terminal agents** (Claude Code, Codex CLI) and **containerized web agents** (ChatGPT Web via GitHub), using **zero API keys** and **GitHub's Free tier**.

Lattice has **no verification step**. Nothing has to be proven, checked or run before an agent starts, continues, finishes, hands off or merges work, and agents never wait on you to run a command. Agents run the project's own tests when useful and report honestly what they did and did not test.

## How It Works

```mermaid
flowchart TB
    subgraph S1["1. North Star"]
        AX["lattice/axioms.json<br/><i>Evolving concept • Pillars (done_when) • Layer order</i>"]
        DC["lattice/decisions.json → active-rules.json<br/><i>Compiled priority & supersession DAG</i>"]
    end

    subgraph S2["2. Adaptive Horizon"]
        MP["lattice/map.json<br/><i>Fog-of-war capability radar (outcomes only)</i>"]
        FR["lattice/frontier.json<br/><i>Single active frontier • load-bearing vs. provisional seams</i>"]
        MP -- "Crystallize 1 at a time" --> FR
    end

    subgraph S3["3. Dual-Mode Agents"]
        AG["Mode A (Local CLI) ↔ Mode B (Container / MCP)<br/><i>Session relay via handoff.json</i>"]
    end

    S1 --> S2 --> S3
    S1 --> S3
    AG -- "Frontier done / mid-flight realization → reconcile" --> MP
```

## Quick Start

### Create a New Project (1 Command)
```bash
curl -fsSL https://raw.githubusercontent.com/NESDUB/lattice/main/init.sh | bash -s -- my-new-project
```
Add `--public` to also apply the `main` Branch Ruleset, or customize with `--name` and `--layers`.

### Adopt Into an Existing Project (1 Command)
Run from inside your existing Git repository (needs only `git`, `bun`, `curl` — never touches your `src/`, `tests/`, `README.md`, or `package.json`):
```bash
curl -fsSL https://raw.githubusercontent.com/NESDUB/lattice/main/init.sh | bash -s -- --adopt
```

## Everyday Commands Cheat Sheet

| Command | Purpose |
| :--- | :--- |
| `bun run scripts/lattice.ts status` | Pulse: active frontier, governance issues, drift flags, and any pending session handoff. |
| `bun run scripts/lattice.ts horizon show \| check` | Inspect pillars, capability map, active frontier and logged realizations; check fog-of-war and dependency rules. |
| `bun run scripts/lattice.ts horizon crystallize <CAP-ID> --done "..."` | Crystallize one `uncommitted` capability into `lattice/frontier.json` grounded in current `HEAD`. |
| `bun run scripts/lattice.ts horizon reconcile` | Bank a completed frontier as `settled`, clear `frontier.json`, and surface realizations before reshaping `map.json`. |
| `bun run scripts/lattice.ts horizon pivot --reason "..." [--return-to-fog]` | Record a mid-flight architectural realization (and optionally return the active frontier to fog). |
| `bun run scripts/lattice.ts handoff set --cross-mode --objective "..."` | Create a schema v2.0 baton with bindings, relay identity, dead ends, assumptions and scope fence. |
| `bun run scripts/lattice.ts handoff show \| check \| ack \| clear` | Inspect or admit a baton, acknowledge external refs, or close it. |
| `bun run scripts/lattice.ts resolve <path>` | Query the active constraints for a path; reports `UNSAT_CONFLICT`. |
| `bun run scripts/lattice.ts compile` | Recompile `lattice/decisions.json` → `lattice/active-rules.json` (SHA-256 bound). |
| `bun run scripts/lattice.ts flag --type <conflict\|stale\|realization> --summary "..."` | Log drift or mid-frontier realizations without derailing active work (`--github` files an issue). |
| `bun run scripts/lattice.ts twin \| sweep \| fork` | Zero-API-key local adversarial twin, entropy sweep, and speculative `git worktree` spikes. |

## Session Handoffs

Outgoing agents commit and push relevant state, then `handoff set --cross-mode --objective "..." --ref 'path :: why'` on the active branch. Add rejected approaches (`--dead-end`), provisional or confirmed assumptions, `--next-file`, `--do-not-touch`, and versioned external references as needed. A new baton chains its prior ID unless `--fresh` is used.

Incoming agents run `handoff check`. `READY` means continue; a detected `STALE_HANDOFF`, `GOVERNANCE_DRIFT`, or `BLOCKED` means halt. Acknowledge external references with `handoff ack --have '<locator>'` for this baton only. A handoff cannot override governance or the frontier.

Finish with `handoff clear` and commit the deletion, or explicitly relay on the branch. See [the Lattice skill](skills/lattice/SKILL.md#session-handoff-handoffjson) for the full lifecycle and schema.

## What's Inside

| Path | Role | Locked? |
| :--- | :--- | :--- |
| `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.claude/settings.json` | Operating contract & compaction hook | 🔒 Yes |
| `lattice/axioms.json` | North Star: evolving `concept` + `concept_history`, observable `pillars[]`, `non_goals`, `layer_order` | 🔒 Yes, except `concept` (changes with an appended history entry) |
| `lattice/decisions.json` → `lattice/active-rules.json` | Priority/supersession rule DAG + compiled ruleset | 🔒 Yes |
| `lattice/map.json` + `lattice/frontier.json` | Fog-of-war capability radar + single active frontier | 🔒 Yes |
| `scripts/lattice.ts` | Zero-dependency Bun CLI engine | 🔒 Yes |
| `.github/CODEOWNERS`, `export-bundle.yml` | Review ownership & optional offline bundle export for web agents (`LATTICE_CI=true`) | 🔒 Yes |
| `package.json`, lockfiles | Your dependencies: open to agents | ✏️ Unlocked |
| `init.sh` | Dual-mode one-line bootstrapper (New Repo + `--adopt`) | 🔒 Template |
| `skills/lattice/SKILL.md` | Portable Agent Skill (`npx skills add NESDUB/lattice`) | ✏️ Editable |
| `src/schema/geometry.ts`, `tests/laws/` | Minimal starter contract & zero-dep mathematical laws | `tests/` 🔒 |

"Locked" means agents need your authorization (given in the conversation counts) to edit it. Nothing enforces it mechanically.
