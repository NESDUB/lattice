#!/usr/bin/env bash
# SCIVP host acceptance for this owner-authorized harness change.
# Run only after reviewing the pinned script and checking its SHA-256.
set -uo pipefail
umask 077
base=5e0e5e23619864eb4268ec68473513edb2bde8d4
target=${1:-}
expected_hash=${2:-}
if [[ ! "$target" =~ ^[0-9a-f]{40}$ || ! "$expected_hash" =~ ^[0-9a-f]{64}$ ]]; then
  printf '%s\n' 'Usage: bash verify-scivp.sh <commit-sha> <script-sha256>' >&2
  exit 2
fi
ids=(prerequisites commit_parity consent isolated_checkout syntax_init syntax_scivp launcher_noninteractive launcher_yes_rejected local_authorized_proof baseline script_auto_hash script_explicit_hash script_missing_with_hash mixed_entry legacy_entry invalid_flags display_only cleanup_handoff final_clean scratch_cleanup)
states=()
executed=()
codes=()
for id in "${ids[@]}"; do states+=(unverified); executed+=(false); codes+=(null); done
scratch=
work=
repo=
os=unknown
arch=unknown
bun_version=unknown
safe_value() {
  case "$1" in (*[!a-zA-Z0-9._-]*|'') printf unknown;; (*) printf '%s' "$1";; esac
}
record() {
  local i
  for ((i=0;i<${#ids[@]};i++)); do
    if [[ "${ids[i]}" == "$1" ]]; then
      states[i]=$2
      executed[i]=$3
      codes[i]=$4
      printf '%s: %s\n' "$1" "$2" >&2
      return 0
    fi
  done
  return 1
}
finish() {
  local rc=$? i overall=passed
  trap - EXIT
  if [[ -n "$scratch" ]]; then
    if [[ -n "$work" && -d "$work" ]]; then
      if ! git -C "$repo" worktree remove --force "$work" >/dev/null 2>&1; then
        record scratch_cleanup failed true 1
      fi
    fi
    if [[ -n "$work" && -d "$work" ]]; then
      record scratch_cleanup failed true 1
    elif rm -rf -- "$scratch"; then
      record scratch_cleanup passed true 0
    else
      record scratch_cleanup failed true 1
    fi
  else
    record scratch_cleanup skipped false null
  fi
  for ((i=0;i<${#ids[@]};i++)); do
    if [[ "${states[i]}" == unverified && "$rc" != 0 ]]; then states[i]=blocked; fi
    [[ "${states[i]}" == passed ]] || overall=failed
  done
  [[ "$rc" == 0 ]] || overall=failed
  printf '{"schema_version":"1.0","scope":"host_acceptance_only","commit_sha":"%s","script_sha256":"%s","base_sha":"%s","host":{"os":"%s","arch":"%s","bun":"%s"},"status":"%s","checks":[' "$target" "$expected_hash" "$base" "$os" "$arch" "$bun_version" "$overall"
  for ((i=0;i<${#ids[@]};i++)); do
    ((i==0)) || printf ','
    printf '{"id":"%s","mandatory":true,"executed":%s,"status":"%s","exit_code":%s}' "${ids[i]}" "${executed[i]}" "${states[i]}" "${codes[i]}"
  done
  printf '],"ci_acceptance":"unverified","note":"Local owner-authorized proof does not waive strict CI."}\n'
  [[ "$overall" == passed ]] && exit 0
  exit 1
}
trap finish EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
fail() { record "$1" failed true "$2"; exit 1; }
blocked() { record "$1" blocked false null; exit 1; }
hash_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    sha256sum "$1" | awk '{print $1}'
  fi
}
for tool in git bash bun awk cmp mktemp uname; do
  command -v "$tool" >/dev/null 2>&1 || blocked prerequisites
done
if ! command -v shasum >/dev/null 2>&1 && ! command -v sha256sum >/dev/null 2>&1; then blocked prerequisites; fi
os=$(safe_value "$(uname -s)")
arch=$(safe_value "$(uname -m)")
bun_version=$(safe_value "$(bun --version 2>/dev/null)")
repo=$(git rev-parse --show-toplevel 2>/dev/null) || blocked prerequisites
[[ "$os" == Darwin && "$bun_version" != unknown ]] || blocked prerequisites
record prerequisites passed true 0

# Refuse any changed scope before the explicitly authorized local --allow-locked check.
[[ "$(git -C "$repo" rev-parse --verify "$target^{commit}" 2>/dev/null)" == "$target" ]] || fail commit_parity 1
git -C "$repo" merge-base --is-ancestor "$base" "$target" || fail commit_parity 1
[[ "$(hash_file "$0")" == "$expected_hash" ]] || fail commit_parity 1
[[ "$(git -C "$repo" show "$target:tools/verify-scivp.sh" | { if command -v shasum >/dev/null 2>&1; then shasum -a 256; else sha256sum; fi; } | awk '{print $1}')" == "$expected_hash" ]] || fail commit_parity 1
changed=$(git -C "$repo" diff --name-only "$base" "$target") || fail commit_parity 1
[[ "$changed" == $'AGENTS.md\nREADME.md\nscripts/lattice.ts\nskills/lattice/SKILL.md\ntools/verify-scivp.sh' ]] || fail commit_parity 1
record commit_parity passed true 0

printf '%s\n' 'SCIVP: create a temporary detached Git worktree, write scratch handoff/Blackboard files, run Bun tests with the explicitly owner-authorized local --allow-locked flag, then remove the scratch worktree. No installs, sudo, push, merge or active checkout changes.' >&2
printf '%s' 'Approve the explicitly owner-authorized local --allow-locked check? [y/N] ' >&2
if ! IFS= read -r answer; then blocked consent; fi
case "$answer" in y|Y|yes|YES) record consent passed true 0;; *) record consent skipped true 1; exit 1;; esac
scratch=$(mktemp -d "${TMPDIR:-/tmp}/lattice-scivp.XXXXXXXX") || blocked isolated_checkout
work="$scratch/worktree"
git -C "$repo" -c core.hooksPath=/dev/null worktree add --detach "$work" "$target" >"$scratch/setup.log" 2>&1 || fail isolated_checkout 1
cd "$work" || fail isolated_checkout 1
[[ "$(git rev-parse HEAD)" == "$target" && "$(hash_file tools/verify-scivp.sh)" == "$expected_hash" && -z "$(git status --porcelain)" ]] || fail isolated_checkout 1
[[ ! -e handoff.json && ! -e .lattice/handoff-ack.json ]] || fail isolated_checkout 1
record isolated_checkout passed true 0
bash -n init.sh >"$scratch/syntax-init.log" 2>&1 || fail syntax_init 1
record syntax_init passed true 0
bash -n tools/verify-scivp.sh >"$scratch/syntax-scivp.log" 2>&1 || fail syntax_scivp 1
record syntax_scivp passed true 0

# Exercise the trusted launcher refusal paths without any owner approval or fetch.
# Do not simulate affirmative consent or execute a target script.
if bun run scripts/lattice.ts host-verify --branch feat/single-command-verify --sha "$target" --script tools/verify-scivp.sh --sha256 "$expected_hash" --trusted-sha "$target" </dev/null >"$scratch/launcher.log" 2>&1; then
  fail launcher_noninteractive 1
fi
grep -q 'requires an interactive owner TTY' "$scratch/launcher.log" || fail launcher_noninteractive 1
record launcher_noninteractive passed true 0
if bun run scripts/lattice.ts host-verify --yes true </dev/null >"$scratch/launcher.log" 2>&1; then
  fail launcher_yes_rejected 1
fi
grep -q 'Invalid host-verify arguments' "$scratch/launcher.log" || fail launcher_yes_rejected 1
record launcher_yes_rejected passed true 0

cli() { bun run scripts/lattice.ts "$@"; }
json_check() {
  SCIVP_JSON="$1" SCIVP_SHA="$target" SCIVP_HASH="$expected_hash" bun -e "const j=JSON.parse(require('node:fs').readFileSync(process.env.SCIVP_JSON,'utf8')); process.exit(($2)?0:1)" >/dev/null 2>&1
}
# The owner authorized this local verification only. CI remains strict.
cli verify --json --base "$base" --allow-locked >"$scratch/proof.log" 2>&1 || fail local_authorized_proof 1
json_check .lattice/blackboard.json 'j.status==="PASS" && j.git_head===process.env.SCIVP_SHA && j.dirty===false && j.active_counterexamples.length===0 && j.new_dependencies.length===0 && j.proven_lemmas.includes("bun:test-full") && j.locked_paths_touched.slice().sort().join(",")==="AGENTS.md,scripts/lattice.ts"' || fail local_authorized_proof 1
record local_authorized_proof passed true 0
cli status >"$scratch/status.json" 2>"$scratch/error.log" && json_check "$scratch/status.json" 'j.handoff_pending_local_verify===false && j.status==="PASS" && j.stale===false' || fail baseline 1
record baseline passed true 0

set_handoff() { cli handoff set --objective "SCIVP scratch test" --verify-reason "Native host verification" --verify-expect "first" --verify-expect "second" "$@" >"$scratch/set.json" 2>"$scratch/error.log"; }
show_handoff() { cli handoff show >"$scratch/show.json" 2>"$scratch/error.log" && cli status >"$scratch/status.json" 2>"$scratch/error.log"; }
script_check() {
  json_check "$scratch/set.json" 'j.handoff_pending_local_verify===true' &&
  json_check "$scratch/show.json" "$1" &&
  json_check "$scratch/status.json" "$2"
}
set_handoff --verify-script tools/verify-scivp.sh && show_handoff &&
  script_check 'j.handoff_pending_local_verify===true && j.stale===false && j.verify_local.commands.length===0 && j.verify_local.script==="tools/verify-scivp.sh" && j.verify_local.script_sha256===process.env.SCIVP_HASH && j.verify_local.expect.join(",")==="first,second" && j.verify_local_notice.includes("DISPLAY ONLY")' 'j.handoff_pending_local_verify===true && j.handoff.verify_local.script_sha256===process.env.SCIVP_HASH && j.verify_local_notice.includes("DISPLAY ONLY")' || fail script_auto_hash 1
record script_auto_hash passed true 0
set_handoff --verify-script tools/verify-scivp.sh --verify-script-sha256 "$expected_hash" && show_handoff &&
  json_check "$scratch/show.json" 'j.verify_local.script_sha256===process.env.SCIVP_HASH' || fail script_explicit_hash 1
record script_explicit_hash passed true 0
set_handoff --verify-script tools/verify-not-present.sh --verify-script-sha256 "$expected_hash" && show_handoff &&
  json_check "$scratch/show.json" 'j.verify_local.script==="tools/verify-not-present.sh" && j.verify_local.script_sha256===process.env.SCIVP_HASH' || fail script_missing_with_hash 1
record script_missing_with_hash passed true 0
set_handoff --verify-script tools/verify-scivp.sh --verify-cmd 'touch scivp-executed.marker' --verify-cmd 'echo second-command' --verify-cleanup 'touch scivp-executed.marker' && show_handoff &&
  json_check "$scratch/show.json" 'j.verify_local.commands.join("|")==="touch scivp-executed.marker|echo second-command" && j.verify_local.cleanup==="touch scivp-executed.marker" && j.verify_local.script_sha256===process.env.SCIVP_HASH' || fail mixed_entry 1
record mixed_entry passed true 0
set_handoff --verify-cmd 'touch scivp-executed.marker' && show_handoff &&
  json_check "$scratch/show.json" 'j.verify_local.commands.length===1 && !("script" in j.verify_local) && j.handoff_pending_local_verify===true' || fail legacy_entry 1
record legacy_entry passed true 0

cp handoff.json "$scratch/before.json" || fail invalid_flags 1
reject() {
  local rc
  cli handoff set --objective "Rejected scratch test" "$@" >"$scratch/reject.log" 2>&1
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
reject --verify-reason why --verify-expect ' ' --verify-script tools/verify-scivp.sh || fail invalid_flags 1
record invalid_flags passed true 0

# A sentinel script and shell commands must remain inert even when displayed.
printf '%s\n' '#!/usr/bin/env bash' 'touch scivp-executed.marker' >tools/verify-sentinel.sh || fail display_only 1
set_handoff --verify-script tools/verify-sentinel.sh --verify-cmd 'touch scivp-executed.marker' --verify-cleanup 'touch scivp-executed.marker' &&
show_handoff && [[ ! -e scivp-executed.marker ]] || fail display_only 1
record display_only passed true 0
cli handoff clear >"$scratch/clear.json" 2>"$scratch/error.log" &&
[[ ! -e scivp-executed.marker && ! -e handoff.json ]] &&
rm -- tools/verify-sentinel.sh &&
show_handoff &&
json_check "$scratch/show.json" 'j.status==="NO_HANDOFF" && j.handoff_pending_local_verify===false' &&
json_check "$scratch/status.json" 'j.handoff_pending_local_verify===false && j.status==="PASS" && j.stale===false' || fail cleanup_handoff 1
record cleanup_handoff passed true 0
[[ -z "$(git status --porcelain)" && "$(git rev-parse HEAD)" == "$target" ]] || fail final_clean 1
record final_clean passed true 0
exit 0
