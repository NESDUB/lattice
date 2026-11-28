#!/usr/bin/env bash
# ==============================================================================
# Lattice SCIVP Terminal UI Helper — Zero Hidden Information Standard
#
# Owner-locked helper sourced by repo-tracked verification scripts
# (`tools/verify-*.sh`). Compatible with macOS Bash 3.2+ and Linux Bash 4/5.
#
# Standard flags parsed via `scivp_parse_args "$@"`:
#   --stream / -v   Stream raw command stdout/stderr live under every check
#   --json          Suppress pretty UI; print only sanitized Evidence JSON
#   --no-copy       Skip automatic clipboard copy (pbcopy/wl-copy/xclip)
#   --dry-run       Print provenance and planned steps without running checks
# ==============================================================================

SCIVP_STREAM=false
SCIVP_JSON_ONLY=false
SCIVP_NO_COPY=false
SCIVP_DRY_RUN=false

SCIVP_REPO=""
SCIVP_BRANCH=""
SCIVP_COMMIT_SHA=""
SCIVP_BASE_SHA=""
SCIVP_SCRIPT_PATH=""
SCIVP_SCRIPT_SHA256=""
SCIVP_SCOPE="host_acceptance_only"
SCIVP_SELF_FILE=""

SCIVP_START_MS=0
SCIVP_PASSED=0
SCIVP_FAILED=0
SCIVP_SKIPPED=0
SCIVP_BLOCKED=0
SCIVP_UNVERIFIED=0
SCIVP_MANDATORY_FAILED=0

SCIVP_CHECKS_JSON=""
SCIVP_UNVERIFIED_NOTES=""

SCIVP_OUT_DIR="${LATTICE_REPO_ROOT:-.}/.lattice"
SCIVP_LOG_FILE=""
SCIVP_JSON_FILE=""

# Color setup (auto-disabled when piped, --json, or NO_COLOR=1)
SCIVP_C_RESET=""
SCIVP_C_BOLD=""
SCIVP_C_DIM=""
SCIVP_C_GREEN=""
SCIVP_C_RED=""
SCIVP_C_YELLOW=""
SCIVP_C_CYAN=""

_scivp_init_colors() {
  if [[ "$SCIVP_JSON_ONLY" == false && -t 1 && -z "${NO_COLOR:-}" ]]; then
    SCIVP_C_RESET=$'\033[0m'
    SCIVP_C_BOLD=$'\033[1m'
    SCIVP_C_DIM=$'\033[2m'
    SCIVP_C_GREEN=$'\033[32m'
    SCIVP_C_RED=$'\033[31m'
    SCIVP_C_YELLOW=$'\033[33m'
    SCIVP_C_CYAN=$'\033[36m'
  fi
}

_scivp_now_ms() {
  if command -v perl >/dev/null 2>&1; then
    perl -MTime::HiRes=time -e 'printf "%.0f\n", time * 1000'
  else
    printf '%s000\n' "$(date +%s)"
  fi
}

_scivp_fmt_secs() {
  local ms="$1"
  awk -v m="$ms" 'BEGIN { printf "%.2fs", m / 1000.0 }'
}

_scivp_sha256_file() {
  local f="$1"
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$f" | awk '{print $1}'
  elif command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$f" | awk '{print $1}'
  else
    echo "unavailable"
  fi
}

_scivp_redact() {
  sed -E \
    -e 's/gh[pousr]_[A-Za-z0-9_]{16,}/[REDACTED_GH_TOKEN]/g' \
    -e 's/github_pat_[A-Za-z0-9_]{16,}/[REDACTED_GH_PAT]/g' \
    -e 's/sk-[A-Za-z0-9_-]{16,}/[REDACTED_API_KEY]/g' \
    -e 's/(Authorization:[[:space:]]*Bearer[[:space:]]+)[A-Za-z0-9._-]+/\1[REDACTED_TOKEN]/g'
}

