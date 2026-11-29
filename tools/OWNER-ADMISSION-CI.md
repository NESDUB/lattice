# Independent strict-proof admission

This additive tool composes the owner-signed manifest with a completed GitHub Actions strict proof. It does not change the candidate verifier, the workflow, the GitHub branch protection policy, or the underlying failed check. The owner must review the complete diff and independently select the signing trust anchor. A branch cannot approve itself.

## Invocation

From an independently reviewed, pinned Lattice revision, run:

    bun tools/owner-admission-ci.ts --root TARGET_REPO --packet OWNER_PACKET --trust ALLOWED_SIGNERS --run RUN_ID

The target repository must contain the exact base, head and GitHub synthetic merge commit. Fetch those refs first. The CLI verifies the signature, live PR scope, first-attempt workflow run and job identity, exact merge ancestry/tree, and the proof from the completed run artifact. It rejects any non-lock diagnostic, any discrepancy in the independently determined lock list, new dependencies, missing mandatory lemmas, drift, pending handoff and failed compiler/holdout evidence. No candidate code is executed by this tool. It uses authenticated gh and unzip.

The result OWNER_ADMISSION_PASS is a distinct owner-admission proof. The original strict PR status remains FAIL. This does not claim that candidate-controlled test code is independently trustworthy; the owner must review any verifier/test/workflow modifications in the exact signed diff. The current independent lock list is the canonical Lattice set plus the Agent Rotator Go manifests and verifier paths. Any extension of that policy needs a separately reviewed trusted-tool change. Dependency admission is intentionally not implemented.

## Deployment boundary

A future base-controlled workflow may run the trusted gate with a separately configured owner public key and a signed packet. Do not use a candidate-controlled workflow or repository file as the only authority. An owner-reviewed base must already contain the gate before it can serve as an independent CI admission check; bootstrapping it is an explicit owner operation. Private repositories without enforceable branch rules cannot turn a voluntary gate into a mechanical merge restriction.

Do not disable existing required checks, use --allow-locked as admission, or automatically merge. A strict check failure remains visible; a separate admission record is not a forged PASS Blackboard. This stage provides the trusted composition tool, not automatic CI deployment or a new merge policy.
