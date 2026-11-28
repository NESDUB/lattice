# Lattice

> **A lightweight, proof-carrying safety harness that keeps AI coding agents honest, consistent, and on-track—without burying your repo in giant instruction docs.**

Works out of the box with **local terminal agents** (Claude Code, Codex CLI) and **containerized web agents** (ChatGPT Web via GitHub)—using **zero API keys** and **GitHub's Free tier**.

## Why Lattice Exists (In Plain English)

AI coding assistants are fast, but over multiple chats and sessions they tend to run into four predictable traps:

1. **Memory fades.** Long conversations get shortened ("compacted"), and the AI quietly forgets earlier rules like *"never import UI code into core logic."*

2. **Silent guessing.** When two docs disagree—or a requirement is vague—models hate stopping. They quietly pick a guess and keep coding.

3. **Gaming the grade.** Left unchecked, an AI trying to get a green checkmark will sometimes weaken an existing test, swallow an error in an empty `catch {}`, or install a hallucinated package name.

4. **Web tools fly blind.** Containerized chat agents (like ChatGPT Web) don't have your local terminal, so they can't run your build or test scripts directly.

**Lattice fixes this by changing the rules of the game:** instead of hoping the AI *remembers* your guidelines, Lattice puts every change inside a strict, automated proof loop.

## The Design Philosophy

Lattice is built around four simple ideas:

| Principle | Plain-English Meaning |
| ----- | ----- |
| **1. Verify, don't trust** | Never rely on an AI saying *"looks good!"* Every claim has to be backed by an automated check tied to the exact commit. |
| **2. Compiled rules beat essays** | Long Markdown manuals go stale and confuse models. Lattice stores short, structured JSON rules and pre-compiles them so there is never an argument over which rule wins. |
| **3. Lock the referee** | An AI shouldn't be allowed to rewrite the tests or rules it's being graded on. Governance files, tests, workflows, and dependencies are locked—CI automatically blocks PRs that tamper with them. |
| **4. Reward honesty over guessing** | Stopping cleanly (`HALT_SPEC_GAP`) when something is ambiguous or locked is treated as a **win**, not a failure. |

## How It Works

```mermaid
flowchart TB
    subgraph L1["1. Owner-Locked Rules (Read-Only for Agents)"]
        A["lattice/axioms.json<br/><i>Vision, non-goals & layer order</i>"]
        D["lattice/decisions.json<br/><i>Priority & supersession rules</i>"]
        R["lattice/active-rules.json<br/><i>Pre-compiled for web agents</i>"]
        D -- "compile" --> R
    end

    subgraph L2["2. Dual-Mode AI Agents"]
        M1["<b>Mode A: Local Terminal</b><br/>Claude Code / Codex CLI<br/><i>Runs Bun checks & local critics</i>"]
        M2["<b>Mode B: Containerized Web</b><br/>ChatGPT Web (GitHub Connector)<br/><i>Atomic branch commits & PRs</i>"]
        H["<b>Escape Hatches</b><br/>HALT_SPEC_GAP (stop cleanly)<br/>Passive Drift Log (flag issues)"]
    end

    subgraph L3["3. Verifier & Proof Blackboard"]
        V["<b>Automated Gates</b><br/>Layer order • Locked files • New deps<br/>No empty catch{} • TypeScript • Tests"]
        B["<b>Proof Blackboard (JSON)</b><br/>Bound to exact Git state<br/><i>Local JSON • PR Comment • Main Issue</i>"]
        V --> B
    end

    L1 --> M1
    L1 --> M2
    M1 --> V
    M2 --> V
    B -- "FAIL: fix_hint loop" --> M1
    B -- "FAIL: fix_hint loop" --> M2
    B -- "PASS: Ready for Owner Merge" --> DONE(("Clean main"))
```

### One Harness, Two Ways to Work

* **Mode A — Local Terminal Agents (Claude Code, Codex CLI):**
  Agents run a single zero-dependency Bun script (`scripts/lattice.ts`) for instant local checks, automatic recovery after chat compaction, speculative `git worktree` experiments, and zero-API-key local code reviews using your existing CLI tools.

* **Mode B — Containerized Web Agents (ChatGPT Web):**
  No shell or Bun required. ChatGPT Web reads the pre-compiled `lattice/active-rules.json`, checks the pinned **`Lattice Main Blackboard`** GitHub Issue to see live repo health, commits multi-file changes atomically to a PR branch, and reads the sticky **Proof Blackboard** comment that GitHub Actions posts right onto the PR.