_scivp_json_escape() {
  local s="$1"
  s="${s//\\/\\\\}"
  s="${s//\"/\\\"}"
  s="${s//$'\t'/\\t}"
  s="${s//$'\r'/\\r}"
  s="${s//$'\n'/\\n}"
  printf '%s' "$s"
}

_scivp_append_check() {
  local id="$1"
  local mandatory="$2"
  local executed="$3"
  local status="$4"
  local exit_code="$5"
  local duration_ms="$6"
  local detail="$7"

  local esc_id esc_detail
  esc_id="$(_scivp_json_escape "$id")"
  esc_detail="$(_scivp_json_escape "$(printf '%s' "$detail" | _scivp_redact)")"

  local entry
  entry="$(printf '    { "id": "%s", "mandatory": %s, "executed": %s, "status": "%s", "exit_code": %s, "duration_ms": %s, "detail": "%s" }' \
    "$esc_id" "$mandatory" "$executed" "$status" "$exit_code" "$duration_ms" "$esc_detail")"

  if [[ -z "$SCIVP_CHECKS_JSON" ]]; then
    SCIVP_CHECKS_JSON="$entry"
  else
    SCIVP_CHECKS_JSON="${SCIVP_CHECKS_JSON},"$'\n'"${entry}"
  fi
}

scivp_parse_args() {
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --stream|-v) SCIVP_STREAM=true; shift ;;
      --json)      SCIVP_JSON_ONLY=true; shift ;;
      --no-copy)   SCIVP_NO_COPY=true; shift ;;
      --dry-run)   SCIVP_DRY_RUN=true; shift ;;
      *)           shift ;;
    esac
  done
  _scivp_init_colors
}

scivp_header() {
  SCIVP_REPO="${1:-unknown}"
  SCIVP_BRANCH="${2:-detached}"
  SCIVP_COMMIT_SHA="${3:-unknown}"
  SCIVP_BASE_SHA="${4:-none}"
  SCIVP_SCRIPT_PATH="${5:-$0}"
  SCIVP_SCRIPT_SHA256="${6:-}"
  SCIVP_SCOPE="${7:-host_acceptance_only}"
  SCIVP_SELF_FILE="${8:-$0}"

  if [[ -z "$SCIVP_SCRIPT_SHA256" && -f "$SCIVP_SELF_FILE" ]]; then
    SCIVP_SCRIPT_SHA256="$(_scivp_sha256_file "$SCIVP_SELF_FILE")"
  fi

  SCIVP_START_MS="$(_scivp_now_ms)"
  mkdir -p "$SCIVP_OUT_DIR"
  SCIVP_LOG_FILE="${SCIVP_OUT_DIR}/last-host-verify.log"
  SCIVP_JSON_FILE="${SCIVP_OUT_DIR}/last-host-verify.json"

  local os_name arch_name bun_ver
  os_name="$(uname -s)"
  arch_name="$(uname -m)"
  bun_ver="$(bun --version 2>/dev/null || echo 'missing')"

  {
    echo "=== LATTICE HOST VERIFY TRANSCRIPT ==="
    echo "Timestamp : $(date -u +"%Y-%m-%dT%H:%M:%SZ")"
    echo "Repo      : ${SCIVP_REPO} (branch: ${SCIVP_BRANCH})"
    echo "Commit    : ${SCIVP_COMMIT_SHA}"
    echo "Base      : ${SCIVP_BASE_SHA}"
    echo "Script    : ${SCIVP_SCRIPT_PATH}"
    echo "SHA-256   : ${SCIVP_SCRIPT_SHA256}"
    echo "Host      : ${os_name} ${arch_name} | bun ${bun_ver} | scope: ${SCIVP_SCOPE}"
    echo ""
  } > "$SCIVP_LOG_FILE"

  if [[ "$SCIVP_JSON_ONLY" == false ]]; then
    printf '%s╭─ LATTICE HOST VERIFY ───────────────────────────────────────────────────────╮%s\n' "$SCIVP_C_CYAN" "$SCIVP_C_RESET"
    printf '│  %sRepo%s      %s  (branch: %s)\n' "$SCIVP_C_DIM" "$SCIVP_C_RESET" "$SCIVP_REPO" "$SCIVP_BRANCH"
    printf '│  %sCommit%s    %s\n' "$SCIVP_C_DIM" "$SCIVP_C_RESET" "$SCIVP_COMMIT_SHA"
    printf '│  %sBase%s      %s\n' "$SCIVP_C_DIM" "$SCIVP_C_RESET" "$SCIVP_BASE_SHA"
    printf '│  %sScript%s    %s\n' "$SCIVP_C_DIM" "$SCIVP_C_RESET" "$SCIVP_SCRIPT_PATH"
    printf '│  %sSHA-256%s   %s\n' "$SCIVP_C_DIM" "$SCIVP_C_RESET" "$SCIVP_SCRIPT_SHA256"
    printf '│  %sHost%s      %s %s  ·  bun %s  ·  scope: %s\n' "$SCIVP_C_DIM" "$SCIVP_C_RESET" "$os_name" "$arch_name" "$bun_ver" "$SCIVP_SCOPE"
    printf '%s╰─────────────────────────────────────────────────────────────────────────────╯%s\n' "$SCIVP_C_CYAN" "$SCIVP_C_RESET"
  fi
}

