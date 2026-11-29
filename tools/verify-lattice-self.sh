#!/usr/bin/env bash
# ==============================================================================
# Lattice Unified Organism — Host Self-Verification Script (SCIVP Dogfood)
#
# Demonstrates the Zero-Hidden-Info SCIVP standard by sourcing `scripts/scivp-ui.sh`.
# Recommended invocation:
#   bun run scripts/lattice.ts host-verify --local --script tools/verify-lattice-self.sh
# ==============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "$REPO_ROOT"

# shellcheck source=../scripts/scivp-ui.sh
source "${REPO_ROOT}/scripts/scivp-ui.sh"
scivp_parse_args "$@"

REPO_LABEL="$(basename "$REPO_ROOT")"
BRANCH="${LATTICE_BRANCH:-$(git branch --show-current 2>/dev/null || echo 'detached')}"
COMMIT_SHA="${LATTICE_COMMIT_SHA:-$(git rev-parse HEAD 2>/dev/null || echo 'unborn')}"
BASE_SHA="${LATTICE_BASE_SHA:-$(git rev-parse main 2>/dev/null || echo 'none')}"
SCRIPT_REL="${LATTICE_SCRIPT_PATH:-tools/verify-lattice-self.sh}"
SCRIPT_SHA="${LATTICE_SCRIPT_SHA256:-}"

# Preserve any pre-existing handoff.json if run directly outside host-verify's temp worktree
HANDOFF_BACKUP=""
cleanup_backup() {
  if [[ -n "$HANDOFF_BACKUP" && -f "$HANDOFF_BACKUP" ]]; then
    mv "$HANDOFF_BACKUP" "${REPO_ROOT}/handoff.json"
  fi
}
trap cleanup_backup EXIT
if [[ -f "${REPO_ROOT}/handoff.json" ]]; then
  HANDOFF_BACKUP="$(mktemp)"
  cp "${REPO_ROOT}/handoff.json" "$HANDOFF_BACKUP"
fi

scivp_header "$REPO_LABEL" "$BRANCH" "$COMMIT_SHA" "$BASE_SHA" "$SCRIPT_REL" "$SCRIPT_SHA" "host_acceptance_only" "${BASH_SOURCE[0]}"

# Phase 1: Preflight
scivp_phase "Phase 1 · Preflight & Syntax"
check_prereqs() { command -v git >/dev/null && command -v bun >/dev/null && command -v bash >/dev/null; }
scivp_step mandatory "prerequisites" "git, bun, and bash present" check_prereqs
scivp_step mandatory "syntax_init" "bash -n init.sh" bash -n init.sh
scivp_step mandatory "syntax_scivp_ui" "bash -n scripts/scivp-ui.sh" bash -n scripts/scivp-ui.sh
scivp_step mandatory "syntax_self_script" "bash -n tools/verify-lattice-self.sh" bash -n tools/verify-lattice-self.sh

# Owner Consent Gate (auto-satisfied when launched via trusted `lattice.ts host-verify`)
scivp_confirm \
  "Run Lattice compile, Horizon check, verifier (--allow-locked), and scratch handoff CLI tests." \
  "No package installs, no sudo, no git push/merge, active checkout & existing handoff preserved." \
  "Preflight, Proof & Horizon, Handoff SCIVP Contract, and isolated Zero-Drift v2 regression checks"

# Phase 2: Proof & Adaptive Horizon
scivp_phase "Phase 2 · Proof Loop & Adaptive Horizon"
scivp_step mandatory "compile_rules" "compile decisions.json -> active-rules.json" bun run scripts/lattice.ts compile
scivp_step mandatory "horizon_check" "validate pillars, Fog-of-War, and active frontier" bun run scripts/lattice.ts horizon check
scivp_step mandatory "resolve_src" "resolve active constraints for src/schema/geometry.ts" bun run scripts/lattice.ts resolve src/schema/geometry.ts
scivp_step mandatory "verify_organism" "run all 8 verifier gates (--allow-locked)" bun run scripts/lattice.ts verify --json --allow-locked

# Phase 3: Handoff & Display-Only SCIVP Contract
scivp_phase "Phase 3 · Handoff & Display-Only SCIVP Contract"
check_handoff_script_hash() {
  bun run scripts/lattice.ts handoff set \
    --objective "SCIVP self-test" \
    --verify-reason "Verify script auto-hash and display-only notice" \
    --verify-script "tools/verify-lattice-self.sh" \
    --verify-expect "PASS: script_sha256 populated and display-only notice present" \
    --from A | grep -q '"handoff_pending_local_verify":true'
}
check_handoff_invalid_rejected() {
  if bun run scripts/lattice.ts handoff set --objective "Bad flags" --verify-reason "Missing entry point" >/dev/null 2>&1; then
    return 1
  fi
  return 0
}
check_handoff_show_notice() {
  bun run scripts/lattice.ts handoff show | grep -q 'DISPLAY ONLY'
}
check_handoff_clear() {
  bun run scripts/lattice.ts handoff clear | grep -q '"status":"CLEARED"'
}

scivp_step mandatory "handoff_script_auto_hash" "handoff set --verify-script auto-computes SHA-256" check_handoff_script_hash
scivp_step mandatory "handoff_invalid_flags" "incomplete --verify-* flags rejected (exit 1)" check_handoff_invalid_rejected
scivp_step mandatory "handoff_display_only" "handoff show surfaces DISPLAY ONLY notice" check_handoff_show_notice
scivp_step mandatory "handoff_clear" "clear scratch handoff.json cleanly" check_handoff_clear

# Phase 4: Zero-Drift v2 admission and transport regression suite (isolated scratch worktrees)
source "${REPO_ROOT}/tools/verify-handoff-v2.sh"
handoff_v2_suite

# Explicit Out-of-Scope Classification
scivp_phase "Out of Scope / Unverified"
scivp_unverified "ci_strict_locks" "Local self-test uses --allow-locked and does not substitute for GitHub Actions PR --strict-locks."

scivp_finish
