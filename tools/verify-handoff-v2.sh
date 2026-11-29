#!/usr/bin/env bash
# Zero-Drift handoff v2.0 regression suite. Source from verify-lattice-self.sh or
# run via lattice.ts host-verify. Every scenario uses a disposable Git worktree.
handoff_cli() { bun run scripts/lattice.ts "$@"; }

handoff_json_assert() {
  RESULT="$1" ASSERTION="$2" bun -e 'const d=JSON.parse(process.env.RESULT!); const test=new Function("d", "return ("+process.env.ASSERTION+")"); if (!test(d)) { console.error(JSON.stringify(d)); process.exit(1); }'
}

# Assertions are fixed, repo-tracked test expressions, never handoff content.
handoff_assert_file() { handoff_json_assert "$(cat handoff.json)" "$1"; }

handoff_expect_exit() {
  local expected="$1" rc=0
  shift
  "$@" || rc=$?
  if [[ "$rc" != "$expected" ]]; then
    echo "Expected exit $expected, got $rc" >&2
    return 1
  fi
}

handoff_scratch() (
  set -euo pipefail
  local scratch wt
  scratch="$(mktemp -d)"
  wt="$scratch/wt"
  trap 'git -C "$REPO_ROOT" worktree remove --force "$wt" >/dev/null 2>&1 || true; rm -rf "$scratch"' EXIT
  git -C "$REPO_ROOT" worktree add --quiet --detach "$wt" HEAD
  cd "$wt"
  # Do not let nested verifier writes leak into outer SCIVP logs.
  unset LATTICE_REPO_ROOT
  handoff_cli handoff clear >/dev/null
  "$@"
)

handoff_v2_schema() {
  handoff_cli verify --json --allow-locked >/dev/null
  handoff_cli handoff set --cross-mode --from A --objective "Schema test" \
    --dead-end "trial :: failure :: rejected" --assumption "provisional; blast radius: action" \
    --confirmed-assumption "owner confirmed; blast radius: action" \
    --next-file src/schema/geometry.ts --do-not-touch 'lattice/**' \
    --ref "src/schema/geometry.ts :: contract" >/dev/null
  handoff_assert_file 'd.schema_version==="2.0" && /^ho-\d{8}-[0-9a-f]{6}$/.test(d.handoff_id) && d.parent_handoff_id===null && !d.bindings.dirty && typeof d.bindings.branch==="string" && /^[a-f0-9]{40}$/.test(d.bindings.git_head) && ["tree_digest","axioms_hash","decisions_sha256","frontier_hash"].every(k=>/^[a-f0-9]{64}$/.test(d.bindings[k])) && d.bindings.frontier_id==="CAP-1" && d.dead_ends[0].failure_signature==="failure" && d.assumptions.map(a=>a.status).join(",")==="provisional_unconfirmed,confirmed_by_owner" && d.scope_fence.touched_files.length===0 && d.scope_fence.next_files[0]==="src/schema/geometry.ts" && d.scope_fence.do_not_touch[0]==="lattice/**" && /^[a-f0-9]{64}$/.test(d.references[0].sha256) && d.proof.status==="PASS" && d.proof.current && d.proof.failing_lemmas.length===0 && d.proof.proven_lemmas.includes("bun:test-full")'
  local digest
  digest="$(bun -e 'import {createHash} from "node:crypto"; import {readFileSync} from "node:fs"; console.log(createHash("sha256").update(readFileSync("src/schema/geometry.ts")).digest("hex"))')"
  handoff_json_assert "$(cat handoff.json)" "d.references[0].sha256===\"$digest\""
  handoff_json_assert "$(handoff_cli handoff check)" 'd.status==="READY"'
  handoff_expect_exit 1 handoff_cli handoff set --objective missing --ref "missing-file :: required"
}