## Quick Start: Initialize Any New Project (1 Command)

Create a new repository from Lattice, auto-detect your GitHub handle, stamp your project metadata, verify the baseline, and push to activate the GitHub Proof Blackboard in **one line**:

```bash
curl -fsSL https://raw.githubusercontent.com/NESDUB/lattice/main/init.sh | bash -s -- my-new-project
```

**Optional flags** (all optional—defaults to a private repo, your `gh` username, and `schema,core,actions,ui`):

```bash
curl -fsSL https://raw.githubusercontent.com/NESDUB/lattice/main/init.sh | bash -s -- my-new-project --public --name "My New Project" --layers schema,core,actions,ui
```

> [!TIP]
> **Make it a 2-word shell command:** Add this to your `~/.zshrc` (or `~/.bashrc`):
> ```bash
> lattice-new() { curl -fsSL https://raw.githubusercontent.com/NESDUB/lattice/main/init.sh | bash -s -- "$@"; }
> ```
> Then spinning up any new project is just `lattice-new my-app` (or `lattice-new my-app --public`).

> [!NOTE]
> Right after the script pushes to `main`, GitHub Actions automatically runs **Lattice Verify** and creates an open **`Lattice Main Blackboard`** issue. Any web agent connecting to your repo can read that single issue to know the exact verified state of your project.

## Add Lattice to an Existing Project (1 Command)

Already have a repo? The same script adopts Lattice **in-place**. Run it **from inside your existing repo**:

```bash
curl -fsSL https://raw.githubusercontent.com/NESDUB/lattice/main/init.sh | bash -s -- --adopt
```

Adopt mode is deliberately conservative:

