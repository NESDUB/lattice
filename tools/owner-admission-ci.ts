// Independent proof composition. Execute only from an owner-reviewed revision.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { buildManifest, digest, verifyPacket, type Manifest, type Packet, type Scope } from "./owner-admission";

// Untrusted API fields are checked at the point of use.
type Json = {
  [key: string]: unknown;
  id?: number; number?: number; total_count?: number; size_in_bytes?: number;
  name?: string; status?: string; state?: string; conclusion?: string;
  event?: string; path?: string; head_sha?: string; git_head?: string;
  run_attempt?: number; expired?: boolean; digest?: string;
  tree_digest?: string; axioms_hash?: string;
  base?: { ref?: string; sha?: string; repo?: { full_name?: string } };
  head?: { ref?: string; sha?: string; repo?: { full_name?: string } };
  repository?: { full_name?: string }; head_repository?: { full_name?: string };
  workflow_run?: { id?: number; head_sha?: string };
  pull_requests?: Json[]; artifacts?: Json[]; jobs?: Json[]; steps?: Json[];
  active_counterexamples?: Json[]; proven_lemmas?: string[];
  manifest?: Manifest; signature?: string;
};
const max = 2 * 1024 * 1024;
const required = [
  "lattice:governance-dag-and-security", "lattice:horizon-integrity",
  "lint:layer-boundaries", "lattice:supply-chain-clean", "DEC-004:no-empty-catch",
  "bun:test-full",
];
const goRequired = ["lattice:go-module-and-layer-policy", "go:vet", "go:test-full"];
const sha = /^[0-9a-f]{40}$/;
const hash = /^[0-9a-f]{64}$/;

function fail(reason: string): never { throw new Error(reason); }
function equalSet(a: unknown, b: string[]): boolean {
  return Array.isArray(a) && a.every(v => typeof v === "string") &&
    a.length === b.length && new Set(a).size === a.length &&
    [...a].sort().join("\0") === [...b].sort().join("\0");
}
function locked(path: string): boolean {
  return ["AGENTS.md", "CLAUDE.md", "GEMINI.md", "scripts/lattice.ts",
    "scripts/scivp-ui.sh", "package.json", "bun.lock", "bun.lockb"].includes(path) ||
    /^(?:\.claude|lattice|\.github|tests|tools\/lattice-go-verify)\//.test(path) ||
    /(?:^|\/)go\.(?:mod|sum|work|work\.sum)$/.test(path);
}
export function assess(m: Manifest, bb: Json, ci: {
  head: string; merge: string; tree: string; runId: number;
  requireGo: boolean; compilerParity: boolean; holdout: boolean; holdoutPassed: boolean;
}) {
  if (!sha.test(ci.merge) || ci.head !== m.head || ci.tree !== m.head_tree ||
      !Number.isSafeInteger(ci.runId) || ci.runId <= 0) fail("CI revision/tree mismatch");
  if (bb.schema_version !== "1.0" || bb.git_head !== ci.merge ||
      bb.status !== "FAIL" || bb.dirty !== false ||
      !hash.test(bb.tree_digest ?? "") || !hash.test(bb.axioms_hash ?? ""))
    fail("invalid or mismatched strict Blackboard");
  if (!equalSet(bb.new_dependencies, [])) fail("dependency changes require a separate policy");
  if (bb.open_realizations !== 0 || bb.open_drift_flags !== 0) fail("unresolved drift or realization");
  const paths = m.changes.filter(c => locked(c.path)).map(c => c.path);
  if (!paths.length || !equalSet(bb.locked_paths_touched, paths)) fail("locked paths differ from independent policy");
  const errors = bb.active_counterexamples;
  if (!Array.isArray(errors) || errors.length !== paths.length ||
      errors.some((e: Json) => e.code !== "LOCKED_PATH_MODIFIED" ||
        e.severity !== "error" || e.rule !== "lattice:trust-boundary") ||
      !equalSet(errors.map((e: Json) => e.file), paths))
    fail("non-lock, missing, or duplicated diagnostic");
  if (m.changes.some(c => c.path === "handoff.json" && c.new_mode !== "000000"))
    fail("active handoff change cannot be admitted");
  const lemmas = [...required, ...(ci.requireGo ? goRequired : [])];
  const proven = bb.proven_lemmas;
  if (!Array.isArray(proven) || lemmas.some(l => !proven.includes(l)))
    fail("mandatory verification evidence missing");
  if (ci.requireGo && !ci.compilerParity) fail("Go rules compiler parity not proven");
  if (ci.holdout && !ci.holdoutPassed) fail("holdout verification not proven");
  return {
    schema: 1, status: "OWNER_ADMISSION_PASS",
    raw_strict_status: "FAIL", repository: m.repository, pull_request: m.pull_request,
    base: m.base, head: m.head, head_tree: m.head_tree,
    manifest_sha256: digest(m), workflow_run_id: ci.runId, ci_merge_commit: ci.merge,
    admitted_paths: paths, proven_lemmas: bb.proven_lemmas,
    note: "Exact owner-authorized lock diagnostics admitted by independent gate; ordinary strict CI remains unchanged. This is not an automatic merge authorization.",
  };
}

