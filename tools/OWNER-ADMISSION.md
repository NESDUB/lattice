# Owner-admission proof — standalone candidate

**Status: experimental until reviewed and adopted.** This slice implements the cryptographic admission primitive only. It does not modify the inherited strict-lock verifier, the PR workflow, owner locks, or the starter horizon. A valid signature is not a passing Blackboard and never authorizes an automatic merge.

## Trust boundary

The owner reviews the full exact diff and signs using an independently controlled SSH signing key. Use a hardware-backed or otherwise protected key that agents cannot operate; file permissions alone do not protect a key from another process running as the same user. An agent's GitHub identity, a PR comment, a repository file, or an untrusted candidate's claimed approval is not equivalent to owner authority.

The trusted allowed-signers file must be supplied independently of the candidate worktree, with the principal `lattice-owner` and the owner's authentic SSH public key. Merely placing a file outside a worktree does not establish its trust. The owner or an independently trusted verifier must select and protect it. Never accept a trust anchor proposed by the candidate or substitute an arbitrary key.

Run the admission tool only from an independently reviewed, commit-pinned Lattice revision, not from the candidate under review. Do not expose private keys or approval capability to a containerized agent.

## Scope

The manifest binds the exact repository, open same-repository PR number, base and head branch names, base and head commit IDs, base and head Git trees, owner-supplied purpose, and every changed path with old/new object IDs and modes. Dependency manifest paths are highlighted. The owner approves the complete exact candidate, not a path wildcard or an ongoing authorization. A new head or base invalidates the live admission. Non-fast-forward base relationships require the candidate to be updated and re-reviewed.

The CLI checks live PR metadata using authenticated `gh api`; it checks again after interactive confirmation before signing. The exported offline functions only prove the supplied exact objects and signature; they cannot assert live freshness.

## Commands

`bun tools/owner-admission.ts inspect|sign|verify` accepts:

- `--root`: existing target repository containing exact base/head objects (fetch them first).
- `--repo`, `--pr`, `--base-ref`, `--head-ref`, `--base`, `--head`, `--purpose`: explicit expected scope.
- For signing: `--key` (owner-controlled SSH key) and `--output` (new file outside target worktree). The interactive terminal requires typing the complete head commit after reviewing the manifest and full diff.
- For verification: `--packet` and `--trust` (independently selected allowed-signers file, outside the target worktree).

Use a current OpenSSH with SSH signing support, Bun, Git and authenticated GitHub CLI. The tool does not fetch, merge, create tags, push, change GitHub settings or upload signatures. The packet contains no private key. Signature files created by verification are temporary and removed.

## Qualification

`bun test tools/owner-admission.test.ts` exercises real SSH signatures with disposable test keys and Git fixture repositories. The fixtures are not owner credentials. No existing test is altered.

Subsequent integration must be independently reviewed: compare the signed record against current repository/PR identities, use a trust anchor not controlled by the PR, preserve all functional verification and new-dependency policy, and reject unapproved locked changes by default. A PR-controlled workflow or verifier cannot be the sole trust root. Until that integration and its bootstrap are verified, strict CI remains authoritative and locked migrations remain blocked.
