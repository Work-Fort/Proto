import { create, equals, fromJson, type DescMessage, type JsonObject, type Message } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Repo {
  id: string;
  default_branch: string;
  refs: Record<string, string>;
}
interface Entry {
  name: string;
  mode: string;
  oid: string;
}
interface Blob {
  size_bytes: number;
  fill?: string;
  tail: string;
}
interface Call {
  route: string;
  state: string;
  caller: string;
  grants: string[];
  request?: JsonObject;
  status: number;
  type: string;
  body: JsonObject;
}
interface Cursor {
  repo_id: string;
  commit_sha: string;
  path_bytes: string;
  after: number;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/combine_revision_read.json", import.meta.url), "utf8"),
) as {
  cache_control: string;
  page_limits: { limit: number; entries: number }[];
  windows: { total: number; offset: number; max_bytes: number; status: number; length?: number; eof?: boolean }[];
  errors: { status: number; body: { code: string; error: string } }[];
  world: {
    limits: { scanned_entries: number; scanned_bytes: number };
    states: Record<string, Record<string, Repo>>;
    commits: Record<string, { tree: string; parents: string[] }>;
    trees: Record<string, Entry[]>;
    blobs: Record<string, Blob>;
    page_tokens: Record<string, Cursor>;
  };
  sequences: { id: string; calls: Call[] }[];
};
const { world } = vectors;

/** A refusal with a code of ApiError. */
class Refused extends Error {}
const refuse = (code: string): never => {
  throw new Refused(code);
};

// Bytes are compared as latin1 strings: one character per byte.
const latin1 = (b: Uint8Array) => Buffer.from(b).toString("latin1");
const bytes = (s: string) => Uint8Array.from(Buffer.from(s, "latin1"));
const fromBase64 = (s: string) => Buffer.from(s, "base64").toString("latin1");
const display = (s: string) => new TextDecoder("utf-8", { ignoreBOM: true }).decode(bytes(s));

/** Decodes a query value once. Invalid UTF-8 is refused, never replaced. */
function decode(s: string): string {
  const raw = s.replaceAll("+", " ").replace(/%([0-9a-fA-F]{2})/g, (_, hex) => String.fromCharCode(parseInt(hex, 16)));
  try {
    return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes(raw));
  } catch {
    return refuse("invalid_request");
  }
}

