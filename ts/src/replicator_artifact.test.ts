import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Part {
  name: string;
  value?: string;
  filename?: string;
  size?: number;
}

/** What the signature of a link covers besides its expiry. */
interface SignedDownload {
  version: string;
  sha256: string;
  method: string;
  disposition: string;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/replicator_artifact_v1.json", import.meta.url), "utf8"),
) as {
  artifacts: { id: string; body: JsonValue; binary_hex: string }[];
  invalid_artifacts: { id: string; body: JsonValue }[];
  unknown_kinds: { id: string; body: JsonValue; number: number }[];
  lists: { id: string; body: JsonValue; binary_hex: string }[];
  page_sizes: { page_size: number; limit: number | null }[];
  page_tokens: { id: string; issued_to: string | null; sent_by: string; status: number }[];
  uploads: { id: string; parts: Part[]; status: number }[];
  upload_access: {
    printers: string[];
    cases: {
      id: string;
      may_create: boolean;
      may_store_for: string[];
      printer_id: string | null;
      status: number;
    }[];
  };
  link_requests: {
    id: string;
    path_artifact_id: string;
    /** The kind and filename decide nothing. */
    stored: { kind: string; filename: string; content_type: string };
    storage_safe_inline: boolean;
    body: JsonValue;
    disposition: string | null;
    status: number;
  }[];
  links: { id: string; body: JsonValue; binary_hex: string }[];
  invalid_links: { id: string; body: JsonValue }[];
  link_use: {
    signed: SignedDownload & { expires_at: string };
    uses: { id: string; at: string; request: SignedDownload; ok: boolean }[];
  };
  storage_responses: {
    id: string;
    disposition: string;
    content_type: string;
    headers: Record<string, string>;
    ok: boolean;
  }[];
  access: {
    artifacts: { artifact_id: string; created_at: string }[];
    grants: Record<string, Record<string, string[]>>;
    lists: { caller: string; page_size: number; pages: string[][] }[];
    calls: { caller: string; call: string; artifact_id: string; status: number }[];
  };
  kinds: Record<string, number>;
  fields: Record<string, string[]>;
};

const { ArtifactKind, ArtifactSchema, ArtifactResponseSchema } = proto;
const { CreateDownloadLinkRequestSchema, DownloadLinkResponseSchema, ListArtifactsResponseSchema } = proto;

function isPlainBaseName(name: string): boolean {
  return (
    name !== "" &&
    new TextEncoder().encode(name).length <= 255 &&
    name !== "." &&
    name !== ".." &&
    !/[/\\\u0000-\u001f\u007f-\u009f]/.test(name)
  );
}

/** Checks the fields that an artifact and a link share. */
function objectProblem(m: proto.Artifact | proto.DownloadLinkResponse): string | undefined {
  if (!/^[0-9a-f]{64}$/.test(m.sha256)) return "sha256";
  if (m.version === "") return "no version";
  if (m.sizeBytes < 1n) return "size_bytes";
  if (m.contentType === "") return "no content_type";
  return undefined;
}

/** The rule of artifact.proto that an artifact breaks, if any. */
function artifactProblem(a: proto.Artifact): string | undefined {
  if (!/^art_.+$/.test(a.artifactId)) return "artifact_id";
  if (a.printerId === "") return "empty printer_id";
  if (a.kind === ArtifactKind.UNSPECIFIED) return "no kind";
  if (!isPlainBaseName(a.filename)) return "filename";
  if (!a.createdAt) return "no created_at";
  return objectProblem(a);
}

/** The only media types that a link may show in place. */
const inlineTypes = ["image/jpeg", "image/png", "video/mp4"];

// Query parameters of the signing schemes in the vectors: the storage's own, and a
// request presigned by an S3 provider. Every other parameter is refused, so a
// credential can't come along under any name.
const linkSchemes = [
  { required: ["signature"], optional: ["expires"] },
  {
    required: [
      "X-Amz-Algorithm",
      "X-Amz-Credential",
      "X-Amz-Date",
      "X-Amz-Expires",
      "X-Amz-SignedHeaders",
      "X-Amz-Signature",
    ],
    optional: [
      "X-Amz-Security-Token",
      "versionId",
      "response-content-type",
      "response-content-disposition",
      "response-cache-control",
    ],
  },
];