scivp_phase() {
  local title="$1"
  echo "--- ${title} ---" >> "$SCIVP_LOG_FILE"
  if [[ "$SCIVP_JSON_ONLY" == false ]]; then
    printf '\n  %s%s%s\n' "$SCIVP_C_BOLD" "$title" "$SCIVP_C_RESET"
  fi
}

scivp_confirm() {
  local will_do="$1"
  local will_not_do="$2"
  local planned="$3"

  if [[ "$SCIVP_DRY_RUN" == true ]]; then
    scivp_skip optional "consent" "dry-run mode (no mutating steps executed)"
    return 0
  fi

  if [[ "${LATTICE_HOST_VERIFY_TRUSTED:-0}" == "1" ]]; then
    SCIVP_PASSED=$((SCIVP_PASSED + 1))
    _scivp_append_check "consent" "true" "true" "passed" "0" "0" "pre-approved via trusted lattice host-verify launcher"
    if [[ "$SCIVP_JSON_ONLY" == false ]]; then
      printf '   %s✓%s  %-26s %-9s exit %-3s %6s  %s\n' \
        "$SCIVP_C_GREEN" "$SCIVP_C_RESET" "consent" "mandatory" "0" "0.00s" "pre-approved via trusted launcher"
    fi
    return 0
  fi

  if [[ "$SCIVP_JSON_ONLY" == false ]]; then
    printf '\n%s╭─ OWNER CONSENT REQUIRED ────────────────────────────────────────────────────╮%s\n' "$SCIVP_C_YELLOW" "$SCIVP_C_RESET"
    printf '│  %sWill do:%s      %s\n' "$SCIVP_C_BOLD" "$SCIVP_C_RESET" "$will_do"
    printf '│  %sWill NOT do:%s  %s\n' "$SCIVP_C_BOLD" "$SCIVP_C_RESET" "$will_not_do"
    printf '│  %sPlanned:%s      %s\n' "$SCIVP_C_BOLD" "$SCIVP_C_RESET" "$planned"
    printf '%s╰─────────────────────────────────────────────────────────────────────────────╯%s\n' "$SCIVP_C_YELLOW" "$SCIVP_C_RESET"
  fi

  if [[ ! -r /dev/tty ]]; then
    scivp_block mandatory "consent" "interactive TTY required for owner consent"
    scivp_finish
    exit 1
  fi

  local choice=""
  while true; do
    printf '  Action? [y] Run  [v] View full script  [N] Abort › ' >/dev/tty
    IFS= read -r choice </dev/tty || choice="n"
    case "$choice" in
      y|Y)
        SCIVP_PASSED=$((SCIVP_PASSED + 1))
        _scivp_append_check "consent" "true" "true" "passed" "0" "0" "owner approved interactively"
        if [[ "$SCIVP_JSON_ONLY" == false ]]; then
          printf '   %s✓%s  %-26s %-9s exit %-3s %6s  %s\n' \
            "$SCIVP_C_GREEN" "$SCIVP_C_RESET" "consent" "mandatory" "0" "0.00s" "owner approved"
        fi
        return 0
        ;;
      v|V)
        if [[ -f "$SCIVP_SELF_FILE" ]]; then
          printf '\n── Full Script (%s) ──\n' "$SCIVP_SCRIPT_PATH" >/dev/tty
          nl -ba "$SCIVP_SELF_FILE" >/dev/tty
          printf '── End Script ──\n\n' >/dev/tty
        else
          printf '  (Script source file not readable at %s)\n' "$SCIVP_SELF_FILE" >/dev/tty
        fi
        ;;
      *)
        scivp_block mandatory "consent" "owner declined execution"
        scivp_finish
        exit 1
        ;;
    esac
  done
}