handoff_v2_relay() {
  handoff_cli handoff set --objective first --ext-ref "spec#v1 :: reference" >/dev/null
  handoff_cli handoff ack --have 'spec#v1' >/dev/null
  handoff_json_assert "$(handoff_cli handoff check)" 'd.status==="READY"'
  local first out rc=0
  first="$(bun -e 'console.log(JSON.parse(await Bun.file("handoff.json").text()).handoff_id)')"
  handoff_cli handoff set --objective second --ext-ref "spec#v1 :: reference" >/dev/null
  handoff_assert_file "d.parent_handoff_id===\"$first\" && d.handoff_id!==\"$first\""
  out="$(handoff_cli handoff check)" || rc=$?
  [[ "$rc" == 3 ]]
  handoff_json_assert "$out" 'd.status==="BLOCKED" && d.references[0].state==="EXTERNAL_MUST_CONFIRM"'
  handoff_cli handoff ack --have 'spec#v1' >/dev/null
  handoff_json_assert "$(handoff_cli handoff check)" 'd.status==="READY"'
  handoff_cli handoff set --fresh --objective independent >/dev/null
  handoff_assert_file 'd.parent_handoff_id===null'
}

handoff_v2_dirty() {
  printf 'scratch\n' > .handoff-v2-scratch
  handoff_expect_exit 1 handoff_cli handoff set --cross-mode --objective dirty
  [[ ! -e handoff.json ]]
  handoff_json_assert "$(handoff_cli handoff set --objective local-wip)" 'd.warning.includes("DIRTY_HANDOFF")'
  handoff_assert_file 'd.bindings.dirty && d.scope_fence.touched_files.includes(".handoff-v2-scratch")'
  handoff_json_assert "$(handoff_cli handoff check)" 'd.status==="READY"'
  git add .handoff-v2-scratch
  printf 'different\n' > .handoff-v2-scratch
  local out rc=0
  out="$(handoff_cli handoff check)" || rc=$?
  [[ "$rc" == 3 ]]
  handoff_json_assert "$out" 'd.status==="STALE_HANDOFF" && d.mismatched_keys.includes("tree_digest")'
}

handoff_v2_refs() {
  handoff_cli handoff set --objective refs --ref "README.md :: docs" >/dev/null
  local out rc=0
  printf '\nchanged\n' >> README.md
  out="$(handoff_cli handoff check)" || rc=$?
  [[ "$rc" == 3 ]]
  handoff_json_assert "$out" 'd.status==="STALE_HANDOFF" && d.mismatched_keys.includes("tree_digest") && d.references[0].state==="MODIFIED_REF"'
  rm README.md
  rc=0
  out="$(handoff_cli handoff check)" || rc=$?
  [[ "$rc" == 3 ]]
  handoff_json_assert "$out" 'd.references[0].state==="MISSING"'
}

handoff_v2_governance() {
  handoff_cli handoff set --objective governance >/dev/null
  local out rc=0
  printf '\n' >> lattice/axioms.json
  printf '\n' >> lattice/decisions.json
  printf '\n' >> lattice/frontier.json
  out="$(handoff_cli handoff check)" || rc=$?
  [[ "$rc" == 3 ]]
  handoff_json_assert "$out" 'd.status==="GOVERNANCE_DRIFT" && ["tree_digest","axioms_hash","decisions_sha256","frontier_hash"].every(k=>d.mismatched_keys.includes(k))'
}

handoff_v2_transport() {
  handoff_cli handoff set --cross-mode --objective relay >/dev/null
  git add handoff.json
  handoff_json_assert "$(handoff_cli handoff check)" 'd.status==="READY" && !d.live_bindings.dirty'
  git -c user.name="Lattice test" -c user.email="lattice-test@example.invalid" commit --quiet --no-gpg-sign -m "scratch handoff transport"
  handoff_json_assert "$(handoff_cli handoff check)" 'd.status==="READY" && !d.live_bindings.dirty && d.live_bindings.git_head!==null'
  handoff_cli handoff clear >/dev/null
  git add -A
  git -c user.name="Lattice test" -c user.email="lattice-test@example.invalid" commit --quiet --no-gpg-sign -m "scratch handoff closure"
  [[ ! -e handoff.json ]]
  handoff_json_assert "$(handoff_cli verify --json --allow-locked --forbid-handoff)" 'd.status==="PASS"'
}

