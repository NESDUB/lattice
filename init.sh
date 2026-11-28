#!/usr/bin/env bash
# ==============================================================================
# Lattice One-Line Project Initializer
#
# Creates a new GitHub repository from the public NESDUB/lattice template,
# stamps project metadata (name, owner, layer_order), verifies the initial
# tree, pushes to main (activating the GitHub Proof Blackboard), and optionally
# applies the main Branch Ruleset on public repositories.
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/NESDUB/lattice/main/init.sh | bash -s -- <repo-name> [options]
#
# Options:
#   --public              Create a public repo (also enables Branch Ruleset)
#   --private             Create a private repo (default)
#   --name "<Name>"       Human display name (default: Title Case of <repo-name>)
#   --owner <handle>      GitHub handle (default: auto-detected via gh)
#   --layers <a,b,c>      Comma-separated layer order (default: schema,core,actions,ui)
#   --template <org/repo> Template repo to clone from (default: NESDUB/lattice)
#   -h, --help            Show this help message
# ==============================================================================

set -euo pipefail

# Default configuration values
TEMPLATE="NESDUB/lattice"
VISIBILITY="--private"
IS_PUBLIC=false
REPO_NAME=""
DISPLAY_NAME=""
OWNER=""
LAYERS="schema,core,actions,ui"

# ------------------------------------------------------------------------------
# Print CLI usage instructions
# ------------------------------------------------------------------------------
print_usage() {
  cat <<'EOF'
Usage:
  curl -fsSL https://raw.githubusercontent.com/NESDUB/lattice/main/init.sh | bash -s -- <repo-name> [options]

Options:
  --public              Create a public repository (also enables Branch Ruleset)
  --private             Create a private repository (default)
  --name "<Name>"       Display name for AGENTS.md & axioms.json (default: derived from repo-name)
  --owner <handle>      GitHub username/org (default: authenticated gh user)
  --layers <a,b,c>      Acyclic layer order (default: schema,core,actions,ui)
  --template <org/repo> Source template repository (default: NESDUB/lattice)
  -h, --help            Show this help
EOF
}

