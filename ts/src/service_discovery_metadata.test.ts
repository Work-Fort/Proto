import { create, fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vectors {
  known_icons: string[];
  propagation: { id: string; project_id?: string; manifest: JsonValue; entry: JsonValue }[];
  icons: { icon: string; valid: boolean; shown: string }[];
  lookups: { id: string; ref: string; services: JsonValue[]; service: string | null }[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/service_discovery_metadata.json", import.meta.url), "utf8"),
) as Vectors;

const entityPrefix = /^[a-z][a-z0-9]{0,30}_$/;
const iconKey = /^[a-z][a-z0-9-]{0,31}$/;

/** What Pylon copies from a manifest, as service.proto documents it. */
function propagate(manifest: proto.ServiceManifest, projectId?: string) {
  const valid = manifest.entityPrefixes.filter((p) => entityPrefix.test(p));
  return create(proto.ServiceEntrySchema, {
    entityPrefixes: projectId ? [] : [...new Set(valid)].slice(0, 32),
    icon: iconKey.test(manifest.icon) ? manifest.icon : "",
  });
}

describe("service discovery metadata vectors", () => {
  it.each(vectors.propagation)("propagates $id", ({ manifest, project_id, entry }) => {
    const schema = proto.ServiceManifestSchema;
    const msg = fromBinary(schema, toBinary(schema, fromJson(schema, manifest)));
    expect(proto.toWireJson(schema, msg)).toEqual(manifest);
    expect(proto.toWireJson(proto.ServiceEntrySchema, propagate(msg, project_id))).toEqual(entry);
  });

  it.each(vectors.icons)("icon $icon", ({ icon, valid, shown }) => {
    expect(iconKey.test(icon)).toBe(valid);
    expect(vectors.known_icons.includes(icon) ? icon : "grid").toBe(shown);
  });

  it.each(vectors.lookups)("looks up $id", ({ ref, services, service }) => {
    const prefix = ref.slice(0, ref.indexOf("_") + 1);
    const claims = services
      .map((s) => fromJson(proto.ServiceEntrySchema, s))
      .filter((s) => !s.projectId && s.entityPrefixes.includes(prefix));
    expect(claims.length === 1 ? claims[0]?.name : null).toBe(service);
  });
});