/** Whether a query is complete in one scheme and has nothing else. */
function isSignedQuery(query: URLSearchParams): boolean {
  const names = [...query.keys()];
  return linkSchemes.some(
    ({ required, optional }) =>
      required.every((name) => names.includes(name)) &&
      names.every((name) => required.includes(name) || optional.includes(name)) &&
      new Set(names).size === names.length &&
      [...query.values()].every((value) => value !== ""),
  );
}

function linkProblem(l: proto.DownloadLinkResponse): string | undefined {
  if (!/^https?:\/\/[^/]/.test(l.url)) return "url isn't absolute";
  const url = new URL(l.url);
  if (url.username !== "" || url.password !== "" || l.url.includes("#")) {
    return "url with user information or fragment";
  }
  if (!isSignedQuery(url.searchParams)) return "url isn't exactly one signed request";
  if (!l.expiresAt) return "no expires_at";
  return objectProblem(l);
}

describe("artifacts", () => {
  it.each(vectors.artifacts)("$id", ({ body, binary_hex }) => {
    const binary = toBinary(ArtifactResponseSchema, fromJson(ArtifactResponseSchema, body));
    expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
    const msg = fromBinary(ArtifactResponseSchema, binary);
    expect(proto.toWireJson(ArtifactResponseSchema, msg)).toEqual(body);
    expect(msg.artifact).toBeDefined();
    expect(msg.artifact && artifactProblem(msg.artifact)).toBeUndefined();
  });

  it.each(vectors.invalid_artifacts)("never $id", ({ body }) => {
    expect(artifactProblem(fromJson(ArtifactSchema, body))).toBeDefined();
  });

  it.each(vectors.unknown_kinds)("reads $id", ({ body, number }) => {
    const msg = proto.fromWireJson(ArtifactSchema, body);
    expect(msg.kind).toBe(number);
    expect(artifactProblem(msg)).toBeUndefined();
  });

  it.each(vectors.lists)("list: $id", ({ body, binary_hex }) => {
    const binary = toBinary(ListArtifactsResponseSchema, fromJson(ListArtifactsResponseSchema, body));
    expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
    expect(
      proto.toWireJson(ListArtifactsResponseSchema, fromBinary(ListArtifactsResponseSchema, binary)),
    ).toEqual(body);
  });
});

function uploadStatus(parts: Part[]): number {
  const seen = new Set<string>();
  for (const [i, p] of parts.entries()) {
    const last = i === parts.length - 1;
    if (seen.has(p.name)) return 400;
    seen.add(p.name);
    if (p.name === "kind" && !last) {
      // Neither an unknown kind nor UNSPECIFIED has a number above 0.
      if (!proto.ArtifactKindSchema.values.find((v) => v.name === p.value)?.number) return 400;
    } else if (p.name === "printer_id" && !last) {
      if (!p.value) return 400;
    } else if (p.name === "file" && last) {
      if (!p.size || !isPlainBaseName(p.filename ?? "")) return 400;
    } else {
      return 400;
    }
  }
  return seen.has("kind") && seen.has("file") ? 201 : 400;
}

it.each(vectors.uploads)("upload: $id", ({ parts, status }) => {
  expect(uploadStatus(parts)).toBe(status);
});

it.each(vectors.upload_access.cases)(
  "upload access: $id",
  ({ may_create, may_store_for, printer_id, status }) => {
    const printerOk =
      printer_id === null ||
      (vectors.upload_access.printers.includes(printer_id) && may_store_for.includes(printer_id));
    expect(!may_create ? 403 : printerOk ? 201 : 404).toBe(status);
  },
);

// The headers of the storage's answer to a link, not of Replicator's API.
it.each(vectors.storage_responses)("storage answers: $id", ({ disposition, content_type, headers, ok }) => {
  const common =
    headers["content-type"] === content_type &&
    headers["content-disposition"]?.split(";")[0] === disposition &&
    headers["cache-control"] === "private, no-store";
  const inlineOk = inlineTypes.includes(content_type) && headers["x-content-type-options"] === "nosniff";
  expect(common && (disposition !== "inline" || inlineOk)).toBe(ok);
});