# ------------------------------------------------------------------------------
# Parse positional and flag arguments
# ------------------------------------------------------------------------------
while [[ $# -gt 0 ]]; do
  case "$1" in
    -h|--help)
      print_usage
      exit 0
      ;;
    --public)
      VISIBILITY="--public"
      IS_PUBLIC=true
      shift
      ;;
    --private)
      VISIBILITY="--private"
      IS_PUBLIC=false
      shift
      ;;
    --name)
      [[ $# -ge 2 ]] || { echo "Error: --name requires a value." >&2; exit 1; }
      DISPLAY_NAME="$2"
      shift 2
      ;;
    --owner)
      [[ $# -ge 2 ]] || { echo "Error: --owner requires a value." >&2; exit 1; }
      OWNER="${2#@}"
      shift 2
      ;;
    --layers)
      [[ $# -ge 2 ]] || { echo "Error: --layers requires a value." >&2; exit 1; }
      LAYERS="$2"
      shift 2
      ;;
    --template)
      [[ $# -ge 2 ]] || { echo "Error: --template requires a value." >&2; exit 1; }
      TEMPLATE="$2"
      shift 2
      ;;
    -*)
      echo "Error: Unknown option '$1'." >&2
      print_usage >&2
      exit 1
      ;;
    *)
      if [[ -z "$REPO_NAME" ]]; then
        REPO_NAME="$1"
      else
        echo "Error: Unexpected argument '$1'." >&2
        print_usage >&2
        exit 1
      fi
      shift
      ;;
  esac
done

# ------------------------------------------------------------------------------
# Validate repository name and required local tooling
# ------------------------------------------------------------------------------
if [[ -z "$REPO_NAME" ]]; then
  echo "Error: Missing required <repo-name>." >&2
  print_usage >&2
  exit 1
fi

if [[ ! "$REPO_NAME" =~ ^[a-zA-Z0-9._-]+$ ]]; then
  echo "Error: Invalid repo name '$REPO_NAME'. Use letters, numbers, '.', '_', or '-'." >&2
  exit 1
fi

for tool in gh bun git; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "Error: Required tool '$tool' is not installed or not in PATH." >&2
    exit 1
  fi
done

if ! gh auth status >/dev/null 2>&1; then
  echo "Error: GitHub CLI is not authenticated. Run 'gh auth login' first." >&2
  exit 1
fi

if [[ -e "$REPO_NAME" ]]; then
  echo "Error: Target directory './$REPO_NAME' already exists." >&2
  exit 1
fi

# ------------------------------------------------------------------------------
# Resolve default GitHub owner and human-readable project display name
# ------------------------------------------------------------------------------
if [[ -z "$OWNER" ]]; then
  OWNER="$(gh api user -q .login)"
fi

if [[ -z "$DISPLAY_NAME" ]]; then
  DISPLAY_NAME="$(printf '%s' "$REPO_NAME" | tr '_-' ' ' | awk '{for(i=1;i<=NF;i++) $i=toupper(substr($i,1,1)) substr($i,2)}1')"
fi

FULL_REPO="${OWNER}/${REPO_NAME}"

echo "==> Creating ${FULL_REPO} from ${TEMPLATE} (${VISIBILITY#--})..."
gh repo create "$FULL_REPO" --template "$TEMPLATE" "$VISIBILITY" --clone

cd "$REPO_NAME"

# ------------------------------------------------------------------------------
# Wait for GitHub's async template copy if the initial clone arrived empty
# ------------------------------------------------------------------------------
if [[ ! -f "scripts/lattice.ts" ]]; then
  echo "==> Waiting for template files to finish populating on GitHub..."
  for _ in 1 2 3 4 5 6; do
    sleep 2
    if git fetch origin main >/dev/null 2>&1; then
      git checkout -B main origin/main >/dev/null 2>&1 || true
    fi
    [[ -f "scripts/lattice.ts" ]] && break
  done
fi

if [[ ! -f "scripts/lattice.ts" ]]; then
  echo "Error: Template files did not appear in ./$REPO_NAME. Run 'git pull' inside the folder and retry." >&2
  exit 1
fi

# Remove template-only bootstrap script from the newly created project
rm -f init.sh

# ------------------------------------------------------------------------------
# Stamp project metadata, recompile active-rules.json, and verify baseline
# ------------------------------------------------------------------------------
echo "==> Stamping Lattice metadata (${DISPLAY_NAME} | @${OWNER} | ${LAYERS})..."
bun run scripts/lattice.ts init \
  --name "$DISPLAY_NAME" \
  --owner "$OWNER" \
  --layers "$LAYERS"

echo "==> Committing & pushing initial Lattice baseline to main..."
git add -A
if ! git diff --cached --quiet; then
  git commit -m "chore: initialize ${DISPLAY_NAME} with Lattice"
  git push -u origin main
fi

# ------------------------------------------------------------------------------
# Automatically enable the main Branch Ruleset on public repositories
# ------------------------------------------------------------------------------
if [[ "$IS_PUBLIC" == true ]]; then
  echo "==> Applying Lattice Main Trust Wall ruleset (public repo)..."
  if gh api --method POST "repos/${FULL_REPO}/rulesets" --input - >/dev/null 2>&1 <<'EOF'
{
  "name": "Lattice Main Trust Wall",
  "target": "branch",
  "enforcement": "active",
  "bypass_actors": [
    {
      "actor_id": 5,
      "actor_type": "RepositoryRole",
      "bypass_mode": "pull_request"
    }
  ],
  "conditions": {
    "ref_name": {
      "include": ["~DEFAULT_BRANCH"],
      "exclude": []
    }
  },
  "rules": [
    { "type": "deletion" },
    { "type": "non_fast_forward" },
    {
      "type": "pull_request",
      "parameters": {
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": true,
        "require_last_push_approval": false,
        "required_approving_review_count": 1,
        "required_review_thread_resolution": true
      }
    },
    {
      "type": "required_status_checks",
      "parameters": {
        "strict_required_status_checks_policy": true,
        "required_checks": [
          { "context": "Lattice Proof Check" }
        ]
      }
    }
  ]
}
EOF
  then
    echo "    Ruleset enabled on main."
  else
    echo "    Skipped ruleset (requires public repo or GitHub Pro; CI --strict-locks still enforces PR locks)."
  fi
fi

echo ""
echo "Lattice initialized successfully!"
echo "  Repo:   https://github.com/${FULL_REPO}"
echo "  Local:  $(pwd)"
echo "  Next:   cd ${REPO_NAME}"