#!/usr/bin/env bash
# SCIVP host acceptance. Verify both files from the pinned commit before sourcing.
set -o pipefail
umask 077
base=7380fae0a23da28371011911bf5255d0a1dde3d8
target=${1:-}; expected_hash=${2:-}; shift 2 || exit 2
[[ "$target" =~ ^[0-9a-f]{40}$ && "$expected_hash" =~ ^[0-9a-f]{64}$ ]] || exit 2
repo=$(git rev-parse --show-toplevel) || exit 2
hash_file() { if command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | awk '{print $1}'; else sha256sum "$1" | awk '{print $1}'; fi; }
hash_stdin() { if command -v shasum >/dev/null 2>&1; then shasum -a 256 | awk '{print $1}'; else sha256sum | awk '{print $1}'; fi; }
helper=${SCIVP_UI_PATH:-"$repo/scripts/scivp-ui.sh"}
[[ "$(hash_file "$0")" == "$expected_hash" && "$(git -C "$repo" show "$target:tools/verify-scivp.sh" | hash_stdin)" == "$expected_hash" ]] || exit 2
pinned_helper_hash=$(git -C "$repo" show "$target:scripts/scivp-ui.sh" | hash_stdin) || exit 2
[[ "$pinned_helper_hash" =~ ^[0-9a-f]{64}$ && -f "$helper" && "$(hash_file "$helper")" == "$pinned_helper_hash" ]] || { printf 'Pinned helper missing or mismatched.\n' >&2; exit 2; }
source "$helper"
scivp_init "$repo" "$0" "$@" || exit 2
scivp_header NESDUB/lattice agents/chatgpt/scivp-terminal-ux "$target" "$base" tools/verify-scivp.sh "$expected_hash" || exit 2
scratch=; work=
scivp_plan 'Phase 1 · Preflight' mandatory prerequisites 'Git, Bash, Bun and SHA-256 available' || exit 2
scivp_plan 'Phase 1 · Preflight' mandatory commit_parity 'Exact commit and script parity' || exit 2
scivp_plan 'Phase 1 · Preflight' mandatory consent 'Owner approval' || exit 2
scivp_plan 'Phase 2 · Isolated Environment & Syntax' mandatory isolated_checkout 'Disposable detached worktree' || exit 2
scivp_plan 'Phase 2 · Isolated Environment & Syntax' mandatory syntax_init 'bash -n init.sh' || exit 2
scivp_plan 'Phase 2 · Isolated Environment & Syntax' mandatory syntax_scivp 'bash -n helper and task script' || exit 2
scivp_plan 'Phase 2 · Isolated Environment & Syntax' mandatory local_authorized_proof 'Owner-authorized local verifier; strict CI separate' || exit 2
scivp_plan 'Phase 3 · Handoff & SCIVP Contract' mandatory baseline 'No pending local verification' || exit 2
scivp_plan 'Phase 3 · Handoff & SCIVP Contract' mandatory script_auto_hash 'Auto-computed SHA-256 matches' || exit 2
scivp_plan 'Phase 3 · Handoff & SCIVP Contract' mandatory script_explicit_hash 'Explicit checksum matches' || exit 2
scivp_plan 'Phase 3 · Handoff & SCIVP Contract' mandatory script_missing_with_hash 'Absent script with explicit checksum' || exit 2
scivp_plan 'Phase 3 · Handoff & SCIVP Contract' mandatory mixed_entry 'Script and commands coexist' || exit 2
scivp_plan 'Phase 3 · Handoff & SCIVP Contract' mandatory legacy_entry 'Command-only compatibility' || exit 2
scivp_plan 'Phase 3 · Handoff & SCIVP Contract' mandatory invalid_flags 'Invalid flags rejected, handoff unchanged' || exit 2
scivp_plan 'Phase 3 · Handoff & SCIVP Contract' mandatory display_only 'No handed-off commands or script executed' || exit 2
scivp_plan 'Phase 4 · Cleanup & Integrity' mandatory cleanup_handoff 'Temporary handoff cleared' || exit 2
scivp_plan 'Phase 4 · Cleanup & Integrity' mandatory final_clean 'Scratch checkout clean' || exit 2
scivp_plan 'Phase 4 · Cleanup & Integrity' mandatory scratch_cleanup 'Remove run-owned scratch resources' || exit 2
scivp_plan 'Out of Scope / Unverified' optional ci_acceptance 'Local owner-authorized proof does not waive strict CI.' || exit 2