const sha = /^[0-9a-f]{40}$/;
const invalidRef = /^[-/.]|[/.]$|\/\/|\/\.|\.\.|@\{|^@$|[\x00-\x20\x7f~^:?*[\\]|\.lock(\/|$)/;
const params: Record<string, string[]> = {
  resolve: ["ref"],
  tree: ["repo_id", "path", "path_bytes", "limit", "page_token"],
  file: ["repo_id", "path", "path_bytes", "offset_bytes", "max_bytes"],
};

function parse(route: string) {
  const [target, query = ""] = route.split("?");
  const m = /^GET \/api\/v1\/repos\/(.+)\/revisions\/(?:(resolve)|([^/]+)\/(tree|file))$/.exec(target)!;
  const [repo, commitSha, op] = [m[1], m[3], m[2] ?? m[4]];
  const q: Record<string, string> = {};
  for (const pair of query.split("&").filter(Boolean)) {
    const [name, value = ""] = pair.split("=");
    if (!params[op].includes(name) || name in q) refuse("invalid_request");
    q[name] = decode(value);
  }
  if (op === "resolve") {
    if (invalidRef.test(q.ref ?? "")) refuse("invalid_request");
    return create(proto.ResolveRevisionRequestSchema, { repo, ref: q.ref });
  }
  const number = (name: string, max: bigint) => {
    const n = /^-?\d+$/.test(q[name] ?? "0") ? BigInt(q[name] ?? "0") : -1n;
    return n < 0n || n > max ? refuse("invalid_request") : n;
  };
  // Both keys are refused even when empty: the message can't tell that any more.
  if ("path" in q && "path_bytes" in q) refuse("invalid_request");
  const encoded = q.path_bytes ?? "";
  const pathBytes = Buffer.from(encoded, "base64url");
  if (pathBytes.toString("base64url") !== encoded) refuse("invalid_request");
  const path = q.path ? Buffer.from(q.path, "utf8").toString("latin1") : latin1(pathBytes);
  if (
    !sha.test(commitSha) ||
    !q.repo_id ||
    path.length > 4096 ||
    path.includes("\0") ||
    (path !== "" && path.split("/").some((name) => ["", ".", ".."].includes(name)))
  ) {
    refuse("invalid_request");
  }
  const common = { repo, repoId: q.repo_id, commitSha, path: q.path, pathBytes: Uint8Array.from(pathBytes) };
  const int32 = 2n ** 31n - 1n;
  if (op === "tree") {
    const limit = Number(number("limit", int32));
    return create(proto.ListRevisionTreeRequestSchema, { ...common, limit, pageToken: q.page_token });
  }
  if (path === "") refuse("invalid_request");
  return create(proto.ReadRevisionFileRequestSchema, {
    ...common,
    offsetBytes: number("offset_bytes", 2n ** 63n - 1n),
    maxBytes: Number(number("max_bytes", int32)),
  });
}

const pageLimit = (limit: number) => Math.min(limit || 200, 500);

/** The length of the window that a read gives. */
function windowLength(total: bigint, offset: bigint, maxBytes: number, scanCap: number): number {
  if (offset > total) refuse("invalid_request");
  const rest = total - offset;
  const wanted = BigInt(Math.min(maxBytes || 65536, 262144));
  const length = rest < wanted ? rest : wanted;
  // The end of the file needs no content.
  if (length > 0n && offset + length > BigInt(scanCap)) refuse("limit_exceeded");
  return Number(length);
}

function content(b: Blob, from: number, to: number): string {
  const tail = fromBase64(b.tail);
  const start = b.size_bytes - tail.length;
  const fill = (b.fill ?? "").repeat(Math.max(0, Math.min(to, start) - from));
  return fill + tail.slice(Math.max(0, from - start), Math.max(0, to - start));
}

function reachable(repo: Repo, commit: string): boolean {
  const todo = Object.values(repo.refs);
  for (let c = todo.pop(); c !== undefined; c = todo.pop()) {
    if (c === commit) return true;
    todo.push(...(world.commits[c]?.parents ?? []));
  }
  return false;
}

/** Walks to a path and counts the entries it reads. */
function find(commit: string, path: string) {
  let entry: Entry = { name: "", mode: "040000", oid: world.commits[commit].tree };
  let scanned = 0;
  for (const name of path === "" ? [] : path.split("/")) {
    if (entry.mode !== "040000") refuse("path_not_found");
    let found: Entry | undefined;
    for (const child of world.trees[entry.oid]) {
      if (++scanned > world.limits.scanned_entries) refuse("limit_exceeded");
      if (fromBase64(child.name) === name) {
        found = child;
        break;
      }
    }
    entry = found ?? refuse("path_not_found");
  }
  return { entry, scanned };
}

const kinds: Record<string, proto.RevisionTreeEntryKind> = {
  "100644": proto.RevisionTreeEntryKind.FILE,
  "100755": proto.RevisionTreeEntryKind.EXECUTABLE,
  "040000": proto.RevisionTreeEntryKind.DIRECTORY,
  "120000": proto.RevisionTreeEntryKind.SYMLINK,
  "160000": proto.RevisionTreeEntryKind.SUBMODULE,
};

const exact = (r: { path: string; pathBytes: Uint8Array }) =>
  r.path ? Buffer.from(r.path, "utf8").toString("latin1") : latin1(r.pathBytes);

function resolve(repo: Repo, r: proto.ResolveRevisionRequest) {
  let ref = "";
  let commitSha: string | undefined;
  if (sha.test(r.ref)) {
    if (reachable(repo, r.ref)) commitSha = r.ref;
  } else {
    const name = r.ref || repo.default_branch;
    const names = name.startsWith("refs/") ? [name] : [`refs/heads/${name}`, `refs/tags/${name}`];
    ref = names.find((n) => repo.refs[n]) ?? "";
    commitSha = repo.refs[ref];
  }
  if (!commitSha) return refuse("revision_not_found");
  const treeSha = world.commits[commitSha].tree;
  return create(proto.ResolveRevisionResponseSchema, { repoId: repo.id, repo: r.repo, ref, commitSha, treeSha });
}

function list(r: proto.ListRevisionTreeRequest) {
  const path = exact(r);
  const bound = (c: Cursor) =>
    c.repo_id === r.repoId && c.commit_sha === r.commitSha && fromBase64(c.path_bytes) === path;
  let start = 0;
  if (r.pageToken) {
    const cursor = world.page_tokens[r.pageToken];
    start = cursor && bound(cursor) ? cursor.after : refuse("invalid_request");
  }
  const { entry: dir, scanned } = find(r.commitSha, path);
  if (dir.mode !== "040000") refuse("not_a_directory");
  const entries = world.trees[dir.oid];
  const readable = Math.min(entries.length, world.limits.scanned_entries - scanned);
  if (start > readable) refuse("limit_exceeded");
  const end = Math.min(start + pageLimit(r.limit), readable);
  const next = Object.entries(world.page_tokens).find(([, c]) => bound(c) && c.after === end)?.[0];
  return create(proto.ListRevisionTreeResponseSchema, {
    repoId: r.repoId,
    commitSha: r.commitSha,
    treeSha: world.commits[r.commitSha].tree,
    path: display(path),
    pathBytes: bytes(path),
    nextPageToken: end < readable ? next : "",
    truncated: end === readable && readable < entries.length,
    entries: entries.slice(start, end).map((e) => {
      const name = fromBase64(e.name);
      const full = path === "" ? name : `${path}/${name}`;
      const isBlob = !["040000", "160000"].includes(e.mode);
      return {
        path: display(full),
        name: display(name),
        kind: kinds[e.mode],
        mode: e.mode,
        oid: e.oid,
        sizeBytes: isBlob ? BigInt(world.blobs[e.oid].size_bytes) : undefined,
        pathBytes: bytes(full),
        nameBytes: bytes(name),
      };
    }),
  });
}

function read(r: proto.ReadRevisionFileRequest) {
  const path = exact(r);
  const { entry } = find(r.commitSha, path);
  if (!["100644", "100755"].includes(entry.mode)) refuse("not_a_file");
  const blob = world.blobs[entry.oid];
  const total = BigInt(blob.size_bytes);
  const length = windowLength(total, r.offsetBytes, r.maxBytes, world.limits.scanned_bytes);
  const offset = Number(r.offsetBytes);
  return create(proto.ReadRevisionFileResponseSchema, {
    repoId: r.repoId,
    commitSha: r.commitSha,
    path: display(path),
    pathBytes: bytes(path),
    blobOid: entry.oid,
    totalSizeBytes: total,
    offsetBytes: r.offsetBytes,
    content: bytes(content(blob, offset, offset + length)),
    eof: offset + length === blob.size_bytes,
    isBinary: content(blob, 0, Math.min(blob.size_bytes, 8000)).includes("\0"),
  });
}

/** Answers like Combine, by the rules in revision_read.proto. */
function answer(c: Call, cache: Map<string, Message>): Message {
  if (!c.caller) refuse("unauthenticated");
  const r = parse(c.route);
  const repo = world.states[c.state][r.repo] ?? refuse("not_found");
  if (!c.grants.some((g) => g.endsWith(`:${r.repo}`))) refuse("not_found");
  if ("repoId" in r && r.repoId !== repo.id) refuse("not_found");
  if (!c.grants.includes(`repo:read:${r.repo}`)) refuse("forbidden");
  if (r.$typeName === "workfort.combine.v1.ResolveRevisionRequest") return resolve(repo, r);
  if (!reachable(repo, r.commitSha)) refuse("revision_not_found");
  // Only now the cache, whose key has no caller.
  const body =
    cache.get(c.route) ?? (r.$typeName === "workfort.combine.v1.ListRevisionTreeRequest" ? list(r) : read(r));
  cache.set(c.route, body);
  return body;
}

const schemas = new Map<string, DescMessage>(
  [
    proto.ResolveRevisionRequestSchema,
    proto.ResolveRevisionResponseSchema,
    proto.ListRevisionTreeRequestSchema,
    proto.ListRevisionTreeResponseSchema,
    proto.ReadRevisionFileRequestSchema,
    proto.ReadRevisionFileResponseSchema,
    proto.ApiErrorSchema,
  ].map((s) => [s.typeName, s]),
);

/** Reads a body strictly and checks that it stays the same on the wire. */
function check(type: string, body: JsonObject): Message {
  const desc = schemas.get(type)!;
  const message = fromJson(desc, body);
  expect(proto.toWireJson(desc, message)).toEqual(body);
  return message;
}

function outcome(f: () => Message): { status: number; body: Message } {
  try {
    return { status: 200, body: f() };
  } catch (e) {
    if (!(e instanceof Refused)) throw e;
    // One body per code: the text can't tell cases apart either.
    const { status, body } = vectors.errors.find((v) => v.body.code === e.message)!;
    return { status, body: create(proto.ApiErrorSchema, body) };
  }
}

describe("combine revision read vectors", () => {
  it.each(vectors.sequences)("$id", ({ calls }) => {
    const cache = new Map<string, Message>();
    calls.forEach((c, i) => {
      const at = `call ${i} ${c.route.slice(0, 200)}`;
      const want = check(c.type, c.body);
      const got = outcome(() => answer(c, cache));
      expect(got.status, at).toBe(c.status);
      expect(got.body.$typeName, at).toBe(c.type);
      const desc = schemas.get(c.type)!;
      expect(proto.toWireJson(desc, got.body), at).toEqual(c.body);
      expect(equals(desc, got.body, want), at).toBe(true);
      if (!c.request || c.body.code === "invalid_request") return;
      if (!c.caller) return;
      const request = parse(c.route);
      expect(proto.toWireJson(schemas.get(request.$typeName)!, request), at).toEqual(c.request);
    });
  });

  it("has a call for every code", () => {
    const seen = new Set(vectors.sequences.flatMap((s) => s.calls).map((c) => c.body.code));
    const missing = vectors.errors.map((e) => e.body.code).filter((code) => !seen.has(code));
    expect(missing).toEqual(["timeout", "internal"]);
  });

  it("is never stored by a shared or browser cache", () => {
    expect(vectors.cache_control).toBe("private, no-store");
  });

  it.each(vectors.page_limits)("limit $limit gives $entries entries", ({ limit, entries }) => {
    expect(pageLimit(limit)).toBe(entries);
  });

  it.each(vectors.windows)("window $offset+$max_bytes of $total", (w) => {
    let length = 0;
    const got = outcome(() => {
      length = windowLength(BigInt(w.total), BigInt(w.offset), w.max_bytes, 16 * 1024 * 1024);
      return create(proto.ReadRevisionFileResponseSchema);
    });
    expect(got.status).toBe(w.status);
    expect(length).toBe(w.length ?? 0);
    if (w.status === 200) expect(w.offset + length === w.total).toBe(w.eof);
  });

  it("keeps an empty file apart from a directory", () => {
    const desc = proto.RevisionTreeEntrySchema;
    expect(proto.toWireJson(desc, create(desc, { sizeBytes: 0n }))).toEqual({ size_bytes: "0" });
    expect(proto.toWireJson(desc, create(desc))).toEqual({});
  });
});
