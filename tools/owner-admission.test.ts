import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { buildManifest, canonical, digest, signManifest, verifyPacket, type Scope, type Packet } from "./owner-admission";

let sandbox: string, root: string, key: string, trust: string, wrongTrust: string, scope: Scope, packet: Packet;
function cmd(command: string, args: string[], cwd: string) {
  const r = spawnSync(command, args, { cwd, encoding: "utf8" });
  if (r.status !== 0 || r.error) throw new Error(command + ": " + r.stderr);
  return r.stdout.trim();
}
const git = (...a: string[]) => cmd("git", a, root);
beforeAll(() => {
  sandbox = mkdtempSync(join(tmpdir(), "lattice-admission-test-"));
  root = join(sandbox, "repo");
  mkdirSync(root);
  git("init", "-q");
  git("config", "user.name", "Lattice test");
  git("config", "user.email", "lattice@example.invalid");
  git("config", "commit.gpgsign", "false");
  git("config", "core.filemode", "true");
  writeFileSync(join(root, "guard.sh"), "echo baseline\n", { mode: 0o644 });
  git("add", ".");
  git("commit", "-qm", "base");
  const base = git("rev-parse", "HEAD");
  chmodSync(join(root, "guard.sh"), 0o755);
  writeFileSync(join(root, "go.mod"), "module example.invalid/test\n");
  git("add", ".");
  git("commit", "-qm", "owner change");
  const head = git("rev-parse", "HEAD");
  scope = { repository: "owner/project", pull_request: 7, base_ref: "main", head_ref: "work",
    base, head, purpose: "approved migration" };
  key = join(sandbox, "owner");
  const wrong = join(sandbox, "wrong");
  cmd("ssh-keygen", ["-q", "-t", "ed25519", "-N", "", "-f", key], sandbox);
  cmd("ssh-keygen", ["-q", "-t", "ed25519", "-N", "", "-f", wrong], sandbox);
  trust = join(sandbox, "allowed_signers");
  wrongTrust = join(sandbox, "wrong_signers");
  writeFileSync(trust, "lattice-owner " + readFileSync(key + ".pub", "utf8"));
  writeFileSync(wrongTrust, "lattice-owner " + readFileSync(wrong + ".pub", "utf8"));
  packet = signManifest(root, buildManifest(root, scope), key);
});
afterAll(() => { if (sandbox) rmSync(sandbox, { recursive: true, force: true }); });

describe("owner admission signatures", () => {
  test("exact signed scope, mode-only change and dependency manifest", () => {
    const m = verifyPacket(root, scope, packet, trust);
    expect(m.changes.map(x => x.path)).toEqual(["go.mod", "guard.sh"]);
    expect(m.changes[1].old_mode).toBe("100644");
    expect(m.changes[1].new_mode).toBe("100755");
    expect(m.changes[1].old_blob).toBe(m.changes[1].new_blob);
    expect(m.dependency_manifests).toEqual(["go.mod"]);
    expect(digest(m)).toBe(digest(buildManifest(root, scope)));
  });
  test("wrong signing key fails", () => {
    expect(() => verifyPacket(root, scope, packet, wrongTrust)).toThrow();
  });
  test("cross-repository, PR, branch and purpose replay fail", () => {
    for (const delta of [{ repository: "owner/other" }, { pull_request: 8 },
      { head_ref: "other" }, { base_ref: "other" }, { purpose: "different" }])
      expect(() => verifyPacket(root, { ...scope, ...delta }, packet, trust)).toThrow();
  });
  test("path, mode, blob and tree tampering fail", () => {
    for (const change of [
      { changes: packet.manifest.changes.slice(1) },
      { changes: packet.manifest.changes.map(c => ({ ...c, new_mode: "100644" })) },
      { changes: packet.manifest.changes.map(c => ({ ...c, new_blob: "0".repeat(40) })) },
      { head_tree: "0".repeat(40) },
      { dependency_manifests: [] },
    ]) expect(() => verifyPacket(root, scope, { ...packet, manifest: { ...packet.manifest, ...change } }, trust)).toThrow();
  });
  test("forgery after valid scope change fails even when manifest matches", () => {
    const changed = { ...scope, purpose: "forged approval" };
    expect(() => verifyPacket(root, changed, { ...packet, manifest: buildManifest(root, changed) }, trust)).toThrow();
  });
  test("missing and malformed signatures fail", () => {
    for (const signature of ["", "-----BEGIN SSH SIGNATURE-----\ninvalid\n"])
      expect(() => verifyPacket(root, scope, { ...packet, signature }, trust)).toThrow();
  });
  test("candidate-controlled trust anchor is rejected", () => {
    const file = join(root, "allowed_signers");
    writeFileSync(file, readFileSync(trust));
    try { expect(() => verifyPacket(root, scope, packet, file)).toThrow(); }
    finally { rmSync(file); }
  });
  test("new head invalidates approval", () => {
    writeFileSync(join(root, "extra"), "new");
    git("add", ".");
    git("commit", "-qm", "new head");
    const updated = { ...scope, head: git("rev-parse", "HEAD") };
    expect(() => verifyPacket(root, updated, packet, trust)).toThrow();
    expect(() => verifyPacket(root, scope, packet, trust)).not.toThrow(); // offline exact object; CLI checks live PR
  });
  test("same commit, abbreviated SHA and nonancestor base fail", () => {
    expect(() => buildManifest(root, { ...scope, head: scope.base })).toThrow();
    expect(() => buildManifest(root, { ...scope, head: scope.head.slice(0, 7) })).toThrow();
    expect(() => buildManifest(root, { ...scope, base: scope.head, head: scope.base })).toThrow();
  });
  test("canonical payload includes full tree identities", () => {
    const m = buildManifest(root, scope);
    expect(canonical(m)).toContain(m.base_tree);
    expect(canonical(m)).toContain(m.head_tree);
  });
});
