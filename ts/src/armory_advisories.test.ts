import { fromBinary, fromJson, toBinary, toJson, type DescMessage, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vectors {
  feeds: { id: string; body: JsonObject }[];
  newer_feed: JsonObject;
  matches: {
    id: string;
    feed: string;
    installation: { entry_digest?: string; content_digests: string[] };
    result: string[] | null;
  }[];
  bodies: { id: string; type: string; body: JsonObject }[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/armory_advisories_v1.json", import.meta.url), "utf8"),
) as Vectors;

/** Reads a body, refusing unknown keys, also through the binary format. */
const read = <D extends DescMessage>(schema: D, body: JsonValue) =>
  fromBinary(schema, toBinary(schema, fromJson(schema, body)));

const readFeed = (body: JsonObject) => proto.fromWireJsonString(proto.AdvisoryFeedSchema, JSON.stringify(body));

/** What a Fort does locally. null: the installation is unknown. */
function match(feed: proto.AdvisoryFeed, entryDigest: string | undefined, content: string[]): string[] | null {
  if (entryDigest === undefined && content.length === 0) return null;
  return feed.advisories
    .filter(
      (advisory) =>
        advisory.status !== proto.AdvisoryStatus.WITHDRAWN &&
        ((entryDigest !== undefined && advisory.affectedEntryDigests.includes(entryDigest)) ||
          content.some((digest) => advisory.affectedContentDigests.includes(digest))),
    )
    .map((advisory) => advisory.advisoryId);
}

describe("advisories.json", () => {
  it.each(vectors.feeds)("keeps $id", ({ body }) => {
    const feed = read(proto.AdvisoryFeedSchema, body);
    expect(toJson(proto.AdvisoryFeedSchema, feed, { useProtoFieldName: true, alwaysEmitImplicit: true })).toEqual(body);
    expect(feed.schemaVersion).toBe(1);
  });

  it.each(vectors.matches)("matches locally: $id", ({ feed, installation, result }) => {
    const body = feed === "newer" ? vectors.newer_feed : vectors.feeds.find(({ id }) => id === feed)!.body;
    expect(match(readFeed(body), installation.entry_digest, installation.content_digests)).toEqual(result);
  });

  it("keeps the feed when a newer Armory adds values", () => {
    expect(() => fromJson(proto.AdvisoryFeedSchema, vectors.newer_feed)).toThrow();
    const [first, second] = readFeed(vectors.newer_feed).advisories;
    expect([first?.status, first?.entryKind, first?.severity]).toEqual([0, 0, 0]);
    expect(second?.status).toBe(proto.AdvisoryStatus.ACTIVE);
  });
});

describe("accounts and watchlists", () => {
  const schemas = new Map<string, DescMessage>(
    [
      proto.MeResponseSchema,
      proto.AddAdminRequestSchema,
      proto.RemoveAdminRequestSchema,
      proto.TransferAppOwnerRequestSchema,
      proto.BlockPublisherRequestSchema,
      proto.UnblockPublisherRequestSchema,
      proto.ListAdminsResponseSchema,
      proto.ListBlockedPublishersResponseSchema,
      proto.SubmissionResponseSchema,
      proto.ListAuditLogResponseSchema,
      proto.AppDetailSchema,
      proto.CatalogWorkflowDetailSchema,
      proto.WatchEntryRequestSchema,
      proto.UnwatchEntryRequestSchema,
      proto.ListWatchlistResponseSchema,
    ].map((schema) => [schema.typeName, schema]),
  );

  it.each(vectors.bodies)("keeps $id", ({ type, body }) => {
    const schema = schemas.get(type)!;
    const message = read(schema, body);
    expect(proto.toWireJson(schema, message)).toEqual(body);
    expect(toJson(schema, message)).toEqual(body);
  });

  it("reads a user without a GitHub identity as 0, which is no user", () => {
    const { user } = read(proto.MeResponseSchema, vectors.bodies.find(({ id }) => id === "me")!.body);
    expect([user?.githubUserId, user?.githubLogin]).toEqual([0n, ""]);
    expect(user?.account?.key?.subject).toBe("5f0c8a7e-user");
  });
});
