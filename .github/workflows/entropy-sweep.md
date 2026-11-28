---
on:
  schedule:
    - cron: "0 9 * * 1"
  workflow_dispatch:

engine: claude

permissions:
  contents: read
  issues: read

safe-outputs:
  create-pull-request:
    max: 1
    draft: true
    labels: ["lattice-sweep"]
  create-issue:
    max: 1
    labels: ["drift"]
---

# Lattice Entropy Sweep (Slow-Loop Hygiene)

Inspect `src/`, `packages/`, and `apps/` for accumulated structural entropy that passes unit tests but degrades agent legibility and maintainability.

## Scan Targets (Strict Scope)

1. **Duplicate code blocks** ("Perpetual V1" isolated islands that re-implement existing helpers in `schema/` or `core/`).
2. **Error masking** (`catch` blocks that swallow errors or silently return fallback values without logging or propagating).
3. **Oversized modules** (files exceeding ~400 lines that violate `DEC-003` locality of behavior).
4. **Dead exports & unused symbols** with zero internal or test callers.
5. **Decision/code drift** against active invariants in `lattice/decisions.json`.

## Rules

- **One surgical, <1-minute-review cleanup per run:** If you find a safe, behavior-preserving refactor (removing dead code or unifying a clear duplicate), open **at most one draft PR** that passes `bun run scripts/lattice.ts verify --json`.
- **Never modify locked files** (`AGENTS.md`, `lattice/**`, `scripts/lattice.ts`, `.github/**`, `tests/**`, `package.json`, `bun.lock`).
- If a finding requires an architectural choice or touches a locked file, do **not** open a PR—file one concise `drift` issue with exact `file:line` pointers instead.
- If the codebase is clean, take no action.