function run(cmd: string, args: string[], cwd: string): Buffer {
  const r = spawnSync(cmd, args, { cwd, maxBuffer: max,
    env: { ...process.env, GIT_NO_REPLACE_OBJECTS: "1" } });
  if (r.error || r.status !== 0) fail(cmd + " failed: " + (r.error?.message ?? r.stderr?.toString().slice(0, 400)));
  return r.stdout;
}
function json(b: Buffer): Json {
  return JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(b));
}
function boundedFile(path: string): Buffer {
  const st = statSync(path);
  if (!st.isFile() || st.size > max) fail("invalid proof input");
  return readFileSync(path);
}
function github(root: string, repo: string, endpoint: string): Json {
  return json(run("gh", ["api", "repos/" + repo + "/" + endpoint], root));
}
function live(root: string, m: Manifest): void {
  const p = github(root, m.repository, "pulls/" + m.pull_request);
  if (p.state !== "open" || p.number !== m.pull_request ||
      p.base?.repo?.full_name !== m.repository || p.head?.repo?.full_name !== m.repository ||
      p.base?.ref !== m.base_ref || p.head?.ref !== m.head_ref ||
      p.base?.sha !== m.base || p.head?.sha !== m.head)
    fail("live PR changed or is not in the signed repository");
}
function tree(root: string, commit: string): string {
  if (!sha.test(commit)) fail("invalid commit identity");
  return run("git", ["rev-parse", "--verify", commit + "^{tree}"], root).toString().trim();
}
function gitHas(root: string, commit: string, path: string): boolean {
  return spawnSync("git", ["cat-file", "-e", commit + ":" + path], {
    cwd: root, env: { ...process.env, GIT_NO_REPLACE_OBJECTS: "1" },
  }).status === 0;
}
function readArtifact(root: string, repo: string, runId: number, attempt: number): Json {
  const a = github(root, repo, "actions/runs/" + runId + "/artifacts?per_page=100");
  if (!Array.isArray(a.artifacts) || a.total_count !== a.artifacts.length) fail("incomplete artifact list");
  // Artifact names are reused by reruns. Reject retries rather than mix attempts.
  if (attempt !== 1) fail("rerun artifacts are ambiguous; require a fresh run");
  const matches = a.artifacts.filter((v: Json) => v.name === "lattice-blackboard" && v.expired === false);
  if (matches.length !== 1 || !Number.isSafeInteger(matches[0].id) ||
      typeof matches[0].size_in_bytes !== "number" || matches[0].size_in_bytes > max || matches[0].workflow_run?.id !== runId)
    fail("missing, ambiguous or oversized proof artifact");
  const zip = run("gh", ["api", "repos/" + repo + "/actions/artifacts/" + matches[0].id + "/zip"], root);
  if (matches[0].digest !== "sha256:" + createHash("sha256").update(zip).digest("hex"))
    fail("CI artifact digest mismatch");
  const dir = mkdtempSync(join(tmpdir(), "lattice-ci-proof-"));
  try {
    const file = join(dir, "artifact.zip");
    writeFileSync(file, zip, { mode: 0o600, flag: "wx" });
    const entry = run("unzip", ["-Z1", file], root).toString().trim();
    if (entry !== "blackboard.json" && entry !== ".lattice/blackboard.json")
      fail("unexpected artifact archive layout");
    return json(run("unzip", ["-p", file, entry], root));
  } finally { rmSync(dir, { recursive: true, force: true }); }
}

