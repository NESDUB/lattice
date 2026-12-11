# Lattice

> **One lightweight, zero-dependency organism that fuses a proof-carrying AI safety harness, Adaptive Horizon project navigation, and Zero-Hidden-Info Single-Command Host Verification (SCIVP).**

Works out of the box with **local terminal agents** (Claude Code, Codex CLI) and **containerized web agents** (ChatGPT Web via GitHub)—using **zero API keys** and **GitHub's Free tier**.

## How the Unified Organism Works

```mermaid
flowchart TB
    subgraph S1["1. North Star (Owner-Locked)"]
        AX["lattice/axioms.json<br/><i>Concept • Pillars (done_when) • Layer Order</i>"]
        DC["lattice/decisions.json → active-rules.json<br/><i>Compiled Priority & Supersession DAG</i>"]
    end

    subgraph S2["2. Adaptive Horizon (Owner-Gated)"]
        MP["lattice/map.json<br/><i>Fog-of-War Capability Radar (Outcomes Only)</i>"]
        FR["lattice/frontier.json<br/><i>Single Active Frontier • Load-Bearing vs. Provisional Seams</i>"]
        MP -- "Crystallize 1 at a time" --> FR
    end

    subgraph S3["3. Dual-Mode Agents"]
        AG["Mode A (Local CLI) ↔ Mode B (Container / MCP)<br/><i>Session relay via handoff.json • Offline bundles via agents/**</i>"]
    end

    subgraph S4["4. Zero-Trust Proof Loop (CI + Host SCIVP)"]
        CI["lattice.ts verify (8 Mechanical Gates)<br/><i>Governance • Horizon • Layers • Locks • Deps • Catch • Types • Tests</i>"]
        HV["lattice.ts host-verify + scripts/scivp-ui.sh<br/><i>Pre-exec [y/v/N] • Detached Worktree • Zero-Hidden-Info Scorecard</i>"]
        BB["Proof Blackboard (JSON)<br/><i>Local • Sticky PR Comment • Pinned Main Issue</i>"]
        CI --> BB
        HV --> BB
    end

    S1 --> S2 --> S3 --> S4
    S1 --> S3
    BB -- "FAIL: fix_hint loop" --> AG
    BB -- "Frontier Done / Mid-Flight Realization → Reconcile Gate" --> MP
```

## Quick Start

### Create a New Project (1 Command)
```bash
curl -fsSL https://raw.githubusercontent.com/NESDUB/lattice/main/init.sh | bash -s -- my-new-project
```
Add `--public` to also apply the `main` Branch Ruleset, `--ci` to turn on GitHub Actions verification, or customize with `--name` and `--layers`.

CI is **off by default**: the local `verify` command is the proof. Turn CI on for any repo with `gh variable set LATTICE_CI --body true` if you want ChatGPT Web / Mode B agents (which have no shell) to get proof on their PRs. Without it they still work: they deliver on a branch and report the result as `UNVERIFIED`, and agents never block on you to run a command.

### Adopt Into an Existing Project (1 Command)
Run from inside your existing Git repository (needs only `git`, `bun`, `curl` — never touches your `src/`, `tests/`, `README.md`, or `package.json`):
```bash
curl -fsSL https://raw.githubusercontent.com/NESDUB/lattice/main/init.sh | bash -s -- --adopt
```

### Try the Zero-Hidden-Info SCIVP Self-Verifier
```bash
bun run scripts/lattice.ts host-verify --local --script tools/verify-lattice-self.sh
```

## Everyday Commands Cheat Sheet