scivp_step() {
  local tier="$1"
  local id="$2"
  local detail="$3"
  shift 3

  local mandatory="true"
  [[ "$tier" == "optional" ]] && mandatory="false"

  if [[ "$SCIVP_DRY_RUN" == true ]]; then
    scivp_skip "$tier" "$id" "dry-run: $*"
    return 0
  fi

  local tmp_out t0 t1 elapsed_ms elapsed_str rc=0
  tmp_out="$(mktemp)"
  t0="$(_scivp_now_ms)"

  {
    echo "[STEP] ${id} (${tier})"
    echo "[CMD]  $*"
  } >> "$SCIVP_LOG_FILE"

  if [[ "$SCIVP_STREAM" == true && "$SCIVP_JSON_ONLY" == false ]]; then
    printf '   %s…%s  %-26s %-9s %s\n' "$SCIVP_C_DIM" "$SCIVP_C_RESET" "$id" "$tier" "$detail"
    set +e
    "$@" 2>&1 | tee "$tmp_out"
    rc="${PIPESTATUS[0]}"
    set -e
  else
    set +e
    "$@" >"$tmp_out" 2>&1
    rc=$?
    set -e
  fi

  t1="$(_scivp_now_ms)"
  elapsed_ms=$((t1 - t0))
  [[ "$elapsed_ms" -lt 0 ]] && elapsed_ms=0
  elapsed_str="$(_scivp_fmt_secs "$elapsed_ms")"

  _scivp_redact < "$tmp_out" >> "$SCIVP_LOG_FILE"
  echo "[EXIT] ${rc} (${elapsed_str})" >> "$SCIVP_LOG_FILE"
  echo "" >> "$SCIVP_LOG_FILE"

  if [[ "$rc" -eq 0 ]]; then
    SCIVP_PASSED=$((SCIVP_PASSED + 1))
    _scivp_append_check "$id" "$mandatory" "true" "passed" "0" "$elapsed_ms" "$detail"
    if [[ "$SCIVP_JSON_ONLY" == false ]]; then
      printf '   %s✓%s  %-26s %-9s exit %-3s %6s  %s\n' \
        "$SCIVP_C_GREEN" "$SCIVP_C_RESET" "$id" "$tier" "0" "$elapsed_str" "$detail"
    fi
  else
    SCIVP_FAILED=$((SCIVP_FAILED + 1))
    [[ "$mandatory" == "true" ]] && SCIVP_MANDATORY_FAILED=$((SCIVP_MANDATORY_FAILED + 1))
    _scivp_append_check "$id" "$mandatory" "true" "failed" "$rc" "$elapsed_ms" "$detail"
    if [[ "$SCIVP_JSON_ONLY" == false ]]; then
      printf '   %s✗%s  %-26s %-9s exit %-3s %6s  %s\n' \
        "$SCIVP_C_RED" "$SCIVP_C_RESET" "$id" "$tier" "$rc" "$elapsed_str" "$detail"
      printf '     %s┌─ FAILURE OUTPUT (%s) ───────────────────────────────────────────%s\n' "$SCIVP_C_RED" "$id" "$SCIVP_C_RESET"
      printf '     │ cmd: %s\n' "$*"
      _scivp_redact < "$tmp_out" | sed 's/^/     │ /'
      printf '     %s└─────────────────────────────────────────────────────────────────%s\n' "$SCIVP_C_RED" "$SCIVP_C_RESET"
    fi
  fi

  rm -f "$tmp_out"
  return 0
}

