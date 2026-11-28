#!/usr/bin/env bash
# Owner-locked SCIVP terminal helper; Bash 3.2+ and standard host utilities.
scivp_safe() { case "$1" in (''|*[!a-zA-Z0-9._-]*) printf unknown;; (*) printf '%s' "$1";; esac; }
scivp_quote() {
  local s="$1" j ch out='"' LC_ALL=C
  for ((j=0;j<${#s};j++)); do
    ch=${s:j:1}
    case "$ch" in
      '"') out="$out\\\"";; \\) out="$out\\\\";;
      $'\n') out="$out\\n";; $'\r') out="$out\\r";; $'\t') out="$out\\t";;
      [[:cntrl:]]) printf -v ch '\\u%04x' "'$ch"; out="$out$ch";;
      *) out="$out$ch";;
    esac
  done
  printf '%s"' "$out"
}
scivp_clock() {
  if [[ -n "${EPOCHREALTIME:-}" ]]; then printf '%s' "${EPOCHREALTIME/./}"; return; fi
  if command -v perl >/dev/null 2>&1; then
    perl -MTime::HiRes=time -e 'printf "%.0f", time()*1000000' 2>/dev/null && return
  fi
  printf '%s000000' "$(date +%s)"
}
scivp_elapsed() {
  local delta=$(( $1-$2 ))
  ((delta>=0)) || delta=0
  printf '%d.%03d' "$((delta/1000000))" "$((delta/1000%1000))"
}
scivp_init() {
  SCIVP_ROOT=$1; SCIVP_VIEW=$2; shift 2
  SCIVP_STREAM=0; SCIVP_JSON=0; SCIVP_COPY=1; SCIVP_DRY=0
  while (($#)); do
    case "$1" in --stream|-v) SCIVP_STREAM=1;; --json) SCIVP_JSON=1;;
      --no-copy) SCIVP_COPY=0;; --dry-run) SCIVP_DRY=1;; *) printf 'Unknown SCIVP flag: %s\n' "$1" >&2; return 2;; esac
    shift
  done
  SCIVP_COLOR=0
  [[ -t 1 && -z "${NO_COLOR:-}" && "${TERM:-}" != dumb ]] && SCIVP_COLOR=1
  SCIVP_TMP=$(mktemp -d "${TMPDIR:-/tmp}/scivp-ui.XXXXXXXX") || return 1
  SCIVP_LOG="$SCIVP_TMP/transcript"; : >"$SCIVP_LOG" || return 1
  SCIVP_STARTED=$(scivp_clock)
  SCIVP_IDS=(); SCIVP_REQUIRED=(); SCIVP_DETAILS=(); SCIVP_PHASES=(); SCIVP_STATES=(); SCIVP_EXEC=(); SCIVP_CODES=(); SCIVP_TIMES=(); SCIVP_CURRENT_PHASE=
  SCIVP_OS=$(scivp_safe "$(uname -s 2>/dev/null)")
  SCIVP_ARCH=$(scivp_safe "$(uname -m 2>/dev/null)")
  SCIVP_BUN=$(scivp_safe "$(bun --version 2>/dev/null)")
  return 0
}
scivp_print() { ((SCIVP_JSON)) || printf '%s\n' "$*" >&2; }
scivp_header() {
  SCIVP_REPO=$1; SCIVP_BRANCH=$2; SCIVP_SHA=$3; SCIVP_BASE=$4; SCIVP_SCRIPT=$5; SCIVP_HASH=$6
  [[ "$3" =~ ^[0-9a-f]{40}$ && "$4" =~ ^[0-9a-f]{40}$ && "$6" =~ ^[0-9a-f]{64}$ ]] || return 2
  scivp_print '╭─ LATTICE HOST VERIFY ─────────────────────────────────────────────────────────╮'
  if ((!SCIVP_JSON)); then
    printf '│  %-9s %-66s │\n' Repo "$1" Branch "$2" Commit "$3" Base "$4" Script "$5" SHA-256 "$6" Host "$SCIVP_OS $SCIVP_ARCH · bun $SCIVP_BUN" Scope host_acceptance_only >&2
  fi
  scivp_print '╰───────────────────────────────────────────────────────────────────────────────╯'
  printf 'repo=%s branch=%s commit=%s base=%s script=%s sha256=%s host=%s/%s bun=%s\n' "$1" "$2" "$3" "$4" "$5" "$6" "$SCIVP_OS" "$SCIVP_ARCH" "$SCIVP_BUN" >>"$SCIVP_LOG"
}
scivp_plan() {
  local phase=$1 requirement=$2 id=$3 detail=$4 x
  [[ "$requirement" == mandatory || "$requirement" == optional ]] || return 2
  [[ "$id" =~ ^[a-zA-Z0-9_-]+$ ]] || return 2
  for x in "${SCIVP_IDS[@]}"; do [[ "$x" != "$id" ]] || return 2; done
  SCIVP_IDS+=("$id"); SCIVP_REQUIRED+=("$requirement"); SCIVP_DETAILS+=("$detail"); SCIVP_PHASES+=("$phase")
  SCIVP_STATES+=(unverified); SCIVP_EXEC+=(false); SCIVP_CODES+=(null); SCIVP_TIMES+=(null)
}
scivp_index() {
  local j
  for ((j=0;j<${#SCIVP_IDS[@]};j++)); do [[ "${SCIVP_IDS[j]}" != "$1" ]] || { printf '%s' "$j"; return; }; done
  return 2
}
scivp_phase() {
  [[ "$SCIVP_CURRENT_PHASE" != "$1" ]] || return 0
  SCIVP_CURRENT_PHASE=$1
  if ((!SCIVP_JSON)); then
    if ((SCIVP_COLOR)); then printf '\n\033[2m  %s\033[0m\n' "$1" >&2; else printf '\n  %s\n' "$1" >&2; fi
  fi
  printf '\n=== %s ===\n' "$1" >>"$SCIVP_LOG"
}
scivp_row() {
  local j=$1 state=${SCIVP_STATES[$1]} badge color code duration
  case "$state" in passed) badge='✓'; color=32;; failed) badge='✗'; color=31;; skipped) badge='⊘'; color=90;; blocked) badge='⚠'; color=33;; *) badge='?'; color=36;; esac
  code=${SCIVP_CODES[j]}; [[ "$code" != null ]] || code=-
  duration=${SCIVP_TIMES[j]}; [[ "$duration" == null ]] && duration=- || duration="${duration}s"
  scivp_phase "${SCIVP_PHASES[j]}"
  if ((!SCIVP_JSON)); then
    if ((SCIVP_COLOR)); then printf '   \033[%sm%s\033[0m' "$color" "$badge" >&2; else printf '   %s' "$badge" >&2; fi
    printf '  %-27s %-9s %-10s %8s  %s · %s\n' "${SCIVP_IDS[j]}" "${SCIVP_REQUIRED[j]}" "exit $code" "$duration" "$state" "${SCIVP_DETAILS[j]}" >&2
  fi
  printf '%s %s exit=%s duration=%s detail=%s\n' "${SCIVP_IDS[j]}" "$state" "$code" "$duration" "${SCIVP_DETAILS[j]}" >>"$SCIVP_LOG"
}
scivp_mark() {
  local j
  j=$(scivp_index "$1") || return 2
  SCIVP_STATES[j]=$2; SCIVP_EXEC[j]=$3; SCIVP_CODES[j]=$4; SCIVP_TIMES[j]=$5
  [[ $# -lt 6 ]] || SCIVP_DETAILS[j]=$6
  scivp_row "$j"
}
scivp_skip() { scivp_mark "$1" skipped false null null "$2"; }
scivp_block() { scivp_mark "$1" blocked false null null "$2"; }
scivp_unverified() { scivp_mark "$1" unverified false null null "$2"; }
scivp_run() { printf '+ '; printf '%q ' "$@"; printf '\n'; "$@"; }
scivp_step() {
  local requirement=$1 id=$2 detail=$3 j start end rc out fifo reader tee_rc=0
  shift 3
  j=$(scivp_index "$id") || return 2
  [[ "${SCIVP_REQUIRED[j]}" == "$requirement" && $# -gt 0 ]] || return 2
  SCIVP_DETAILS[j]=$detail
  scivp_phase "${SCIVP_PHASES[j]}"
  out="$SCIVP_TMP/step-$j"
  start=$(scivp_clock)
  if ((SCIVP_STREAM)); then
    fifo="$SCIVP_TMP/fifo-$j"; mkfifo "$fifo" || return 1
    tee "$out" <"$fifo" >&2 & reader=$!
    scivp_run "$@" >"$fifo" 2>&1; rc=$?
    wait "$reader" || tee_rc=$?
    rm -f -- "$fifo"
  else
    scivp_run "$@" >"$out" 2>&1; rc=$?
  fi
  end=$(scivp_clock)
  cat "$out" >>"$SCIVP_LOG" || tee_rc=1
  if ((tee_rc)); then
    scivp_mark "$id" failed true "$rc" "$(scivp_elapsed "$end" "$start")" "Transcript capture failed: $detail"
    return 1
  fi
  if ((rc==0)); then
    scivp_mark "$id" passed true 0 "$(scivp_elapsed "$end" "$start")"
  else
    scivp_mark "$id" failed true "$rc" "$(scivp_elapsed "$end" "$start")"
    if ((!SCIVP_JSON)); then printf '╭─ FAILURE: %s (complete command/output) ─\n' "$id" >&2; cat "$out" >&2; printf '╰─ END FAILURE ─\n' >&2; fi
  fi
  return "$rc"
}
scivp_confirm() {
  local id=$1 answer start end
  shift
  start=$(scivp_clock)
  printf '\n╭─ OWNER CONSENT REQUIRED ──────────────────────────────────────────────────────╮\n  Will do:     %s\n  Will NOT do: %s\n  Planned:     %s\n╰───────────────────────────────────────────────────────────────────────────────╯\n' "$1" "$2" "$3" >&2
  printf 'Consent scope: %s | exclusions: %s | planned: %s\n' "$1" "$2" "$3" >>"$SCIVP_LOG"
  while :; do
    printf '  Action? [y] Run  [v] View full script  [N] Abort › ' >&2
    if ! IFS= read -r answer; then scivp_block "$id" 'No owner input'; return 1; fi
    case "$answer" in
      y|Y|yes|YES) end=$(scivp_clock); scivp_mark "$id" passed true 0 "$(scivp_elapsed "$end" "$start")" 'Owner approved'; return 0;;
      v|V) printf '\n--- COMPLETE VERIFIED TASK SCRIPT ---\n' >&2; cat "$SCIVP_VIEW" >&2 || return 1;;
      ''|n|N|no|NO) end=$(scivp_clock); scivp_mark "$id" blocked true 1 "$(scivp_elapsed "$end" "$start")" 'Owner declined'; return 1;;
      *) printf 'Choose y, v, or N.\n' >&2;;
    esac
  done
}
scivp_evidence() {
  local overall=$1 elapsed=$2 j q
  printf '{\n  "schema_version": "1.0",\n  "scope": "host_acceptance_only",\n  "commit_sha": "%s",\n  "script_sha256": "%s",\n  "base_sha": "%s",\n' "$SCIVP_SHA" "$SCIVP_HASH" "$SCIVP_BASE"
  printf '  "host": {"os":"%s","arch":"%s","bun":"%s"},\n  "status": "%s",\n  "duration_seconds": %s,\n' "$SCIVP_OS" "$SCIVP_ARCH" "$SCIVP_BUN" "$overall" "$elapsed"
  printf '  "counts": {"executed":%s,"passed":%s,"failed":%s,"skipped":%s,"blocked":%s,"unverified":%s},\n' "$SCIVP_N_EXEC" "$SCIVP_N_PASS" "$SCIVP_N_FAIL" "$SCIVP_N_SKIP" "$SCIVP_N_BLOCK" "$SCIVP_N_UNKNOWN"
  printf '  "ci_acceptance": "unverified",\n  "note": "Local owner-authorized proof does not waive strict CI.",\n  "checks": [\n'
  for ((j=0;j<${#SCIVP_IDS[@]};j++)); do
    [[ "$j" == 0 ]] || printf ',\n'
    q=false; [[ "${SCIVP_REQUIRED[j]}" != mandatory ]] || q=true
    printf '    {"id":"%s","mandatory":%s,"executed":%s,"status":"%s","exit_code":%s,"duration_seconds":%s,"detail":' "${SCIVP_IDS[j]}" "$q" "${SCIVP_EXEC[j]}" "${SCIVP_STATES[j]}" "${SCIVP_CODES[j]}" "${SCIVP_TIMES[j]}"
    scivp_quote "${SCIVP_DETAILS[j]}"; printf '}'
  done
  printf '\n  ]\n}\n'
}
scivp_save() {
  local evidence=$1 dir="$SCIVP_ROOT/.lattice" name temp
  [[ ! -L "$dir" ]] || return 1
  mkdir -p -- "$dir" || return 1
  for name in last-host-verify.log last-host-verify.json; do
    [[ ! -L "$dir/$name" && ( ! -e "$dir/$name" || -f "$dir/$name" ) ]] || return 1
  done
  for name in last-host-verify.log last-host-verify.json; do
    temp=$(mktemp "$dir/.scivp.XXXXXXXX") || return 1
    if [[ "$name" == *.log ]]; then
      cat "$SCIVP_LOG" >"$temp" || { rm -f -- "$temp"; return 1; }
    else
      cat "$evidence" >"$temp" || { rm -f -- "$temp"; return 1; }
    fi
    chmod 600 "$temp" && mv -f -- "$temp" "$dir/$name" || { rm -f -- "$temp"; return 1; }
  done
}
scivp_finish() {
  local rc=${1:-0} j state overall=passed elapsed evidence="$SCIVP_TMP/evidence.json" saved=no copied=no
  SCIVP_N_EXEC=0; SCIVP_N_PASS=0; SCIVP_N_FAIL=0; SCIVP_N_SKIP=0; SCIVP_N_BLOCK=0; SCIVP_N_UNKNOWN=0
  for ((j=0;j<${#SCIVP_IDS[@]};j++)); do
    state=${SCIVP_STATES[j]}
    if [[ "$state" == unverified && "${SCIVP_REQUIRED[j]}" == mandatory ]]; then
      if ((!SCIVP_DRY)); then SCIVP_STATES[j]=blocked; state=blocked; fi
      scivp_row "$j"
    fi
    [[ "${SCIVP_EXEC[j]}" != true ]] || SCIVP_N_EXEC=$((SCIVP_N_EXEC+1))
    case "$state" in passed) SCIVP_N_PASS=$((SCIVP_N_PASS+1));; failed) SCIVP_N_FAIL=$((SCIVP_N_FAIL+1));; skipped) SCIVP_N_SKIP=$((SCIVP_N_SKIP+1));; blocked) SCIVP_N_BLOCK=$((SCIVP_N_BLOCK+1));; *) SCIVP_N_UNKNOWN=$((SCIVP_N_UNKNOWN+1));; esac
    [[ "${SCIVP_REQUIRED[j]}" != mandatory || "$state" == passed ]] || overall=failed
  done
  ((rc==0 && !SCIVP_DRY)) || overall=failed
  elapsed=$(scivp_elapsed "$(scivp_clock)" "$SCIVP_STARTED")
  scivp_evidence "$overall" "$elapsed" >"$evidence" || return 1
  if ((!SCIVP_DRY)); then
    if scivp_save "$evidence"; then saved=yes; else overall=failed; scivp_evidence "$overall" "$elapsed" >"$evidence"; printf 'WARNING: could not save private evidence/transcript.\n' >&2; fi
    if ((SCIVP_COPY)); then
      if command -v pbcopy >/dev/null 2>&1 && pbcopy <"$evidence" >/dev/null 2>&1; then copied=yes
      elif command -v wl-copy >/dev/null 2>&1 && wl-copy <"$evidence" >/dev/null 2>&1; then copied=yes
      elif command -v xclip >/dev/null 2>&1 && xclip -selection clipboard <"$evidence" >/dev/null 2>&1; then copied=yes
      else copied=unavailable; fi
    fi
  fi
  scivp_print '════════════════════════════════════════════════════════════════════════════════'
  scivp_print "  VERDICT  $overall · $SCIVP_N_PASS passed · $SCIVP_N_FAIL failed · $SCIVP_N_SKIP skipped · $SCIVP_N_BLOCK blocked · $SCIVP_N_UNKNOWN unverified"
  scivp_print "  TIME     ${elapsed}s · files saved: $saved · clipboard: $copied"
  if [[ "$saved" == yes ]]; then scivp_print '  LOG      .lattice/last-host-verify.log (private raw transcript; do not share)'; scivp_print '  EVIDENCE .lattice/last-host-verify.json'; fi
  scivp_print '════════════════════════════════════════════════════════════════════════════════'
  scivp_print '── Complete sanitized evidence payload ──'
  cat "$evidence" || overall=failed
  rm -rf -- "$SCIVP_TMP" || overall=failed
  [[ "$overall" == passed ]]
}
