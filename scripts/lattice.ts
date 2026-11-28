#!/usr/bin/env bun
import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import {
  appendFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

type DecisionStatus = "active" | "superseded";

interface Decision {
  id: string;
  status: DecisionStatus;
  priority: number;
  scope: string[];
  supersedes: string[];
  conflicts_with: string[];
  invariant: string;
  rationale: string;
  enforced_by: string | null;
}

interface DecisionsFile {
  schema_version: string;
  decisions: Decision[];
}

interface AxiomsFile {
  schema_version: string;
  project: string;
  intent: string[];
  non_goals: string[];
  layer_order?: string[];
}

interface Diagnostic {
  code: string;
  severity: "error" | "warning";
  file: string | null;
  line: number | null;
  rule: string;
  message: string;
  fix_hint: string;
}

interface Blackboard {
  schema_version: string;
  generated_at: string;
  git_head: string | null;
  tree_digest: string;
  dirty: boolean;
  status: "PASS" | "FAIL" | "UNSAT_CONFLICT";
  axioms_hash: string;
  proven_lemmas: string[];
  active_counterexamples: Diagnostic[];
  locked_paths_touched: string[];
  open_drift_flags: number;
}

const ROOT = resolve(import.meta.dir, "..");
const LATTICE_DIR = join(ROOT, ".lattice");
const BLACKBOARD_PATH = join(LATTICE_DIR, "blackboard.json");
const DRIFT_LOG_PATH = join(LATTICE_DIR, "drift.jsonl");
const FORKS_DIR = join(LATTICE_DIR, "forks");

const LOCKED_GLOBS = [
  "AGENTS.md",
  "lattice/axioms.json",
  "lattice/decisions.json",
  "scripts/lattice.ts",
  ".github/**",
  "package.json",
  "bun.lock",
  "tests/**",
];

const SOURCE_ROOTS = ["src", "packages", "apps"];
const SOURCE_EXTS = new Set([".ts", ".tsx", ".js", ".mjs"]);
const IGNORED_DIRS = new Set(["node_modules", "dist", "build", "target", ".git", ".lattice"]);

// Detects zero-width chars, bidi overrides, and Unicode Tag block (U+E0000-U+E007F)
const POISON_RE = /[\u200B-\u200D\u202A-\u202E\u2066-\u2069\uFEFF\u{E0000}-\u{E007F}]/u;
const IMPORT_RE = /^\s*(?:import|export)\s+(?:type\s+)?(?:[\s\S]*?\s+from\s+)?["']([^"']+)["']/gm;
const MAX_DIAGNOSTICS = 40;

function runCmd(cmd: string[], cwd = ROOT): { code: number; stdout: string; stderr: string } {
  const res = spawnSync(cmd[0], cmd.slice(1), {
    cwd,
    encoding: "utf8",
    maxBuffer: 10 * 1024 * 1024,
  });
  return {
    code: res.status ?? 1,
    stdout: res.stdout ?? "",
    stderr: res.stderr ?? "",
  };
}

function sha256(input: string | Buffer): string {
  return createHash("sha256").update(input).digest("hex");
}

function globToRegExp(glob: string): RegExp {
  const norm = glob.replace(/\\/g, "/").replace(/^\.\//, "");
  let out = "^";
  for (let i = 0; i < norm.length; i++) {
    const ch = norm[i];
    if (ch === "*") {
      if (norm[i + 1] === "*") {
        if (norm[i + 2] === "/") {
          out += "(?:.*/)?";
          i += 2;
        } else {
          out += ".*";
          i += 1;
        }
      } else {
        out += "[^/]*";
      }
    } else if (ch === "?") {
      out += "[^/]";
    } else if (".+^${}()|[]\\".includes(ch)) {
      out += "\\" + ch;
    } else {
      out += ch;
    }
  }
  return new RegExp(out + "$");
}

function matchesAny(target: string, globs: string[]): boolean {
  const norm = target.replace(/\\/g, "/").replace(/^\.\//, "");
  return globs.some((g) => globToRegExp(g).test(norm));
}

function walkSourceFiles(cwd: string): string[] {
  const results: string[] = [];
  const visit = (dir: string): void => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      if (IGNORED_DIRS.has(entry.name) || entry.name.startsWith(".")) continue;
      const full = join(dir, entry.name);
      if (entry.isDirectory()) {
        visit(full);
      } else if (entry.isFile()) {
        const dot = entry.name.lastIndexOf(".");
        if (dot >= 0 && SOURCE_EXTS.has(entry.name.slice(dot))) {
          results.push(full);
        }
      }
    }
  };
  for (const rootName of SOURCE_ROOTS) {
    const base = join(cwd, rootName);
    if (existsSync(base) && statSync(base).isDirectory()) visit(base);
  }
  return results;
}

function detectLayer(relPath: string, layerOrder: string[]): { layer: string; index: number } | null {
  const segments = relPath.replace(/\\/g, "/").split("/");
  for (const seg of segments) {
    const idx = layerOrder.indexOf(seg);
    if (idx >= 0) return { layer: seg, index: idx };
  }
  return null;
}

function checkLayerBoundaries(cwd: string, layerOrder: string[]): Diagnostic[] {
  if (layerOrder.length < 2) return [];
  const diags: Diagnostic[] = [];
  const files = walkSourceFiles(cwd);

  for (const abs of files) {
    const rel = relative(cwd, abs).replace(/\\/g, "/");
    const srcLayer = detectLayer(rel, layerOrder);
    if (!srcLayer) continue;

    const text = readFileSync(abs, "utf8");
    IMPORT_RE.lastIndex = 0;
    let match: RegExpExecArray | null;
    while ((match = IMPORT_RE.exec(text)) !== null) {
      const spec = match[1];
      let targetPath = spec;
      if (spec.startsWith(".")) {
        targetPath = relative(cwd, resolve(dirname(abs), spec)).replace(/\\/g, "/");
      }
      const dstLayer = detectLayer(targetPath, layerOrder);
      if (dstLayer && dstLayer.index > srcLayer.index) {
        const line = text.slice(0, match.index).split("\n").length;
        diags.push({
          code: "LAYER_BOUNDARY_VIOLATION",
          severity: "error",
          file: rel,
          line,
          rule: "lint:layer-boundaries",
          message: `Upward layer import forbidden: '${srcLayer.layer}' cannot import from '${dstLayer.layer}' (${spec}).`,
          fix_hint: `Follow layer_order (${layerOrder.join(" -> ")}). Move shared types down to '${layerOrder[0]}' or invert control via an Action.`,
        });
      }
    }
  }
  return diags;
}

function getGitSnapshot(cwd = ROOT): { head: string | null; dirty: boolean; treeDigest: string } {
  const inGit = runCmd(["git", "rev-parse", "--is-inside-work-tree"], cwd);
  if (inGit.code !== 0) {
    const h = createHash("sha256");
    for (const rel of ["AGENTS.md", "lattice/axioms.json", "lattice/decisions.json", "scripts/lattice.ts"]) {
      const p = join(cwd, rel);
      if (existsSync(p)) h.update(rel).update(readFileSync(p));
    }
    return { head: null, dirty: false, treeDigest: h.digest("hex") };
  }

  const headRes = runCmd(["git", "rev-parse", "HEAD"], cwd);
  const head = headRes.code === 0 ? headRes.stdout.trim() : null;
  const statusRes = runCmd(["git", "status", "--porcelain=v1"], cwd);
  const dirty = statusRes.stdout.trim().length > 0;

  const hasher = createHash("sha256");
  hasher.update(`HEAD:${head ?? "UNBORN"}\n`);
  if (head) {
    hasher.update(runCmd(["git", "diff", "HEAD", "--binary"], cwd).stdout);
  }
  const untrackedCmd = head
    ? ["git", "ls-files", "--others", "--exclude-standard"]
    : ["git", "ls-files", "--cached", "--others", "--exclude-standard"];
  const files = runCmd(untrackedCmd, cwd)
    .stdout.split("\n")
    .map((s) => s.trim())
    .filter(Boolean)
    .sort();
  for (const rel of files) {
    const abs = join(cwd, rel);
    if (existsSync(abs) && statSync(abs).isFile()) {
      hasher.update(`FILE:${rel}\n`).update(readFileSync(abs));
    }
  }
  return { head, dirty, treeDigest: hasher.digest("hex") };
}

function loadAxioms(cwd = ROOT): AxiomsFile {
  return JSON.parse(readFileSync(join(cwd, "lattice", "axioms.json"), "utf8")) as AxiomsFile;
}

function loadDecisions(cwd = ROOT): DecisionsFile {
  return JSON.parse(readFileSync(join(cwd, "lattice", "decisions.json"), "utf8")) as DecisionsFile;
}

function validateGovernance(cwd = ROOT): Diagnostic[] {
  const diags: Diagnostic[] = [];
  const checkFiles = ["AGENTS.md", "lattice/axioms.json", "lattice/decisions.json"];
  for (const rel of checkFiles) {
    const abs = join(cwd, rel);
    if (!existsSync(abs)) {
      diags.push({
        code: "MISSING_GOVERNANCE_FILE",
        severity: "error",
        file: rel,
        line: null,
        rule: "lattice:schema",
        message: `Required Lattice file is missing: ${rel}`,
        fix_hint: `Restore ${rel} before running verification.`,
      });
      continue;
    }
    const text = readFileSync(abs, "utf8");
    const match = POISON_RE.exec(text);
    if (match) {
      diags.push({
        code: "RULES_POISONING_DETECTED",
        severity: "error",
        file: rel,
        line: text.slice(0, match.index).split("\n").length,
        rule: "lattice:security",
        message: "Invisible Unicode Tag, bidi override, or zero-width character found in governance file.",
        fix_hint: "Remove hidden Unicode control characters immediately and inspect git diff.",
      });
    }
  }
  if (diags.length > 0) return diags;

  try {
    const axioms = loadAxioms(cwd);
    if (!Array.isArray(axioms.intent) || !Array.isArray(axioms.non_goals)) {
      diags.push({
        code: "INVALID_AXIOMS_SCHEMA",
        severity: "error",
        file: "lattice/axioms.json",
        line: null,
        rule: "lattice:schema",
        message: "axioms.json must define 'intent' and 'non_goals' arrays.",
        fix_hint: "Restore valid axioms.json structure.",
      });
    }
  } catch (err) {
    diags.push({
      code: "MALFORMED_JSON",
      severity: "error",
      file: "lattice/axioms.json",
      line: null,
      rule: "lattice:schema",
      message: String(err),
      fix_hint: "Fix JSON syntax in lattice/axioms.json.",
    });
  }

  try {
    const data = loadDecisions(cwd);
    const byId = new Map<string, Decision>();
    for (const d of data.decisions) {
      if (byId.has(d.id)) {
        diags.push({
          code: "DUPLICATE_DECISION_ID",
          severity: "error",
          file: "lattice/decisions.json",
          line: null,
          rule: "lattice:dag",
          message: `Duplicate decision ID: ${d.id}`,
          fix_hint: "Assign a unique ID to every decision record.",
        });
      }
      byId.set(d.id, d);
    }
    const visiting = new Set<string>();
    const visited = new Set<string>();
    const dfs = (id: string): void => {
      if (visited.has(id)) return;
      if (visiting.has(id)) {
        diags.push({
          code: "DECISION_DAG_CYCLE",
          severity: "error",
          file: "lattice/decisions.json",
          line: null,
          rule: "lattice:dag",
          message: `Cycle detected in supersedes graph involving ${id}.`,
          fix_hint: "Break the supersedes cycle in lattice/decisions.json.",
        });
        return;
      }
      visiting.add(id);
      const node = byId.get(id);
      for (const target of node?.supersedes ?? []) {
        if (!byId.has(target)) {
          diags.push({
            code: "BROKEN_SUPERSEDES_REF",
            severity: "error",
            file: "lattice/decisions.json",
            line: null,
            rule: "lattice:dag",
            message: `${id} supersedes unknown decision ${target}.`,
            fix_hint: `Reference an existing decision ID in ${id}.supersedes.`,
          });
        } else {
          dfs(target);
        }
      }
      visiting.delete(id);
      visited.add(id);
    };
    for (const id of byId.keys()) dfs(id);
  } catch (err) {
    diags.push({
      code: "MALFORMED_JSON",
      severity: "error",
      file: "lattice/decisions.json",
      line: null,
      rule: "lattice:schema",
      message: String(err),
      fix_hint: "Fix JSON syntax in lattice/decisions.json.",
    });
  }
  return diags;
}

function resolveConstraints(targetPath: string, cwd = ROOT) {
  const data = loadDecisions(cwd);
  const supersededIds = new Set<string>();
  for (const d of data.decisions) {
    if (d.status === "active") {
      for (const oldId of d.supersedes) supersededIds.add(oldId);
    }
  }

  const scoped = data.decisions.filter((d) => matchesAny(targetPath, d.scope));
  const suppressed: { id: string; reason: string }[] = [];
  const candidates: Decision[] = [];

  for (const d of scoped) {
    if (d.status === "superseded" || supersededIds.has(d.id)) {
      suppressed.push({ id: d.id, reason: "superseded" });
    } else {
      candidates.push(d);
    }
  }

  const byId = new Map(candidates.map((d) => [d.id, d]));
  const conflicts: { a: string; b: string; priority: number }[] = [];
  const loserIds = new Set<string>();

  for (const d of candidates) {
    for (const otherId of d.conflicts_with) {
      const other = byId.get(otherId);
      if (!other) continue;
      if (d.priority === other.priority) {
        const key = [d.id, other.id].sort();
        if (!conflicts.some((c) => c.a === key[0] && c.b === key[1])) {
          conflicts.push({ a: key[0], b: key[1], priority: d.priority });
        }
      } else if (d.priority < other.priority) {
        loserIds.add(d.id);
        suppressed.push({ id: d.id, reason: `overridden_by:${other.id}` });
      }
    }
  }

  const active = candidates
    .filter((d) => !loserIds.has(d.id))
    .sort((a, b) => b.priority - a.priority || a.id.localeCompare(b.id));

  if (conflicts.length > 0) {
    return {
      status: "UNSAT_CONFLICT" as const,
      code: "UNSAT_CONFLICT",
      target: targetPath,
      conflicts,
      fix_hint: "Halt immediately (HALT_SPEC_GAP) and ask the owner to set priority or supersedes in lattice/decisions.json.",
    };
  }

  return {
    status: "OK" as const,
    target: targetPath,
    axioms_ref: "lattice/axioms.json",
    active_decisions: active.map((d) => ({
      id: d.id,
      priority: d.priority,
      invariant: d.invariant,
      enforced_by: d.enforced_by,
    })),
    suppressed_decisions: suppressed,
  };
}

function getChangedFiles(baseRef: string | null, cwd = ROOT): { changed: string[]; diffText: string } {
  const inGit = runCmd(["git", "rev-parse", "--is-inside-work-tree"], cwd);
  if (inGit.code !== 0) return { changed: [], diffText: "" };

  const ref = baseRef ?? "HEAD";
  const hasRef = runCmd(["git", "rev-parse", "--verify", ref], cwd).code === 0;
  if (!hasRef) return { changed: [], diffText: "" };

  const names = runCmd(["git", "diff", "--name-only", ref], cwd)
    .stdout.split("\n")
    .map((s) => s.trim())
    .filter(Boolean);
  const diffText = runCmd(["git", "diff", "-U0", ref], cwd).stdout;
  return { changed: names, diffText };
}

function runVerify(opts: { fast: boolean; base: string | null; allowLocked: boolean }, cwd = ROOT): number {
  const snap = getGitSnapshot(cwd);
  const proven: string[] = [];
  const diags: Diagnostic[] = [];

  // 1. Governance schema, DAG, and rules-poisoning checks
  const govDiags = validateGovernance(cwd);
  if (govDiags.length === 0) proven.push("lattice:governance-dag-and-security");
  else diags.push(...govDiags);

  // 2. Acyclic layer-boundary enforcement (DEC-001)
  if (govDiags.length === 0) {
    const axioms = loadAxioms(cwd);
    const layerDiags = checkLayerBoundaries(cwd, axioms.layer_order ?? []);
    if (layerDiags.length === 0) proven.push("lint:layer-boundaries");
    else diags.push(...layerDiags);
  }

  // 3. Locked paths & swallowed-error diff checks
  const { changed, diffText } = getChangedFiles(opts.base, cwd);
  const lockedTouched = changed.filter((f) => matchesAny(f, LOCKED_GLOBS));
  if (lockedTouched.length > 0 && !opts.allowLocked) {
    for (const f of lockedTouched) {
      diags.push({
        code: "LOCKED_PATH_MODIFIED",
        severity: "warning",
        file: f,
        line: null,
        rule: "lattice:trust-boundary",
        message: `Locked guardrail or test path modified: ${f}`,
        fix_hint: "Revert guardrail/test edits or obtain explicit owner approval via CODEOWNERS.",
      });
    }
  } else {
    proven.push("lattice:trust-boundary-intact");
  }

  const emptyCatchRe = /^\+.*catch\s*(?:\([^)]*\))?\s*\{\s*\}/gm;
  if (emptyCatchRe.test(diffText)) {
    diags.push({
      code: "ERROR_SWALLOWED",
      severity: "error",
      file: null,
      line: null,
      rule: "DEC-005",
      message: "Newly added empty catch block detected in diff.",
      fix_hint: "Handle, propagate, or explicitly log the error; never swallow exceptions silently.",
    });
  } else {
    proven.push("DEC-005:no-empty-catch");
  }

  // 4. TypeScript check (if tsconfig.json exists)
  if (existsSync(join(cwd, "tsconfig.json"))) {
    const tsc = runCmd(["bunx", "tsc", "--noEmit", "--pretty", "false"], cwd);
    if (tsc.code === 0) {
      proven.push("tsc:strict-typecheck");
    } else {
      const lineRe = /^(.+?)\((\d+),(\d+)\):\s+(error|warning)\s+(TS\d+):\s+(.+)$/;
      for (const line of (tsc.stdout + "\n" + tsc.stderr).split("\n")) {
        const m = lineRe.exec(line.trim());
        if (m) {
          diags.push({
            code: m[5],
            severity: m[4] === "warning" ? "warning" : "error",
            file: m[1],
            line: Number(m[2]),
            rule: "tsc:strict",
            message: m[6],
            fix_hint: "Fix the type contract violation without using 'any' or '@ts-ignore'.",
          });
        }
      }
      if (!diags.some((d) => d.rule === "tsc:strict")) {
        diags.push({
          code: "TSC_FAILED",
          severity: "error",
          file: null,
          line: null,
          rule: "tsc:strict",
          message: (tsc.stderr || tsc.stdout).trim().slice(0, 300),
          fix_hint: "Run `bunx tsc --noEmit` to inspect full compiler error.",
        });
      }
    }
  }

  // 5. Oxlint check (if .oxlintrc.json exists)
  if (existsSync(join(cwd, ".oxlintrc.json"))) {
    const lint = runCmd(["bunx", "oxlint", "--format", "json"], cwd);
    if (lint.code === 0) {
      proven.push("oxlint:clean");
    } else {
      diags.push({
        code: "OXLINT_FAILED",
        severity: "error",
        file: null,
        line: null,
        rule: "lint:oxlint",
        message: (lint.stdout || lint.stderr).trim().slice(0, 400),
        fix_hint: "Resolve reported lint/boundary violations before retrying.",
      });
    }
  }

  // 6. Bun tests / property laws (if tests/ exists)
  if (existsSync(join(cwd, "tests"))) {
    const args = ["bun", "test"];
    if (opts.fast) args.push("--bail=1");
    const testRun = runCmd(args, cwd);
    if (testRun.code === 0) {
      proven.push(opts.fast ? "bun:test-fast" : "bun:test-full");
    } else {
      const failLines = (testRun.stdout + "\n" + testRun.stderr)
        .split("\n")
        .filter((l) => /fail|error|expect\(|counterexample/i.test(l))
        .slice(0, 8)
        .join(" | ");
      diags.push({
        code: "TEST_LAW_FAILED",
        severity: "error",
        file: "tests/",
        line: null,
        rule: "tests:laws",
        message: failLines || "Test suite failed.",
        fix_hint: "Fix the implementation to satisfy the failing test/counterexample. Do not weaken assertions.",
      });
    }
  }

  const openDriftFlags = existsSync(join(cwd, ".lattice", "drift.jsonl"))
    ? readFileSync(join(cwd, ".lattice", "drift.jsonl"), "utf8").split("\n").filter(Boolean).length
    : 0;

  const hasErrors = diags.some((d) => d.severity === "error");
  const blackboard: Blackboard = {
    schema_version: "1.0",
    generated_at: new Date().toISOString(),
    git_head: snap.head,
    tree_digest: snap.treeDigest,
    dirty: snap.dirty,
    status: hasErrors ? "FAIL" : "PASS",
    axioms_hash: existsSync(join(cwd, "lattice", "axioms.json"))
      ? sha256(readFileSync(join(cwd, "lattice", "axioms.json")))
      : "missing",
    proven_lemmas: proven,
    active_counterexamples: diags.slice(0, MAX_DIAGNOSTICS),
    locked_paths_touched: lockedTouched,
    open_drift_flags: openDriftFlags,
  };

  mkdirSync(join(cwd, ".lattice"), { recursive: true });
  writeFileSync(join(cwd, ".lattice", "blackboard.json"), JSON.stringify(blackboard, null, 2) + "\n");
  console.log(JSON.stringify(blackboard, null, 2));
  return hasErrors ? 1 : 0;
}

function cmdFlag(args: string[]): number {
  const getArg = (flag: string): string | null => {
    const idx = args.indexOf(flag);
    return idx >= 0 && args[idx + 1] ? args[idx + 1] : null;
  };
  const type = getArg("--type");
  const summary = getArg("--summary");
  const files = (getArg("--files") ?? "").split(",").map((s) => s.trim()).filter(Boolean);
  const chosen = getArg("--chosen");

  if ((type !== "conflict" && type !== "stale") || !summary) {
    console.error(JSON.stringify({ error: "Usage: lattice.ts flag --type <conflict|stale> --summary <text> [--files a,b] [--chosen text]" }));
    return 1;
  }

  const snap = getGitSnapshot();
  mkdirSync(LATTICE_DIR, { recursive: true });
  appendFileSync(
    DRIFT_LOG_PATH,
    JSON.stringify({ timestamp: new Date().toISOString(), tree_digest: snap.treeDigest, type, summary, files, chosen }) + "\n"
  );
  const count = readFileSync(DRIFT_LOG_PATH, "utf8").split("\n").filter(Boolean).length;
  console.log(JSON.stringify({ status: "LOGGED", path: relative(ROOT, DRIFT_LOG_PATH), count }));
  return 0;
}

function cmdFork(args: string[]): number {
  const action = args[0];
  const name = args[1];

  if (action === "create") {
    if (!name || !/^[a-zA-Z0-9_-]+$/.test(name)) {
      console.error(JSON.stringify({ error: "Provide an alphanumeric fork name: fork create <name>" }));
      return 1;
    }
    mkdirSync(FORKS_DIR, { recursive: true });
    const dir = join(FORKS_DIR, name);
    const branch = `lattice-fork/${name}`;
    const res = runCmd(["git", "worktree", "add", "-b", branch, dir, "HEAD"]);
    if (res.code !== 0) {
      console.error(JSON.stringify({ error: res.stderr.trim() }));
      return 1;
    }
    console.log(JSON.stringify({ status: "CREATED", name, branch, path: relative(ROOT, dir) }));
    return 0;
  }

  if (action === "score") {
    if (!existsSync(FORKS_DIR)) {
      console.log(JSON.stringify({ forks: [] }));
      return 0;
    }
    const entries = readdirSync(FORKS_DIR).filter((e) => statSync(join(FORKS_DIR, e)).isDirectory());
    const results = entries.map((entry) => {
      const dir = join(FORKS_DIR, entry);
      const t0 = Date.now();
      const res = runCmd(["bun", "run", join(dir, "scripts", "lattice.ts"), "verify", "--json"], dir);
      const durationMs = Date.now() - t0;
      try {
        const bb = JSON.parse(res.stdout) as Blackboard;
        return {
          name: entry,
          status: bb.status,
          tree_digest: bb.tree_digest,
          passed_lemmas: bb.proven_lemmas.length,
          error_count: bb.active_counterexamples.filter((d) => d.severity === "error").length,
          duration_ms: durationMs,
        };
      } catch {
        return { name: entry, status: "ERROR", error: res.stderr.trim(), duration_ms: durationMs };
      }
    });
    console.log(JSON.stringify({ forks: results }, null, 2));
    return 0;
  }

  if (action === "clean") {
    if (!existsSync(FORKS_DIR)) {
      console.log(JSON.stringify({ status: "CLEAN", removed: [] }));
      return 0;
    }
    const targets = name ? [name] : readdirSync(FORKS_DIR);
    const removed: string[] = [];
    for (const t of targets) {
      const dir = join(FORKS_DIR, t);
      if (!existsSync(dir)) continue;
      runCmd(["git", "worktree", "remove", "--force", dir]);
      runCmd(["git", "branch", "-D", `lattice-fork/${t}`]);
      if (existsSync(dir)) rmSync(dir, { recursive: true, force: true });
      removed.push(t);
    }
    console.log(JSON.stringify({ status: "CLEAN", removed }));
    return 0;
  }

  console.error(JSON.stringify({ error: "Usage: lattice.ts fork <create <name>|score|clean [name]>" }));
  return 1;
}

function cmdStatus(): number {
  const snap = getGitSnapshot();
  if (!existsSync(BLACKBOARD_PATH)) {
    console.log(JSON.stringify({ status: "UNVERIFIED", stale: true, tree_digest: snap.treeDigest, hint: "Run `bun run scripts/lattice.ts verify --json`" }, null, 2));
    return 0;
  }
  const bb = JSON.parse(readFileSync(BLACKBOARD_PATH, "utf8")) as Blackboard;
  const stale = bb.tree_digest !== snap.treeDigest;
  console.log(JSON.stringify({ ...bb, stale, live_tree_digest: snap.treeDigest }, null, 2));
  return 0;
}

function main(): number {
  const [cmd, ...rest] = process.argv.slice(2);
  if (cmd === "resolve") {
    const target = rest[0];
    if (!target) {
      console.error(JSON.stringify({ error: "Usage: lattice.ts resolve <path>" }));
      return 1;
    }
    const gov = validateGovernance();
    if (gov.length > 0) {
      console.log(JSON.stringify({ status: "FAIL", diagnostics: gov }, null, 2));
      return 1;
    }
    const out = resolveConstraints(target);
    console.log(JSON.stringify(out, null, 2));
    return out.status === "UNSAT_CONFLICT" ? 2 : 0;
  }
  if (cmd === "verify") {
    const baseIdx = rest.indexOf("--base");
    const base = baseIdx >= 0 && rest[baseIdx + 1] ? rest[baseIdx + 1] : null;
    return runVerify({
      fast: rest.includes("--fast"),
      base,
      allowLocked: rest.includes("--allow-locked"),
    });
  }
  if (cmd === "flag") return cmdFlag(rest);
  if (cmd === "fork") return cmdFork(rest);
  if (cmd === "status") return cmdStatus();

  console.error(
    JSON.stringify({
      error: "Unknown command",
      commands: ["resolve <path>", "verify [--json] [--fast] [--base <ref>]", "status", "flag --type <conflict|stale> --summary <text>", "fork <create|score|clean>"],
    })
  );
  return 1;
}

process.exit(main());