scivp_skip() {
  local tier="$1"
  local id="$2"
  local reason="$3"
  local mandatory="true"
  [[ "$tier" == "optional" ]] && mandatory="false"

  SCIVP_SKIPPED=$((SCIVP_SKIPPED + 1))
  _scivp_append_check "$id" "$mandatory" "false" "skipped" "null" "0" "$reason"
  echo "[SKIP] ${id}: ${reason}" >> "$SCIVP_LOG_FILE"
  if [[ "$SCIVP_JSON_ONLY" == false ]]; then
    printf '   %s⊘%s  %-26s %-9s %-8s %6s  %s\n' \
      "$SCIVP_C_DIM" "$SCIVP_C_RESET" "$id" "$tier" "skipped" "-" "$reason"
  fi
}

scivp_block() {
  local tier="$1"
  local id="$2"
  local reason="$3"
  local mandatory="true"
  [[ "$tier" == "optional" ]] && mandatory="false"

  SCIVP_BLOCKED=$((SCIVP_BLOCKED + 1))
  [[ "$mandatory" == "true" ]] && SCIVP_MANDATORY_FAILED=$((SCIVP_MANDATORY_FAILED + 1))
  _scivp_append_check "$id" "$mandatory" "false" "blocked" "null" "0" "$reason"
  echo "[BLOCK] ${id}: ${reason}" >> "$SCIVP_LOG_FILE"
  if [[ "$SCIVP_JSON_ONLY" == false ]]; then
    printf '   %s⚠%s  %-26s %-9s %-8s %6s  %s\n' \
      "$SCIVP_C_YELLOW" "$SCIVP_C_RESET" "$id" "$tier" "blocked" "-" "$reason"
  fi
}

scivp_unverified() {
  local id="$1"
  local reason="$2"
  SCIVP_UNVERIFIED=$((SCIVP_UNVERIFIED + 1))
  _scivp_append_check "$id" "false" "false" "unverified" "null" "0" "$reason"
  echo "[UNVERIFIED] ${id}: ${reason}" >> "$SCIVP_LOG_FILE"
  if [[ -z "$SCIVP_UNVERIFIED_NOTES" ]]; then
    SCIVP_UNVERIFIED_NOTES="${id}: ${reason}"
  else
    SCIVP_UNVERIFIED_NOTES="${SCIVP_UNVERIFIED_NOTES}; ${id}: ${reason}"
  fi
  if [[ "$SCIVP_JSON_ONLY" == false ]]; then
    printf '   %s?%s  %-26s %-18s %6s  %s\n' \
      "$SCIVP_C_CYAN" "$SCIVP_C_RESET" "$id" "unverified" "-" "$reason"
  fi
}