finish() {
  local rc=$?
  trap - EXIT
  if [[ -n "$scratch" ]]; then
    scivp_step mandatory scratch_cleanup 'Remove run-owned worktree and temporary files' cleanup_scratch || rc=1
  else
    scivp_skip scratch_cleanup 'No worktree created'
  fi
  scivp_unverified ci_acceptance 'Local owner-authorized proof does not waive strict CI.'
  scivp_finish "$rc"
  exit $?
}
trap finish EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
cleanup_scratch() {
  cd "$repo" || return 1
  if [[ -n "$work" && -d "$work" ]]; then scivp_run git -C "$repo" worktree remove --force "$work" || return 1; fi
  scivp_run rm -rf -- "$scratch"
}
capture() {
  local dest=$1 rc; shift
  printf '+ '; printf '%q ' "$@"; printf '\n'
  "$@" | tee "$dest"; rc=$?
  return "$rc"
}

check_prerequisites() {
for tool in git bash bun awk cmp mktemp uname; do
  command -v "$tool" >/dev/null 2>&1 || return 1
done
if ! command -v shasum >/dev/null 2>&1 && ! command -v sha256sum >/dev/null 2>&1; then return 1; fi
[[ "$SCIVP_OS" == Darwin || "$SCIVP_OS" == Linux ]] && [[ "$SCIVP_BUN" != unknown ]] || return 1
}

check_commit_parity() {
# Refuse any changed scope before the explicitly authorized local --allow-locked check.
[[ "$(git -C "$repo" rev-parse --verify "$target^{commit}" 2>/dev/null)" == "$target" ]] || return 1
[[ "$(git -C "$repo" rev-parse "$target^" 2>/dev/null)" == "$base" ]] || return 1
[[ "$(hash_file "$0")" == "$expected_hash" ]] || return 1
[[ "$(git -C "$repo" show "$target:tools/verify-scivp.sh" | { if command -v shasum >/dev/null 2>&1; then shasum -a 256; else sha256sum; fi; } | awk '{print $1}')" == "$expected_hash" ]] || return 1
changed=$(git -C "$repo" diff --name-only "$base" "$target") || return 1
[[ "$changed" == $'.github/CODEOWNERS\nAGENTS.md\nREADME.md\ninit.sh\nscripts/lattice.ts\nscripts/scivp-ui.sh\nskills/lattice/SKILL.md\ntools/verify-scivp.sh' ]] || return 1
}

check_isolated_checkout() {
scratch=$(mktemp -d "${TMPDIR:-/tmp}/lattice-scivp.XXXXXXXX") || return 1
work="$scratch/worktree"
git -C "$repo" -c core.hooksPath=/dev/null worktree add --detach "$work" "$target" || return 1
cd "$work" || return 1
[[ "$(git rev-parse HEAD)" == "$target" && "$(hash_file tools/verify-scivp.sh)" == "$expected_hash" && -z "$(git status --porcelain)" ]] || return 1
[[ ! -e handoff.json && ! -e .lattice/handoff-ack.json ]] || return 1
}

check_syntax_init() {
bash -n init.sh || return 1
}

check_syntax_scivp() {
scivp_run bash -n scripts/scivp-ui.sh && scivp_run bash -n tools/verify-scivp.sh || return 1
}

