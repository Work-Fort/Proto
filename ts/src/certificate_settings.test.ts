import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  GetCertificateSettingsResponseSchema,
  ListHostSuffixGrantsResponseSchema,
  ListInternalSuffixesResponseSchema,
  UpdateCertificateSettingsRequestSchema,
} from "./index.js";

const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, readFileSync(new URL(`../../samples/pylon/v1/${name}`, import.meta.url), "utf8"));

describe("pylon host name grants and certificate settings (public entry)", () => {
  it("reads grants and internal suffixes", () => {
    const page = read(ListHostSuffixGrantsResponseSchema, "list_host_suffix_grants_response.json");
    expect(page.grants.map((g) => [g.projectId, g.suffix, g.sources])).toEqual([
      ["prj_data", "data.hosted.example", ["internal"]],
      ["prj_wiki", "wiki.example.com", ["internal", "public"]],
    ]);
    const suffixes = read(ListInternalSuffixesResponseSchema, "list_internal_suffixes_response.json");
    expect(suffixes.suffixes.map((s) => s.suffix)).toEqual(["hosted.example", "lab.example"]);
  });

  it("reads the settings", () => {
    const defaults = read(GetCertificateSettingsResponseSchema, "get_certificate_settings_response_defaults.json");
    expect([defaults.settings?.publicEnabled, defaults.settings?.revision]).toEqual([false, 1n]);
    const stored = read(GetCertificateSettingsResponseSchema, "get_certificate_settings_response.json");
    expect([stored.settings?.publicEnabled, stored.settings?.revision]).toEqual([true, 2n]);
    expect([defaults.settings?.publicDnsProvider, defaults.settings?.checkHttpNames]).toEqual(["", false]);
    expect([stored.settings?.publicDnsProvider, stored.settings?.publicDnsZoneId, stored.settings?.checkHttpNames]).toEqual(
      ["route53", "ZEXAMPLE", true],
    );
  });

  it("tells an unchanged setting from a cleared one", () => {
    const some = read(UpdateCertificateSettingsRequestSchema, "update_certificate_settings_request.json");
    expect([some.publicEnabled, some.publicNamesPerWeek]).toEqual([true, undefined]);
    const clear = read(UpdateCertificateSettingsRequestSchema, "update_certificate_settings_request_clear.json");
    expect([clear.publicEnabled, clear.publicNamesPerWeek, clear.internalEabKeyId]).toEqual([false, 0, ""]);
    expect([clear.publicDnsProvider, clear.publicDnsZoneId, clear.checkHttpNames]).toEqual(["", "", false]);
  });
});
