import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { VmEventSchema, VmLogEventSchema, VmRefSchema, toWireJson } from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/nexus/v1/${name}`, import.meta.url), "utf8");

const cases: [DescMessage, string][] = [
  [VmRefSchema, "vm_ref_endpoints.json"],
  [VmEventSchema, "vm_event_moved.json"],
  [VmLogEventSchema, "vm_log_event.json"],
  [VmLogEventSchema, "vm_log_event_untagged.json"],
];

describe("hosted services", () => {
  it("round-trips the JSON samples", () => {
    for (const [schema, name] of cases) {
      expect(toWireJson(schema, fromJsonString(schema, sample(name))), name).toEqual(
        JSON.parse(sample(name)),
      );
    }
  });

  it("publishes an address only for endpoints that are not just metrics", () => {
    const vm = fromJsonString(VmRefSchema, sample("vm_ref_endpoints.json"));
    expect(vm.projectId).toBe("prj_wiki");
    expect(vm.endpoints.map((e) => e.address)).toEqual(["192.0.2.10:30080", ""]);
  });

  it("reads log offsets as bigint and keeps stream and time optional", () => {
    const ev = fromJsonString(VmLogEventSchema, sample("vm_log_event.json"));
    expect(ev.offset).toBe(4096n);
    expect(ev.partial).toBe(true);
    const old = fromJsonString(VmLogEventSchema, sample("vm_log_event_untagged.json"));
    expect(old.stream).toBe("");
    expect(old.time).toBeUndefined();
  });
});