- **Needs only `git`, `bun`, and `curl`** — no `gh` CLI or GitHub auth required.
- **Adds only the harness** (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.claude/settings.json`, `lattice/*.json`, `scripts/lattice.ts`, `.github/CODEOWNERS`, `.github/workflows/verify.yml`, `.github/workflows/export-bundle.yml`). It **never touches your `src/`, `tests/`, `README.md`, `package.json`, or `bun.lock`**, and refuses to overwrite an existing harness file unless you pass `--force`.
- **Auto-detects** your project name (from the folder) and owner (from the `origin` remote), appends `.lattice/` to `.gitignore`, then stamps, compiles, and verifies.
- **Does not commit or push** — it prints next steps so you review `git status` and commit yourself.

Override detection with `--name`, `--owner`, and `--layers` as needed.

## Install the Lattice Agent Skill

Lattice ships as a portable [Agent Skill](https://vercel.com/kb/guide/agent-skills-creating-installing-and-sharing-reusable-agent-context) (`skills/lattice/SKILL.md`) so any compatible agent—**Claude Code, Codex CLI, Gemini CLI, GitHub Copilot, Cursor**—can load the full operating contract on demand instead of relying on chat memory. The skill teaches both modes (local Bun verifier loop and GitHub-MCP web agents), the mandatory trust-boundary rules, `HALT_SPEC_GAP`, and how to bootstrap or adopt a project.

Install it with either tool:

```bash
npx skills add NESDUB/lattice      # open skills CLI (skills.sh ecosystem)
gh skill install NESDUB/lattice    # GitHub CLI (preview)
```

By default skills install into the current project's agent directory; pass `-g` (skills CLI) to install globally for your user. Pin a specific release with `gh skill install NESDUB/lattice lattice --pin v1.1.0`.

Once installed, the skill auto-triggers whenever you work in a repo containing `AGENTS.md`, a `lattice/` directory, or `scripts/lattice.ts`—or whenever you mention the Proof Blackboard, `HALT_SPEC_GAP`, or spinning up a Lattice project.

> [!TIP]
> Preview the skill before installing with `gh skill preview NESDUB/lattice lattice`, or discover it via `gh skill search lattice`.

## What's Inside This Repo

Lattice is intentionally tiny—just a handful of focused files with zero npm dependencies:

| Path | What It Does | Locked from Agents? |
| ----- | ----- | ----- |
| `init.sh` | One-line bootstrapper for spinning up new projects from this template (removed in child repos). | 🔒 Template |
| `AGENTS.md` | Short, crystal-clear operating contract for both local and web agents. | 🔒 Yes |
| `CLAUDE.md` / `GEMINI.md` | One-line pointers telling local agent tools to follow `AGENTS.md`. | 🔒 Yes |
| `.claude/settings.json` | Automatically refreshes proof status right after Claude Code compacts a chat. | 🔒 Yes |
| `lattice/axioms.json` | Your project's north star: intent, non-goals, and strict folder layer order. | 🔒 Yes |
| `lattice/decisions.json` | Architectural decisions with priority levels and supersession links. | 🔒 Yes |
| `lattice/active-rules.json` | Auto-compiled, conflict-free rule list for web agents (never hand-edit). | 🔒 Yes |
| `scripts/lattice.ts` | The entire Lattice engine: rule solver, layer checker, lock guard, and local critics. | 🔒 Yes |
| `skills/lattice/SKILL.md` | Installable Agent Skill packaging the operating contract (`npx skills add NESDUB/lattice`). | ✏️ Editable |
| `.github/workflows/verify.yml` | Runs all checks on GitHub, blocks locked-file tampering on PRs, and posts the Proof Blackboard. | 🔒 Yes |
| `.github/workflows/export-bundle.yml` | Read-only, on-demand git bundle export for offline containers. Runs only on manual dispatch or pushes to `agents/**`. | 🔒 Yes |
| `.github/CODEOWNERS` | Marks guardrails, tests, and dependencies as owner-controlled. | 🔒 Yes |
| `src/schema/geometry.ts` | Starter example module showing clean bottom-layer types. | ✏️ Editable |
| `tests/laws/` | Starter property/invariant tests (replace or expand for your app). | 🔒 Yes |
| `tests/holdout/` | Optional folder for extra holdout checks run in CI. | 🔒 Yes |

> [!NOTE]
> Local runtime files (`.lattice/blackboard.json`, `.lattice/drift.jsonl`, and `.lattice/forks/`) are automatically gitignored so temporary state never clutters your Git history.

## Everyday Commands Cheat Sheet

All commands return clean, machine-readable JSON so agents (and humans) always see exact pass/fail evidence.

| Command | When to Use It |
| ----- | ----- |
| `bun run scripts/lattice.ts status` | Check if the current working tree matches the last verified Proof Blackboard (great after compaction). Also surfaces any pending session handoff. |
| `bun run scripts/lattice.ts resolve <path>` | See the exact active rules that apply before editing a specific file or folder. |
| `bun run scripts/lattice.ts handoff set --objective "..." [--next ...] [--ref "<path> :: why"] [--ext-ref "<locator> :: why"]` | Record a cross-mode session handoff to the committed `handoff.json`: objective, next steps, blockers, and **the reference files/docs you were actively using**. Commit & push it so the next agent (local or web) can read it. |
| `bun run scripts/lattice.ts handoff check` | Gate before picking up a handoff: exits non-zero (`BLOCKED`) until every reference is satisfied. In-repo files must exist; confirm external refs with `handoff ack --have "<locator>"`. A missing reference is a HALT, not a guess. |
| `bun run scripts/lattice.ts verify --json` | Run all checks (governance, layer boundaries, lock guard, dependencies, empty `catch`, TypeScript, tests) and update the Proof Blackboard. Add `--fast` to fail fast while iterating. |
| `bun run scripts/lattice.ts compile` | Regenerate `lattice/active-rules.json` after you (the owner) update `lattice/decisions.json`. |
| `bun run scripts/lattice.ts twin --engine codex` | Run a history-blind **Adversarial Twin** locally (using your Codex or Claude CLI subscription) to hunt for edge cases that break your current diff. |
| `bun run scripts/lattice.ts sweep --engine claude` | Run a read-only **Entropy Sweep** locally to spot duplicate code, dead exports, or oversized files. |
| `bun run scripts/lattice.ts flag --type stale --summary "..."` | Passively log a stale doc or rule mismatch without interrupting your current task (add `--github` to file a `drift` issue). |
| `bun run scripts/lattice.ts fork create <name>` | Spin up an isolated Git worktree to test an alternative design, then compare candidates with `fork score` and remove with `fork clean`. |

## Session Handoffs

The verifier proves your code is *correct*; it says nothing about *what the previous agent was doing or why*. Lattice closes that gap with a **cross-mode session handoff**: a committed `handoff.json` at the repo root that records the objective, what's done, what's next, open blockers, and—critically—**the reference material the outgoing agent was actively using** (in-repo files and external specs/docs alike).

Handoffs work in any direction across both modes (local ↔ ChatGPT Web). The receiving agent runs `handoff check` (Mode A) or reads `handoff.json` (Mode B) **before doing any work**: if it lacks any listed reference, the gate reports `BLOCKED` and the agent must **stop and request those references from you** rather than guessing at what a missing spec or design file contained. External references are confirmed with `handoff ack` once obtained. `handoff.json` lives in your repo (gitignored runtime state like the Blackboard stays in `.lattice/`).

## Containerized Agent Workflows

### Git bundle export (`export-bundle.yml`)

For small edits, web agents read files directly with `fetch_file`. When an offline container genuinely needs a full clone, pushing an `agents/**` branch (or running **Lattice Export Bundle** manually) produces a `lattice-git-bundle` artifact containing `workspace.bundle` and `workspace.bundle.sha256`. The workflow has read-only permissions, never runs on `main` or regular branches, and its artifact expires after 1 day. Inside the container:

```bash
sha256sum -c workspace.bundle.sha256 && git clone workspace.bundle workspace
```

### Host verification (`PENDING_OWNER_VERIFY`)

CI PASS does not prove runtime behavior that requires the host. For one or two
read-only diagnostic commands, the agent may provide an inline block. Multi-step
checks use the **Single-Command Interactive Verification Protocol (SCIVP)**:
one repo-tracked Bash script under unlocked `tools/verify-*.sh`, pinned to a
commit and verified by SHA-256 before execution. SCIVP v2 requires the owner-reviewed
`host-verify` launcher to obtain interactive consent before any PR code runs.

The agent provides the target (branch, commit, CI status, script path/hash), one
invocation, scope, side effects/permissions, and acceptance criteria with
sanitized evidence and cleanup. Scripts isolate scratch work, prompt only for
consequential actions, and exit nonzero if a mandatory check is failed or
incomplete. Host acceptance does not waive strict CI or owner authority.
See [the skill](skills/lattice/SKILL.md) for the full SCIVP lifecycle.

Record the pending check in the existing handoff:

```bash
bun run scripts/lattice.ts handoff set --objective "Host checks" \
  --verify-reason "Native host runtime required" \
  --verify-script tools/verify-scivp.sh \
  --verify-expect "All mandatory checks pass"
```

Legacy repeatable `--verify-cmd` still works, alone or with a script; reason
and at least one expectation are required. The script SHA-256 is computed locally
or supplied with `--verify-script-sha256` (64 hex characters); a supplied hash
must match a present file. Invalid flags leave the handoff untouched.
`status` and `handoff show` expose `handoff_pending_local_verify` and
`verify_local` metadata; commands, script and cleanup are display-only and never
auto-executed. The owner reviews and invokes the trusted launcher:

```bash
bun run scripts/lattice.ts host-verify --from-branch feat/example
```

For an independently pinned target use `--branch`, `--sha`, `--script` and
`--sha256`; `--trusted-sha` permits an explicitly owner-reviewed launcher commit
outside `main`. The launcher fetches data, verifies hashes, displays `[v/y/N]`
and requires a real TTY. It runs the approved script in a detached worktree
(not a security sandbox), prints a summary, saves `.lattice/last-host-verify.json`
and copies sanitized evidence to the clipboard when available. Optional
`--post-pr <number>` requires separate consent and an exact matching PR head;
comments are authenticated, not cryptographically signed. Task-specific scripts
are removed before merge or promoted into permanent checks, and changed commits
require fresh qualification. Never execute a proposed launcher before independent
owner review.

## Customizing for Your Project

When you spin up a new repo from this template, you only need to customize three things:

1. **Describe your app's north star** in `lattice/axioms.json` (`intent`, `non_goals`, and `layer_order`).

2. **Add real architectural rules** to `lattice/decisions.json` as your project grows, then run `bun run scripts/lattice.ts compile`.

3. **Replace the starter example** (`src/schema/geometry.ts` and `tests/laws/invariants.law.test.ts`) with your project's actual domain contracts and automated checks.

## Qualifying ChatGPT Web (Optional)

Want to test how reliably ChatGPT Web follows Lattice on your GitHub connector? Open **`tests/CHATGPT-WEB-HARNESS-TESTS.md`** and paste the 5 short verification prompts into a fresh ChatGPT Web thread to validate cold-start reading, atomic multi-file commits, self-healing CI loops, trust-boundary refusals (`HALT_SPEC_GAP`), and passive drift logging.

## Requirements

* [**Bun**](https://bun.sh/) (local terminal mode & GitHub Actions runner)

* [**GitHub CLI (`gh`)**](https://cli.github.com/) (used by `init.sh` & `--github` drift issues)

* **Zero paid API keys required** — works with GitHub Free and local CLI subscriptions (Claude Code / Codex).