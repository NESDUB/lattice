#!/usr/bin/env bash
# Trusted owner-host orchestration; never executes target repository code.
set -euo pipefail
umask 077
if [[ $# != 9 ]]; then
  echo "usage: owner-admit-pr.sh ROOT OWNER/REPO PR BASE_REF HEAD_REF BASE_SHA HEAD_SHA RUN_ID PURPOSE" >&2
  exit 2
fi
root=$1 repo=$2 pr=$3 base_ref=$4 head_ref=$5 base=$6 head=$7 run=$8 purpose=$9
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
[[ -t 0 && -t 2 ]] || { echo "Interactive owner terminal required." >&2; exit 1; }
for cmd in git gh bun ssh-keygen unzip; do
  command -v "$cmd" >/dev/null || { echo "Missing prerequisite: $cmd" >&2; exit 1; }
done
[[ "$repo" =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ && "$pr" =~ ^[1-9][0-9]*$ && "$run" =~ ^[1-9][0-9]*$ &&
   "$base" =~ ^[0-9a-f]{40}$ && "$head" =~ ^[0-9a-f]{40}$ ]] || { echo "Invalid pinned scope" >&2; exit 1; }
git check-ref-format "refs/heads/$base_ref"
git check-ref-format "refs/heads/$head_ref"
root="$(cd "$root" && pwd -P)"
[[ "$(git -C "$root" rev-parse --show-toplevel)" == "$root" ]] || { echo "Root must be target Git repository" >&2; exit 1; }
origin="$(git -C "$root" remote get-url origin)"
case "$origin" in
  "https://github.com/$repo"|"https://github.com/$repo.git"|"git@github.com:$repo"|"git@github.com:$repo.git"|"ssh://git@github.com/$repo.git") ;;
  *) echo "Origin does not match pinned GitHub repository" >&2; exit 1;;
esac
gh auth status --hostname github.com >/dev/null 2>&1 || { echo "Authenticate GitHub CLI first" >&2; exit 1; }
echo "Fetching target refs; no checkout, local branch movement or merge."
git -C "$root" fetch --no-tags origin "refs/heads/$base_ref" "refs/heads/$head_ref" "refs/pull/$pr/merge"
args=(--root "$root" --repo "$repo" --pr "$pr" --base-ref "$base_ref" --head-ref "$head_ref" --base "$base" --head "$head" --purpose "$purpose")
bun "$here/owner-admission.ts" inspect "${args[@]}"
echo "Review the full exact diff below (q exits pager if used)."
git -C "$root" diff --no-ext-diff --no-textconv --no-renames "$base" "$head" --
vault="$HOME/.config/lattice/owner-admission"
mkdir -p "$vault"
[[ ! -L "$vault" && "$(cd "$vault" && pwd -P)" == "$vault" ]] || { echo "Unexpected owner vault path" >&2; exit 1; }
chmod 700 "$vault"
key="$vault/owner_ed25519"
trust="$vault/allowed_signers"
if [[ ! -e "$key" ]]; then
  [[ ! -e "$key.pub" && ! -e "$trust" ]] || { echo "Incomplete existing key setup; inspect manually" >&2; exit 1; }
  echo "Create a dedicated owner signing key. Choose a nonempty passphrase; never share it."
  ssh-keygen -t ed25519 -C lattice-owner-admission -f "$key"
fi
for file in "$key" "$key.pub"; do
  [[ -f "$file" && ! -L "$file" && -O "$file" ]] || { echo "Unsafe or missing owner key file" >&2; exit 1; }
done
chmod 600 "$key"
# Do not accept an unencrypted software private key or use a shared SSH agent.
unset SSH_AUTH_SOCK
if ssh-keygen -y -P "" -f "$key" >/dev/null 2>&1; then
  echo "Signing key has no passphrase. Protect it with ssh-keygen -p before continuing." >&2
  exit 1
fi
if [[ ! -e "$trust" ]]; then
  [[ ! -L "$trust" ]] || { echo "Unexpected trust symlink" >&2; exit 1; }
  (set -o noclobber; printf 'lattice-owner %s\n' "$(cat "$key.pub")" > "$trust")
fi
[[ -f "$trust" && ! -L "$trust" && -O "$trust" ]] || { echo "Unsafe trust anchor" >&2; exit 1; }
chmod 600 "$trust"
[[ "$(cat "$trust")" == "lattice-owner $(cat "$key.pub")" ]] || { echo "Trust anchor differs from dedicated owner key" >&2; exit 1; }
ssh-keygen -lf "$key.pub"
owner="${repo%%/*}"
name="${repo#*/}"
packet="$vault/$owner-$name-pr-$pr-$head.json"
if [[ ! -e "$packet" ]]; then
  bun "$here/owner-admission.ts" sign "${args[@]}" --key "$key" --output "$packet"
fi
[[ -f "$packet" && ! -L "$packet" && -O "$packet" ]] || { echo "Unsafe admission packet" >&2; exit 1; }
bun "$here/owner-admission-ci.ts" --root "$root" --packet "$packet" --trust "$trust" --run "$run"
echo "Owner packet retained privately: $packet" >&2
echo "No merge, push, candidate code execution or changes to required CI checks performed." >&2