check_local_authorized_proof() {
cli() { bun run scripts/lattice.ts "$@"; }
json_check() {
  SCIVP_JSON="$1" SCIVP_SHA="$target" SCIVP_HASH="$expected_hash" bun -e "const j=JSON.parse(require('node:fs').readFileSync(process.env.SCIVP_JSON,'utf8')); process.exit(($2)?0:1)"
}
# The owner authorized this local verification only. CI remains strict.
scivp_run cli verify --json --base "$base" --allow-locked || return 1
json_check .lattice/blackboard.json 'j.status==="PASS" && j.git_head===process.env.SCIVP_SHA && j.dirty===false && j.active_counterexamples.length===0 && j.new_dependencies.length===0 && j.proven_lemmas.includes("bun:test-full") && j.locked_paths_touched.slice().sort().join(",")===".github/CODEOWNERS,AGENTS.md,scripts/lattice.ts,scripts/scivp-ui.sh"' || return 1
}

check_baseline() {
capture "$scratch/status.json" cli status && json_check "$scratch/status.json" 'j.handoff_pending_local_verify===false && j.status==="PASS" && j.stale===false' || return 1
}

check_script_auto_hash() {
set_handoff() { capture "$scratch/set.json" cli handoff set --objective "SCIVP scratch test" --verify-reason "Native host verification" --verify-expect "first" --verify-expect "second" "$@"; }
show_handoff() { capture "$scratch/show.json" cli handoff show && capture "$scratch/status.json" cli status; }
script_check() {
  json_check "$scratch/set.json" 'j.handoff_pending_local_verify===true' &&
  json_check "$scratch/show.json" "$1" &&
  json_check "$scratch/status.json" "$2"
}
set_handoff --verify-script tools/verify-scivp.sh && show_handoff &&
  script_check 'j.handoff_pending_local_verify===true && j.stale===false && j.verify_local.commands.length===0 && j.verify_local.script==="tools/verify-scivp.sh" && j.verify_local.script_sha256===process.env.SCIVP_HASH && j.verify_local.expect.join(",")==="first,second" && j.verify_local_notice.includes("DISPLAY ONLY")' 'j.handoff_pending_local_verify===true && j.handoff.verify_local.script_sha256===process.env.SCIVP_HASH && j.verify_local_notice.includes("DISPLAY ONLY")' || return 1
}

check_script_explicit_hash() {
set_handoff --verify-script tools/verify-scivp.sh --verify-script-sha256 "$expected_hash" && show_handoff &&
  json_check "$scratch/show.json" 'j.verify_local.script_sha256===process.env.SCIVP_HASH' || return 1
}

check_script_missing_with_hash() {
set_handoff --verify-script tools/verify-not-present.sh --verify-script-sha256 "$expected_hash" && show_handoff &&
  json_check "$scratch/show.json" 'j.verify_local.script==="tools/verify-not-present.sh" && j.verify_local.script_sha256===process.env.SCIVP_HASH' || return 1
}

check_mixed_entry() {
set_handoff --verify-script tools/verify-scivp.sh --verify-cmd 'touch scivp-executed.marker' --verify-cmd 'echo second-command' --verify-cleanup 'touch scivp-executed.marker' && show_handoff &&
  json_check "$scratch/show.json" 'j.verify_local.commands.join("|")==="touch scivp-executed.marker|echo second-command" && j.verify_local.cleanup==="touch scivp-executed.marker" && j.verify_local.script_sha256===process.env.SCIVP_HASH' || return 1
}

check_legacy_entry() {
set_handoff --verify-cmd 'touch scivp-executed.marker' && show_handoff &&
  json_check "$scratch/show.json" 'j.verify_local.commands.length===1 && !("script" in j.verify_local) && j.handoff_pending_local_verify===true' || return 1
}