describe("download links", () => {
  it.each(vectors.link_requests)("request: $id", (c) => {
    const { path_artifact_id, body, disposition, status } = c;
    const req = fromJson(CreateDownloadLinkRequestSchema, body);
    expect(proto.toWireJson(CreateDownloadLinkRequestSchema, req)).toEqual(body);
    const wanted = req.disposition ?? "attachment";
    const ok =
      (req.artifactId === "" || req.artifactId === path_artifact_id) &&
      (wanted === "attachment" ||
        (wanted === "inline" && c.storage_safe_inline && inlineTypes.includes(c.stored.content_type)));
    expect(ok ? 200 : 400).toBe(status);
    expect(ok ? wanted : null).toBe(disposition);
  });

  it.each(vectors.links)("$id", ({ body, binary_hex }) => {
    const binary = toBinary(DownloadLinkResponseSchema, fromJson(DownloadLinkResponseSchema, body));
    expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
    const msg = fromBinary(DownloadLinkResponseSchema, binary);
    expect(proto.toWireJson(DownloadLinkResponseSchema, msg)).toEqual(body);
    expect(linkProblem(msg)).toBeUndefined();
  });

  it.each(vectors.invalid_links)("never $id", ({ body }) => {
    expect(linkProblem(fromJson(DownloadLinkResponseSchema, body))).toBeDefined();
  });

  it.each(vectors.link_use.uses)("use: $id", ({ at, request, ok }) => {
    const { expires_at, ...signed } = vectors.link_use.signed;
    const same = (Object.keys(signed) as (keyof SignedDownload)[]).every((k) => request[k] === signed[k]);
    expect(same && Date.parse(at) < Date.parse(expires_at)).toBe(ok);
  });
});

function pageLimit(size: number): number | null {
  if (size < 0 || size > 200) return null;
  return size === 0 ? 50 : size;
}

describe("artifact access", () => {
  const { artifacts, grants, lists, calls } = vectors.access;
  /** Artifacts that exist and that the caller has the permission for, in the order of the list. */
  const allowed = (caller: string, permission: string) =>
    [...artifacts]
      .sort(
        (a, b) =>
          Date.parse(b.created_at) - Date.parse(a.created_at) || (a.artifact_id < b.artifact_id ? -1 : 1),
      )
      .map((a) => a.artifact_id)
      .filter((id) => (grants[caller]?.[permission] ?? []).includes(id));

  it.each(vectors.page_sizes)("page_size $page_size", ({ page_size, limit }) => {
    expect(pageLimit(page_size)).toBe(limit);
  });

  it.each(vectors.page_tokens)("$id", ({ issued_to, sent_by, status }) => {
    expect(issued_to === sent_by ? 200 : 400).toBe(status);
  });

  it.each(lists)("list of $caller by $page_size", ({ caller, page_size, pages }) => {
    const ids = allowed(caller, "read");
    const limit = pageLimit(page_size) ?? 0;
    const got: string[][] = [];
    do got.push(ids.splice(0, limit));
    while (ids.length > 0);
    expect(got).toEqual(pages);
  });

  it.each(calls)("$caller: $call $artifact_id", ({ caller, call, artifact_id, status }) => {
    let want = call === "delete" ? 204 : 200;
    if (!allowed(caller, "read").includes(artifact_id)) want = 404;
    else if (call === "delete" && !allowed(caller, "delete").includes(artifact_id)) want = 403;
    expect(want).toBe(status);
  });
});

// No control, live camera, storage usage, storage path or credential gets in
// unnoticed.
it("has only the known kinds and fields in artifact.proto", () => {
  const file = proto.file_workfort_replicator_v1_artifact;
  expect(file.services).toEqual([]);
  expect(file.enums.map((e) => e.name)).toEqual(["ArtifactKind"]);
  expect(
    Object.fromEntries(proto.ArtifactKindSchema.values.map((v) => [v.name, v.number])),
  ).toEqual(vectors.kinds);
  expect(
    Object.fromEntries(file.messages.map((m) => [m.name, m.fields.map((f) => f.name)])),
  ).toEqual(vectors.fields);
});
