#!/usr/bin/env bun
// Standalone admission candidate. This tool does not change CI or waive any gate.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  mkdtempSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { createInterface } from "node:readline/promises";

const namespace = "lattice-owner-admission-v1";
const principal = "lattice-owner";
const maxBytes = 1024 * 1024;
const shaRE = /^[0-9a-f]{40}$/;
const unsafe = /[\u0000-\u001f\u007f\u200b-\u200f\u202a-\u202e\u2066-\u2069\ufeff]/u;

export type Scope = {
  repository: string; pull_request: number; base_ref: string; head_ref: string;
  base: string; head: string; purpose: string;
};
export type Change = {
  path: string; status: string; old_mode: string; new_mode: string;
  old_blob: string; new_blob: string;
};
export type Manifest = Scope & {
  schema: 1; base_tree: string; head_tree: string; changes: Change[];
  dependency_manifests: string[];
};
export type Packet = { manifest: Manifest; signature: string };

function run(cmd: string, args: string[], cwd: string, input?: string): Buffer {
  const r = spawnSync(cmd, args, {
    cwd, input, maxBuffer: maxBytes, env: { ...process.env, GIT_NO_REPLACE_OBJECTS: "1" },
  });
  if (r.error || r.status !== 0)
    throw new Error(cmd + " failed: " + (r.error?.message ?? r.stderr?.toString().slice(0, 400) ?? "unknown error"));
  return r.stdout;
}
function git(root: string, args: string[]): Buffer {
  return run("git", ["--no-replace-objects", ...args], root);
}
function decode(b: Buffer): string {
  return new TextDecoder("utf-8", { fatal: true }).decode(b);
}
function validateScope(root: string, s: Scope): void {
  if (!/^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/.test(s.repository) ||
      !Number.isSafeInteger(s.pull_request) || s.pull_request <= 0 ||
      !shaRE.test(s.base) || !shaRE.test(s.head) || s.base === s.head ||
      s.base_ref === s.head_ref || !s.purpose || s.purpose.length > 256 ||
      unsafe.test(s.purpose)) throw new Error("invalid or unpinned admission scope");
  for (const ref of [s.base_ref, s.head_ref]) {
    if (!/^[A-Za-z0-9][A-Za-z0-9_./-]{0,200}$/.test(ref))
      throw new Error("invalid branch reference");
    git(root, ["check-ref-format", "refs/heads/" + ref]);
  }
}
export function buildManifest(root: string, s: Scope): Manifest {
  validateScope(root, s);
  const object = (id: string, suffix: string) =>
    decode(git(root, ["rev-parse", "--verify", id + suffix])).trim();
  if (object(s.base, "^{commit}") !== s.base || object(s.head, "^{commit}") !== s.head)
    throw new Error("scope must reference exact commits");
  git(root, ["merge-base", "--is-ancestor", s.base, s.head]);
  const raw = decode(git(root, [
    "diff", "--raw", "-z", "--no-abbrev", "--no-renames", "--no-ext-diff",
    "--no-textconv", s.base, s.head, "--",
  ]));
  const fields = raw.split("\0");
  if (fields.pop() !== "" || fields.length === 0 || fields.length % 2 !== 0)
    throw new Error("empty or malformed tree diff");
  const changes: Change[] = [];
  const seen = new Set<string>();
  for (let i = 0; i < fields.length; i += 2) {
    const match = /^:([0-7]{6}) ([0-7]{6}) ([0-9a-f]{40}) ([0-9a-f]{40}) ([ADMT])$/.exec(fields[i]);
    const path = fields[i + 1];
    if (!match || !path || unsafe.test(path) || path.startsWith("/") ||
        path.split("/").some(p => p === "." || p === ".." || !p) || seen.has(path))
      throw new Error("unsafe or unsupported tree diff entry");
    seen.add(path);
    changes.push({ path, status: match[5], old_mode: match[1], new_mode: match[2],
      old_blob: match[3], new_blob: match[4] });
  }
  changes.sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  return {
    schema: 1, repository: s.repository, pull_request: s.pull_request,
    base_ref: s.base_ref, head_ref: s.head_ref, base: s.base, head: s.head,
    purpose: s.purpose, base_tree: object(s.base, "^{tree}"), head_tree: object(s.head, "^{tree}"),
    changes,
    dependency_manifests: changes.filter(c =>
      /(?:^|\/)(?:package\.json|bun\.lockb?|go\.(?:mod|sum|work|work\.sum)|Cargo\.(?:toml|lock)|pyproject\.toml|uv\.lock|requirements[^/]*\.txt)$/.test(c.path)
    ).map(c => c.path),
  };
}
export function canonical(m: Manifest): string {
  return JSON.stringify(m) + "\n";
}
export function digest(m: Manifest): string {
  return createHash("sha256").update(canonical(m)).digest("hex");
}
function outsideRepository(root: string, file: string, existing: boolean): string {
  const abs = resolve(file);
  const target = existing ? realpathSync(abs) : join(realpathSync(dirname(abs)), abs.split("/").pop()!);
  const repo = realpathSync(decode(git(root, ["rev-parse", "--show-toplevel"])).trim());
  const rel = relative(repo, target);
  if (!rel || (!rel.startsWith("../") && rel !== ".." && !isAbsolute(rel)))
    throw new Error("keys, trust anchors and admission packets must be outside the candidate worktree");
  return target;
}
function readBounded(file: string): string {
  const st = statSync(file);
  if (!st.isFile() || st.size > maxBytes) throw new Error("invalid admission input file");
  return decode(readFileSync(file));
}
export function signManifest(root: string, m: Manifest, key: string): Packet {
  const k = outsideRepository(root, key, true);
  const signature = decode(run("ssh-keygen", ["-Y", "sign", "-f", k, "-n", namespace], root, canonical(m)));
  if (!signature.startsWith("-----BEGIN SSH SIGNATURE-----") || signature.length > 16384)
    throw new Error("invalid SSH signature output");
  return { manifest: m, signature };
}
export function verifyPacket(root: string, expected: Scope, packet: Packet, trust: string): Manifest {
  const manifest = buildManifest(root, expected);
  if (!packet || Object.keys(packet).sort().join(",") !== "manifest,signature" ||
      canonical(packet.manifest) !== canonical(manifest) ||
      typeof packet.signature !== "string" || packet.signature.length > 16384 ||
      !packet.signature.startsWith("-----BEGIN SSH SIGNATURE-----"))
    throw new Error("admission manifest mismatch or malformed signature");
  const signer = outsideRepository(root, trust, true);
  const tmp = mkdtempSync(join(tmpdir(), "lattice-admission-"));
  try {
    const sig = join(tmp, "signature");
    writeFileSync(sig, packet.signature, { mode: 0o600, flag: "wx" });
    run("ssh-keygen", ["-Y", "verify", "-f", signer, "-I", principal,
      "-n", namespace, "-s", sig], root, canonical(manifest));
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
  return manifest;
}

// Live identity is checked by the CLI, not inferred from an untrusted PR body.
function checkLivePR(root: string, s: Scope): void {
  const p = JSON.parse(decode(run("gh", ["api", "repos/" + s.repository + "/pulls/" + s.pull_request], root)));
  if (p.number !== s.pull_request || p.state !== "open" ||
      p.base?.repo?.full_name !== s.repository || p.head?.repo?.full_name !== s.repository ||
      p.base?.ref !== s.base_ref || p.head?.ref !== s.head_ref ||
      p.base?.sha !== s.base || p.head?.sha !== s.head)
    throw new Error("live PR scope differs; fetch and review the new exact revision");
}
async function main(args: string[]): Promise<void> {
  const [action, ...flags] = args;
  if (!["inspect", "sign", "verify"].includes(action) || flags.length % 2 !== 0)
    throw new Error("usage: owner-admission.ts inspect|sign|verify --root DIR --repo OWNER/REPO --pr N --base-ref NAME --head-ref NAME --base SHA --head SHA --purpose TEXT [--key FILE --output FILE | --packet FILE --trust FILE]");
  const allowed = new Set(["root", "repo", "pr", "base-ref", "head-ref", "base", "head", "purpose",
    ...(action === "sign" ? ["key", "output"] : action === "verify" ? ["packet", "trust"] : [])]);
  const opts = new Map<string, string>();
  for (let i = 0; i < flags.length; i += 2) {
    const name = flags[i].replace(/^--/, "");
    if (flags[i] !== "--" + name || !allowed.has(name) || opts.has(name) || !flags[i + 1])
      throw new Error("unknown, duplicate or missing argument");
    opts.set(name, flags[i + 1]);
  }
  const get = (k: string) => { const v = opts.get(k); if (!v) throw new Error("missing --" + k); return v; };
  const root = realpathSync(get("root"));
  const s: Scope = { repository: get("repo"), pull_request: Number(get("pr")),
    base_ref: get("base-ref"), head_ref: get("head-ref"), base: get("base"),
    head: get("head"), purpose: get("purpose") };
  const m = buildManifest(root, s);
  checkLivePR(root, s);
  if (action === "inspect") { console.log(JSON.stringify(m, null, 2)); return; }
  if (action === "verify") {
    const packet = JSON.parse(readBounded(outsideRepository(root, get("packet"), true)));
    const verified = verifyPacket(root, s, packet, get("trust"));
    console.log(JSON.stringify({ status: "OWNER_SIGNATURE_VERIFIED", manifest_sha256: digest(verified),
      repository: s.repository, pull_request: s.pull_request, base: s.base, head: s.head,
      head_tree: verified.head_tree, paths: verified.changes.map(c => c.path),
      note: "Admission signature only; all verifier and CI gates still required." }, null, 2));
    return;
  }
  if (!process.stdin.isTTY || !process.stderr.isTTY)
    throw new Error("owner signing requires an interactive terminal");
  const key = get("key");
  const output = outsideRepository(root, get("output"), false);
  console.error(JSON.stringify(m, null, 2));
  console.error("Inspect the complete base-to-head diff independently before signing. Manifest SHA-256: " + digest(m));
  const rl = createInterface({ input: process.stdin, output: process.stderr });
  let answer: string;
  try { answer = await rl.question("Type APPROVE " + s.head + " to sign this exact revision: "); }
  finally { rl.close(); }
  if (answer !== "APPROVE " + s.head) throw new Error("owner approval declined");
  checkLivePR(root, s);
  const packet = signManifest(root, m, key);
  writeFileSync(output, JSON.stringify(packet, null, 2) + "\n", { flag: "wx", mode: 0o600 });
  console.log(JSON.stringify({ status: "OWNER_SIGNATURE_CREATED", manifest_sha256: digest(m), head: s.head, output }));
}
if (import.meta.main) {
  try { await main(process.argv.slice(2)); }
  catch (e) { console.error(String(e)); process.exitCode = 1; }
}