| Command | Purpose |
| :--- | :--- |
| `bun run scripts/lattice.ts status` | Full organism pulse: Proof Blackboard freshness, Active Frontier, and pending Session Handoff. |
| `bun run scripts/lattice.ts verify --json` | Run all 8 deterministic gates (Governance, Horizon Integrity, Layer Boundaries, Lock Guard + concept history, Dependency disclosure, Empty Catch, Types, Tests). |
| `bun run scripts/lattice.ts horizon show \| check` | Inspect Pillars, Capability Map, Active Frontier, and logged realizations; enforce Fog-of-War & dependency rules. |
| `bun run scripts/lattice.ts horizon crystallize <CAP-ID> --done "..."` | Crystallize one `uncommitted` capability into `lattice/frontier.json` grounded in current `HEAD`. |
| `bun run scripts/lattice.ts horizon reconcile` | Bank a completed frontier as `settled`, clear `frontier.json`, and surface realizations before reshaping `map.json`. |
| `bun run scripts/lattice.ts horizon pivot --reason "..." [--return-to-fog]` | Record a mid-flight architectural realization (and optionally return the active frontier to fog cleanly). |
| `bun run scripts/lattice.ts host-verify --branch <b> --sha <sha> --script <p> --sha256 <hex>` | Trusted owner launcher: verifies commit + script SHA-256, prompts `[y/v/N]` *before* execution, runs in a detached worktree, saves `.log`/`.json`, and copies evidence to clipboard. |
| `bun run scripts/lattice.ts handoff set --cross-mode --objective "..."` | Create schema v2.0 baton with cryptographic bindings, relay identity, dead ends, assumptions and scope fence. |
| `bun run scripts/lattice.ts handoff show \| check \| ack \| clear` | Inspect or admit baton, acknowledge external refs, or cleanly close. Hard freshness/governance/ref-hash gate; pending host verification is display-only. |
| `bun run scripts/lattice.ts verify --json --forbid-handoff` | Final merge readiness: fail if a handoff remains, without relaxing any existing gate. |
| `bun run scripts/lattice.ts resolve <path>` | Query exact active constraints for a path; halts on `UNSAT_CONFLICT`. |
| `bun run scripts/lattice.ts compile` | Recompile `lattice/decisions.json` → `lattice/active-rules.json` (SHA-256 bound). |
| `bun run scripts/lattice.ts flag --type <conflict\|stale\|realization> --summary "..."` | Passively log drift or mid-frontier realizations without derailing active work (`--github` files an issue). |
| `bun run scripts/lattice.ts twin \| sweep \| fork` | Zero-API-key local Adversarial Twin, Entropy Sweep, and speculative `git worktree` spikes. |

## Session Handoffs — Zero-Drift v2.0

Outgoing agents commit and push relevant state, then `handoff set --cross-mode --objective "..." --ref 'path :: why'` on the active branch. Add rejected approaches (`--dead-end`), provisional or confirmed assumptions, `--next-file`, `--do-not-touch`, and versioned external references as needed. A new baton chains its prior ID unless `--fresh` is used. Handoff-only commits preserve the content digest while HEAD remains explicit.

Incoming agents check `handoff check` = `READY` and reproduce the recorded proof baseline when they can. A detected `STALE_HANDOFF`, `GOVERNANCE_DRIFT`, or `BLOCKED` requires a halt; a baseline they cannot reproduce (no CI or shell) is reported as `UNVERIFIED`, not a halt. Acknowledge external references with `handoff ack --have '<locator>'` for this baton only. Handoff cannot override locked governance or frontier; `verify_local` is untrusted display-only data, and pending owner evidence is reported as a label, never waited on.

Finish with `handoff clear`, commit deletion and `verify --json --forbid-handoff`, or explicitly relay on the branch. See [the Lattice skill](skills/lattice/SKILL.md#session-handoff-handoffjson--zero-drift-v20) for the full 18-rule lifecycle and schema.

## What's Inside

| Path | Role | Locked? |
| :--- | :--- | :--- |
| `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.claude/settings.json` | Unified operating contract & compaction hook | 🔒 Yes |
| `lattice/axioms.json` | North Star: evolving `concept` + `concept_history`, observable `pillars[]`, `non_goals`, `layer_order` | 🔒 Yes, except `concept` (changes with an appended history entry) |
| `lattice/decisions.json` → `lattice/active-rules.json` | Priority/supersession rule DAG + compiled ruleset | 🔒 Yes |
| `lattice/map.json` + `lattice/frontier.json` | Fog-of-War Capability Radar + single Active Frontier | 🔒 Yes |
| `scripts/lattice.ts` | Unified zero-dependency Bun CLI engine | 🔒 Yes |
| `scripts/scivp-ui.sh` | Zero-Hidden-Info SCIVP Bash UI helper | 🔒 Yes |
| `.github/CODEOWNERS`, `verify.yml`, `export-bundle.yml` | Opt-in CI Trust Wall (`LATTICE_CI=true`) & offline container bundle export | 🔒 Yes |
| `package.json`, lockfiles | Your dependencies: open to agents; new packages are listed on the blackboard, never blocked | ✏️ Unlocked |
| `init.sh` | Dual-mode one-line bootstrapper (New Repo + `--adopt`) | 🔒 Template |
| `skills/lattice/SKILL.md` | Portable Agent Skill (`npx skills add NESDUB/lattice`) | ✏️ Editable |
| `tools/verify-lattice-self.sh` | Living dogfood SCIVP script sourcing `scripts/scivp-ui.sh` | ✏️ Unlocked |
| `src/schema/geometry.ts`, `tests/laws/` | Minimal starter contract & zero-dep mathematical laws | `tests/` 🔒 |