handoff_v2_zombie() {
  handoff_cli handoff set --objective zombie >/dev/null
  local out rc=0
  out="$(handoff_cli verify --json --allow-locked)"
  handoff_json_assert "$out" 'd.status==="PASS" && d.active_counterexamples.some(x=>x.code==="ACTIVE_HANDOFF_PRESENT" && x.severity==="warning")'
  out="$(handoff_cli verify --json --allow-locked --forbid-handoff)" || rc=$?
  [[ "$rc" == 1 ]]
  handoff_json_assert "$out" 'd.status==="FAIL" && d.active_counterexamples.some(x=>x.code==="ACTIVE_HANDOFF_PRESENT" && x.severity==="error")'
  handoff_cli handoff set --objective failing-proof >/dev/null
  handoff_assert_file 'd.proof.status==="FAIL" && d.proof.current && d.proof.failing_lemmas.includes("ACTIVE_HANDOFF_PRESENT")'
}

handoff_v2_display() {
  handoff_cli handoff set --objective display --verify-reason "Host test" \
    --verify-cmd "touch .handoff-v2-executed" --verify-expect "Marker absent" \
    --verify-cleanup "touch .handoff-v2-executed" >/dev/null
  handoff_json_assert "$(handoff_cli handoff show)" 'd.pending_owner_verify && d.verify_local_notice.includes("DISPLAY ONLY")'
  handoff_json_assert "$(handoff_cli handoff check)" 'd.status==="READY" && d.pending_owner_verify && d.verify_local_notice.includes("DISPLAY ONLY")'
  handoff_json_assert "$(handoff_cli status)" 'd.pending_owner_verify && d.verify_local_notice.includes("DISPLAY ONLY")'
  [[ ! -e .handoff-v2-executed ]]
}

handoff_v2_suite() {
  scivp_phase "Zero-Drift Handoff v2.0 · Isolated regression checks"
  scivp_step mandatory "handoff_v2_schema" "v2 bindings, proof, ref SHA-256, arrays, missing-ref rejection and READY" handoff_scratch handoff_v2_schema
  scivp_step mandatory "handoff_v2_relay" "parent chain, fresh ID, external ack isolation and READY" handoff_scratch handoff_v2_relay
  scivp_step mandatory "handoff_v2_dirty" "cross-mode dirty rejection, local warning and touched files" handoff_scratch handoff_v2_dirty
  scivp_step mandatory "handoff_v2_refs" "modified and missing reference diagnostics" handoff_scratch handoff_v2_refs
  scivp_step mandatory "handoff_v2_governance" "governance drift and exact mismatched keys" handoff_scratch handoff_v2_governance
  scivp_step mandatory "handoff_v2_transport" "handoff-only commits preserve admission; clean closure" handoff_scratch handoff_v2_transport
  scivp_step mandatory "handoff_v2_zombie" "default warning, forbid-handoff error and failing proof snapshot" handoff_scratch handoff_v2_zombie
  scivp_step mandatory "handoff_v2_display" "pending owner verification in check/show/status; no execution" handoff_scratch handoff_v2_display
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
  set -euo pipefail
  REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
  cd "$REPO_ROOT"
  source "$REPO_ROOT/scripts/scivp-ui.sh"
  scivp_parse_args "$@"
  scivp_header "$(basename "$REPO_ROOT")" "${LATTICE_BRANCH:-$(git branch --show-current)}" \
    "${LATTICE_COMMIT_SHA:-$(git rev-parse HEAD)}" "${LATTICE_BASE_SHA:-none}" \
    "${LATTICE_SCRIPT_PATH:-tools/verify-handoff-v2.sh}" "${LATTICE_SCRIPT_SHA256:-}" \
    "host_acceptance_only" "${BASH_SOURCE[0]}"
  scivp_confirm "Run isolated handoff v2.0 regression worktrees with Bun and Git." \
    "No pushes, merges, package installs or active checkout edits." \
    "Eight mandatory regression scenarios; temporary Git worktrees removed on exit."
  handoff_v2_suite
  scivp_unverified "ci_strict_locks" "Owner-authorized harness changes still require strict CI review; local tests use --allow-locked."
  scivp_finish
fi