export function verifyLive(root: string, scope: Scope, packet: Packet, trust: string, runId: number) {
  const m = verifyPacket(root, scope, packet, trust);
  live(root, m);
  if (gitHas(root, m.head, "handoff.json")) fail("active handoff must be cleared");
  const r = github(root, m.repository, "actions/runs/" + runId);
  if (r.id !== runId || r.event !== "pull_request" || r.status !== "completed" ||
      r.conclusion !== "failure" || r.head_sha !== m.head ||
      r.repository?.full_name !== m.repository || r.head_repository?.full_name !== m.repository ||
      r.path !== ".github/workflows/verify.yml" || r.name !== "Lattice Verify" ||
      r.run_attempt !== 1 || !Array.isArray(r.pull_requests) ||
      !r.pull_requests.some((p: Json) => p.number === m.pull_request &&
        p.head?.sha === m.head && p.base?.sha === m.base))
    fail("CI run is not the exact failed strict PR verification");
  const j = github(root, m.repository, "actions/runs/" + runId + "/jobs?per_page=100");
  if (j.total_count !== 1 || j.jobs?.length !== 1) fail("unexpected workflow job topology");
  const job = j.jobs[0];
  if (job.name !== "Lattice Proof Check" || job.conclusion !== "failure" || !Array.isArray(job.steps))
    fail("unexpected strict workflow job");
  const steps = job.steps;
  const step = (name: string) => {
    const a = steps.filter((v: Json) => v.name === name);
    if (a.length !== 1) fail("missing or ambiguous CI step: " + name);
    return a[0].conclusion;
  };
  for (const name of ["Checkout exact commit", "Setup Bun", "Run Lattice Verifier (Tree-Bound JSON)",
      "Upload Proof Blackboard Artifact"])
    if (step(name) !== "success") fail("mandatory CI step failed: " + name);
  if (step("Enforce Proof Result") !== "failure") fail("expected strict gate failure absent");
  const requireGo = gitHas(root, m.head, "go.mod");
  const compilerParity = requireGo ? step("Check trusted rules compiler parity") === "success" : true;
  if (requireGo && step("Setup Go") !== "success") fail("Go setup failed");
  const holdout = run("git", ["ls-tree", "-r", "--name-only", m.head, "--", "tests/holdout/"], root)
    .toString().split("\n").some(p => p.endsWith(".test.ts"));
  const holdoutPassed = step("Run Holdout Property Laws (if present)") === "success";
  if (holdout ? !holdoutPassed : step("Run Holdout Property Laws (if present)") !== "skipped")
    fail("holdout step does not match committed holdout tests");
  const hasPackage = gitHas(root, m.head, "package.json");
  if (step("Install dependencies (frozen lockfile)") !== (hasPackage ? "success" : "skipped"))
    fail("dependency installation step does not match committed package manifest");
  // Any additional failed step is disqualifying, including setup or cleanup.
  if (job.steps.some((v: Json) => v.conclusion === "failure" && v.name !== "Enforce Proof Result"))
    fail("additional failed CI step");
  const bb = readArtifact(root, m.repository, runId, 1);
  const merge = bb.git_head;
  if (typeof merge !== "string" || !sha.test(merge)) fail("invalid CI merge commit");
  const parents = run("git", ["rev-list", "--parents", "-n", "1", merge], root).toString().trim().split(/\s+/);
  if (parents.length !== 3 || parents[0] !== merge || parents[1] !== m.base || parents[2] !== m.head)
    fail("CI merge parents differ from approved scope");
  const expectedDigest = createHash("sha256").update("HEAD:" + merge + "\n").digest("hex");
  const expectedAxioms = createHash("sha256").update(run("git", ["show", merge + ":lattice/axioms.json"], root)).digest("hex");
  if (bb.tree_digest !== expectedDigest || bb.axioms_hash !== expectedAxioms) fail("Blackboard digest mismatch");
  const result = assess(m, bb, { head: r.head_sha, merge, tree: tree(root, merge),
    runId, requireGo, compilerParity, holdout, holdoutPassed });
  // Recheck after artifact inspection; results apply only to the exact current scope.
  live(root, m);
  return result;
}

function main(args: string[]) {
  if (args.length !== 8) fail("usage: owner-admission-ci.ts --root DIR --packet FILE --trust FILE --run ID");
  const opts = new Map<string, string>();
  for (let i = 0; i < args.length; i += 2) {
    if (!["--root", "--packet", "--trust", "--run"].includes(args[i]) || opts.has(args[i]) || !args[i+1])
      fail("invalid or duplicate flag");
    opts.set(args[i], args[i+1]);
  }
  const root = realpathSync(opts.get("--root")!);
  const packet = json(boundedFile(opts.get("--packet")!)) as Packet;
  if (!packet?.manifest) fail("missing signed manifest");
  const m = packet.manifest;
  const expected: Scope = { repository: m.repository, pull_request: m.pull_request,
    base_ref: m.base_ref, head_ref: m.head_ref, base: m.base, head: m.head, purpose: m.purpose };
  const result = verifyLive(root, expected, packet, opts.get("--trust")!, Number(opts.get("--run")));
  console.log(JSON.stringify(result, null, 2));
}
if (import.meta.main) {
  try { main(process.argv.slice(2)); }
  catch (e) { console.error(String(e)); process.exitCode = 1; }
}