scivp_finish() {
  local end_ms total_ms total_str verdict="passed"
  end_ms="$(_scivp_now_ms)"
  total_ms=$((end_ms - SCIVP_START_MS))
  [[ "$total_ms" -lt 0 ]] && total_ms=0
  total_str="$(_scivp_fmt_secs "$total_ms")"

  if [[ "$SCIVP_MANDATORY_FAILED" -gt 0 || "$SCIVP_FAILED" -gt 0 ]]; then
    verdict="failed"
  elif [[ "$SCIVP_DRY_RUN" == true ]]; then
    verdict="dry_run"
  fi

  local os_name arch_name bun_ver executed_count
  os_name="$(uname -s)"
  arch_name="$(uname -m)"
  bun_ver="$(bun --version 2>/dev/null || echo 'missing')"
  executed_count=$((SCIVP_PASSED + SCIVP_FAILED))

  local payload
  payload="$(cat <<EOF
{
  "schema_version": "1.0",
  "scope": "$(_scivp_json_escape "$SCIVP_SCOPE")",
  "repo": "$(_scivp_json_escape "$SCIVP_REPO")",
  "branch": "$(_scivp_json_escape "$SCIVP_BRANCH")",
  "commit_sha": "$(_scivp_json_escape "$SCIVP_COMMIT_SHA")",
  "base_sha": "$(_scivp_json_escape "$SCIVP_BASE_SHA")",
  "script": "$(_scivp_json_escape "$SCIVP_SCRIPT_PATH")",
  "script_sha256": "$(_scivp_json_escape "$SCIVP_SCRIPT_SHA256")",
  "host": { "os": "$(_scivp_json_escape "$os_name")", "arch": "$(_scivp_json_escape "$arch_name")", "bun": "$(_scivp_json_escape "$bun_ver")" },
  "status": "${verdict}",
  "duration_ms": ${total_ms},
  "counts": { "executed": ${executed_count}, "passed": ${SCIVP_PASSED}, "failed": ${SCIVP_FAILED}, "skipped": ${SCIVP_SKIPPED}, "blocked": ${SCIVP_BLOCKED}, "unverified": ${SCIVP_UNVERIFIED} },
  "note": "$(_scivp_json_escape "${SCIVP_UNVERIFIED_NOTES:-All scoped checks executed.}")",
  "checks": [
${SCIVP_CHECKS_JSON}
  ]
}
EOF
)"

  printf '%s\n' "$payload" > "$SCIVP_JSON_FILE"

  local copied_msg="clipboard skipped"
  if [[ "$SCIVP_NO_COPY" == false && "$SCIVP_JSON_ONLY" == false ]]; then
    if command -v pbcopy >/dev/null 2>&1; then
      printf '%s\n' "$payload" | pbcopy && copied_msg="Copied to clipboard (Cmd+V to paste)"
    elif command -v wl-copy >/dev/null 2>&1; then
      printf '%s\n' "$payload" | wl-copy && copied_msg="Copied to clipboard (wl-copy)"
    elif command -v xclip >/dev/null 2>&1; then
      printf '%s\n' "$payload" | xclip -selection clipboard && copied_msg="Copied to clipboard (xclip)"
    else
      copied_msg="no clipboard tool found"
    fi
  fi

  if [[ "$SCIVP_JSON_ONLY" == true ]]; then
    printf '%s\n' "$payload"
  else
    local badge_color="$SCIVP_C_GREEN"
    local verdict_upper="PASSED"
    if [[ "$verdict" == "failed" ]]; then
      badge_color="$SCIVP_C_RED"
      verdict_upper="FAILED"
    elif [[ "$verdict" == "dry_run" ]]; then
      badge_color="$SCIVP_C_YELLOW"
      verdict_upper="DRY_RUN"
    fi

    printf '\n═══════════════════════════════════════════════════════════════════════════════\n'
    printf '  VERDICT   %s%s%-8s%s  %d passed · %d failed · %d skipped · %d blocked · %d unverified\n' \
      "$SCIVP_C_BOLD" "$badge_color" "$verdict_upper" "$SCIVP_C_RESET" \
      "$SCIVP_PASSED" "$SCIVP_FAILED" "$SCIVP_SKIPPED" "$SCIVP_BLOCKED" "$SCIVP_UNVERIFIED"
    printf '  TIME      %-8s  ·  Full transcript: %s\n' "$total_str" "$SCIVP_LOG_FILE"
    printf '  EVIDENCE  Saved to %s  ·  %s\n' "$SCIVP_JSON_FILE" "$copied_msg"
    printf '═══════════════════════════════════════════════════════════════════════════════\n\n'
    printf '%s── Sanitized Evidence Payload ────────────────────────────────────────────────%s\n' "$SCIVP_C_DIM" "$SCIVP_C_RESET"
    printf '%s\n' "$payload"
  fi

  if [[ "$verdict" == "failed" ]]; then
    return 1
  fi
  return 0
}