check_invalid_flags() {
cp handoff.json "$scratch/before.json" || return 1
reject() {
  local rc
  scivp_run cli handoff set --objective "Rejected scratch test" "$@"
  rc=$?
  [[ "$rc" == 1 ]] && cmp -s handoff.json "$scratch/before.json"
}
bad_hash=0000000000000000000000000000000000000000000000000000000000000000
reject --verify-script tools/verify-scivp.sh --verify-expect ok &&
reject --verify-reason why --verify-script tools/verify-scivp.sh &&
reject --verify-reason why --verify-expect ok &&
reject --verify-reason why --verify-expect ok --verify-cmd 'echo ok' --verify-script-sha256 "$expected_hash" &&
reject --verify-reason why --verify-expect ok --verify-script tools/verify-scivp.sh --verify-script-sha256 bad &&
reject --verify-reason why --verify-expect ok --verify-script tools/verify-scivp.sh --verify-script-sha256 "$bad_hash" &&
reject --verify-reason why --verify-expect ok --verify-script tools/verify-not-present.sh &&
reject --verify-reason why --verify-expect ok --verify-script ../outside.sh &&
reject --verify-reason why --verify-expect ok --verify-script tools/verify-scivp.sh --verify-script tools/verify-scivp.sh &&
reject --verify-reason why --verify-expect ok --verify-script &&
reject --verify-reason why --verify-expect ok --verify-script tools/verify-scivp.sh --verify-unknown x &&
reject --verify-reason why --verify-expect ' ' --verify-script tools/verify-scivp.sh || return 1
}

check_display_only() {
# A sentinel script and shell commands must remain inert even when displayed.
printf '%s\n' '#!/usr/bin/env bash' 'touch scivp-executed.marker' >tools/verify-sentinel.sh || return 1
set_handoff --verify-script tools/verify-sentinel.sh --verify-cmd 'touch scivp-executed.marker' --verify-cleanup 'touch scivp-executed.marker' &&
show_handoff && [[ ! -e scivp-executed.marker ]] || return 1
}

check_cleanup_handoff() {
scivp_run cli handoff clear &&
[[ ! -e scivp-executed.marker && ! -e handoff.json ]] &&
rm -- tools/verify-sentinel.sh &&
show_handoff &&
json_check "$scratch/show.json" 'j.status==="NO_HANDOFF" && j.handoff_pending_local_verify===false' &&
json_check "$scratch/status.json" 'j.handoff_pending_local_verify===false && j.status==="PASS" && j.stale===false' || return 1
}

check_final_clean() {
[[ -z "$(git status --porcelain)" && "$(git rev-parse HEAD)" == "$target" ]] || return 1
}

scivp_step mandatory prerequisites 'Git, Bash, Bun and SHA-256 available' check_prerequisites || exit 1
scivp_step mandatory commit_parity 'Exact commit and script parity' check_commit_parity || exit 1
if ((SCIVP_DRY)); then scivp_skip consent 'Dry run: no mutation or clipboard'; exit 1; fi
scivp_confirm consent 'Create temp detached worktree, write scratch state, run authorized local Bun proof, replace private last-run log/JSON and copy sanitized JSON unless --no-copy.' 'No installs, sudo, push, merge or active checkout changes.' '15 checks after preflight and consent' || exit 1
scivp_step mandatory isolated_checkout 'Disposable detached worktree' check_isolated_checkout || exit 1
scivp_step mandatory syntax_init 'bash -n init.sh' check_syntax_init || exit 1
scivp_step mandatory syntax_scivp 'bash -n helper and task script' check_syntax_scivp || exit 1
scivp_step mandatory local_authorized_proof 'Owner-authorized local verifier; strict CI separate' check_local_authorized_proof || exit 1
scivp_step mandatory baseline 'No pending local verification' check_baseline || exit 1
scivp_step mandatory script_auto_hash 'Auto-computed SHA-256 matches' check_script_auto_hash || exit 1
scivp_step mandatory script_explicit_hash 'Explicit checksum matches' check_script_explicit_hash || exit 1
scivp_step mandatory script_missing_with_hash 'Absent script with explicit checksum' check_script_missing_with_hash || exit 1
scivp_step mandatory mixed_entry 'Script and commands coexist' check_mixed_entry || exit 1
scivp_step mandatory legacy_entry 'Command-only compatibility' check_legacy_entry || exit 1
scivp_step mandatory invalid_flags 'Invalid flags rejected, handoff unchanged' check_invalid_flags || exit 1
scivp_step mandatory display_only 'No handed-off commands or script executed' check_display_only || exit 1
scivp_step mandatory cleanup_handoff 'Temporary handoff cleared' check_cleanup_handoff || exit 1
scivp_step mandatory final_clean 'Scratch checkout clean' check_final_clean || exit 1
exit 0
