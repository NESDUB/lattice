import { describe, expect, test } from "bun:test";
import { assess } from "./owner-admission-ci";
import type { Manifest } from "./owner-admission";

const a = "a".repeat(40), b = "b".repeat(40), c = "c".repeat(40), d = "d".repeat(40), e = "e".repeat(40);
const m: Manifest = { schema: 1, repository: "owner/project", pull_request: 3, base_ref: "main", head_ref: "work",
  base: a, head: b, purpose: "migration", base_tree: c, head_tree: d, dependency_manifests: ["go.mod"],
  changes: ["AGENTS.md", "go.mod", "README.md"].map(path => ({ path, status: "M", old_mode: "100644",
    new_mode: "100644", old_blob: a, new_blob: b })) };
const paths = ["AGENTS.md", "go.mod"];
const proof = () => ({ schema_version: "1.0", status: "FAIL", git_head: e, dirty: false,
  tree_digest: "a".repeat(64), axioms_hash: "b".repeat(64),
  locked_paths_touched: paths, new_dependencies: [], open_drift_flags: 0, open_realizations: 0,
  active_counterexamples: paths.map(file => ({ code: "LOCKED_PATH_MODIFIED", severity: "error",
    rule: "lattice:trust-boundary", file })),
  proven_lemmas: ["lattice:governance-dag-and-security", "lattice:horizon-integrity",
    "lint:layer-boundaries", "lattice:supply-chain-clean", "DEC-004:no-empty-catch", "bun:test-full",
    "lattice:go-module-and-layer-policy", "go:vet", "go:test-full"] });
const ci = { head: b, merge: e, tree: d, runId: 1, requireGo: true, compilerParity: true,
  holdout: false, holdoutPassed: false };

describe("strict proof composition", () => {
  test("only signed exact lock diagnostics can compose a PASS", () => {
    const result = assess(m, proof(), ci);
    expect(result.status).toBe("OWNER_ADMISSION_PASS");
    expect(result.raw_strict_status).toBe("FAIL");
    expect(result.admitted_paths).toEqual(paths);
  });
  test("reject stale and mismatched revision, tree, or dirty proof", () => {
    for (const patch of [{ git_head: b }, { dirty: true }, { status: "PASS" }, { tree_digest: "wrong" }])
      expect(() => assess(m, { ...proof(), ...patch }, ci)).toThrow();
    for (const patch of [{ head: a }, { tree: c }, { runId: 0 }])
      expect(() => assess(m, proof(), { ...ci, ...patch })).toThrow();
  });
  test("reject omitted, duplicate, non-lock and additional diagnostics", () => {
    for (const patch of [
      { locked_paths_touched: ["AGENTS.md"] },
      { locked_paths_touched: ["AGENTS.md", "AGENTS.md"] },
      { active_counterexamples: proof().active_counterexamples.slice(0, 1) },
      { active_counterexamples: [...proof().active_counterexamples, { code: "GO_TEST_FAILED", severity: "error" }] },
      { active_counterexamples: proof().active_counterexamples.map(e => ({ ...e, code: "TEST_LAW_FAILED" })) },
    ]) expect(() => assess(m, { ...proof(), ...patch }, ci)).toThrow();
  });
  test("reject dependency additions, missing lemmas, drift and realization", () => {
    for (const patch of [{ new_dependencies: ["example"] }, { open_drift_flags: 1 },
      { open_realizations: 1 }, { proven_lemmas: proof().proven_lemmas.filter(x => x !== "go:test-full") }])
      expect(() => assess(m, { ...proof(), ...patch }, ci)).toThrow();
  });
  test("reject compiler or holdout failures", () => {
    expect(() => assess(m, proof(), { ...ci, compilerParity: false })).toThrow();
    expect(() => assess(m, proof(), { ...ci, holdout: true })).toThrow();
  });
  test("cannot omit a locked path from independent scope", () => {
    const changed = { ...m, changes: [...m.changes, { ...m.changes[0], path: ".github/workflows/verify.yml" }] };
    expect(() => assess(changed, proof(), ci)).toThrow();
  });
});
