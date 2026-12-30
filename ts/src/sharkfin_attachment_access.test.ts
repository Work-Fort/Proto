import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Pair {
  issuer: string;
  subject: string;
}
interface Rule {
  allow: string[];
  deny: string[];
}
interface Identity {
  id: string;
  username: string;
  sign_ins: Pair[];
  deactivated?: boolean;
}
interface Fort {
  issuers: { issuer: string; prefix: string }[];
  identities: Identity[];
  policy_groups: Record<string, string[]>;
  teams: Record<string, string[]>;
  history: Rule;
  channels: { id: string; kind: string; members: string[]; read: Rule }[];
  attachments: { id: string; status: string; uploader: string; channel?: string }[];
}

const vectors = JSON.parse(
  readFileSync(
    new URL("../../contract-tests/sharkfin_attachment_check_access.json", import.meta.url),
    "utf8",
  ),
) as {
  requests: { id: string; body: { issuer: string; subject: string }; binary_hex: string }[];
  responses: { allowed: boolean; body: JsonValue; binary_hex: string }[];
  invalid_requests: { id: string; body: JsonValue }[];
  callers: {
    id: string;
    type: string | null;
    grants: string[];
    additional_issuer?: boolean;
    status: number;
  }[];
  fort: Fort;
  checks: (Pair & { id: string; attachment_id: string; directory: string; allowed: boolean })[];
  caller_reads: { id: string; status: number | null; body: string; allowed: boolean }[];
};

const requestSchema = proto.CheckAttachmentAccessRequestSchema;
const responseSchema = proto.CheckAttachmentAccessResponseSchema;

function readRequest(body: JsonValue) {
  const msg = fromJson(requestSchema, body); // refuses unknown fields
  for (const s of [msg.issuer, msg.subject]) {
    if (s === "" || /[\p{Cc}\ufffd]/u.test(s)) throw new Error("empty, or control or invalid characters");
  }
  return msg;
}

describe("attachment access check bodies", () => {
  it.each(vectors.requests)("$id", ({ body, binary_hex }) => {
    const binary = toBinary(requestSchema, readRequest(body));
    expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
    const msg = fromBinary(requestSchema, binary);
    expect(msg.issuer).toBe(body.issuer);
    expect(msg.subject).toBe(body.subject);
    expect(proto.toWireJson(requestSchema, msg)).toEqual(body);
  });

  it.each(vectors.responses)("allowed $allowed", ({ allowed, body, binary_hex }) => {
    const binary = toBinary(responseSchema, fromJson(responseSchema, body));
    expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
    const msg = fromBinary(responseSchema, binary);
    expect(msg.allowed).toBe(allowed);
    expect(proto.toWireJson(responseSchema, msg)).toEqual(body);
  });

  it.each(vectors.invalid_requests)("refuses $id", ({ body }) => {
    expect(() => readRequest(body)).toThrow();
  });

  it("answers with nothing but allowed", () => {
    expect(responseSchema.fields.map((f) => f.name)).toEqual(["allowed"]);
  });
});

describe("attachment access check callers", () => {
  it.each(vectors.callers)("$id", ({ type, grants, additional_issuer, status }) => {
    const service = type === "service" && !additional_issuer;
    const granted = grants.includes("sharkfin:attachments:check_access");
    expect(status).toBe(type === null ? 401 : service && granted ? 200 : 403);
  });
});

/** The active identity that only this pair can sign in as. */
function identify(fort: Fort, { issuer, subject }: Pair): Identity | undefined {
  const [primary, ...additional] = fort.issuers;
  const at = fort.issuers.find((i) => i.issuer === issuer);
  if (!at) return undefined;
  if (at === primary && additional.some((i) => subject.startsWith(i.prefix))) return undefined;
  const found = fort.identities.find((i) => i.id === at.prefix + subject);
  if (!found || found.deactivated || found.sign_ins.length !== 1) return undefined;
  const [pair] = found.sign_ins;
  return pair?.issuer === issuer && pair.subject === subject ? found : undefined;
}

/** Whether a principal covers the person; undefined when that isn't known. */
function matches(fort: Fort, principal: string, who: Identity, directory: boolean): boolean | undefined {
  if (principal === "*") return true;
  const colon = principal.indexOf(":");
  const name = principal.slice(colon + 1);
  switch (principal.slice(0, colon)) {
    case "user":
      return name === who.username;
    case "team":
      return directory ? (fort.teams[name] ?? []).includes(who.id) : undefined;
    case "group":
      // The person's token could add the group, so not being listed proves nothing.
      return fort.policy_groups[name]?.includes(who.username) ? true : undefined;
    default:
      return undefined;
  }
}

function passes(fort: Fort, rule: Rule, who: Identity, directory: boolean): boolean {
  return (
    rule.deny.every((p) => matches(fort, p, who, directory) === false) &&
    rule.allow.some((p) => matches(fort, p, who, directory) === true)
  );
}

function mayReadBytes(fort: Fort, pair: Pair, id: string, directory: boolean): boolean {
  const who = identify(fort, pair);
  if (!who || !passes(fort, fort.history, who, directory)) return false;
  const attachment = fort.attachments.find((a) => a.id === id);
  if (attachment?.status === "pending") return attachment.uploader === who.id;
  if (attachment?.status !== "attached") return false;
  const channel = fort.channels.find((c) => c.id === attachment.channel);
  return (
    channel !== undefined &&
    passes(fort, channel.read, who, directory) &&
    (channel.kind === "public" || channel.members.includes(who.id))
  );
}

describe("attachment access check decisions", () => {
  it.each(vectors.checks)("$id", ({ issuer, subject, attachment_id, directory, allowed }) => {
    const got = mayReadBytes(vectors.fort, { issuer, subject }, attachment_id, directory === "current");
    expect(got).toBe(allowed);
  });
});

describe("attachment access check answers", () => {
  it.each(vectors.caller_reads)("$id", ({ status, body, allowed }) => {
    let got = false;
    try {
      got =
        status === 200 &&
        fromJson(responseSchema, JSON.parse(body) as JsonValue, { ignoreUnknownFields: true }).allowed;
    } catch {
      // Unreadable is a no.
    }
    expect(got).toBe(allowed);
  });
});
