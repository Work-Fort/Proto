import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ActiveHoldResponseSchema,
  CreateHoldRequestSchema,
  CreateDelegatedHoldRequestSchema,
  ReleaseDelegatedHoldRequestSchema,
  HoldConflictSchema,
  HoldEventSchema,
  HoldSchema,
  HoldVmRequestSchema,
  ReleaseHoldRequestSchema,
  ReleaseVmRequestSchema,
  RunnerControlStatusSchema,
  RunnerInterruptSchema,
  RunnerReleaseSchema,
  VmEventSchema,
  VmRefSchema,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/${name}`, import.meta.url), "utf8");
const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, sample(name));

const cases: [DescMessage, string][] = [
  [CreateHoldRequestSchema, "flow/v1/create_hold_request_delegated.json"],
  [CreateDelegatedHoldRequestSchema, "flow/v1/create_delegated_hold_request.json"],
  [ReleaseDelegatedHoldRequestSchema, "flow/v1/release_delegated_hold_request.json"],
  [HoldSchema, "flow/v1/hold_released_delegated.json"],
  [HoldSchema, "flow/v1/hold_paused_unconfirmed.json"],
  [HoldSchema, "flow/v1/hold_released.json"],
  [HoldSchema, "flow/v1/hold_nexus_origin.json"],
  [ReleaseHoldRequestSchema, "flow/v1/release_hold_request.json"],
  [ActiveHoldResponseSchema, "flow/v1/active_hold_response.json"],
  [ActiveHoldResponseSchema, "flow/v1/active_hold_response_none.json"],
  [HoldConflictSchema, "flow/v1/hold_conflict.json"],
  [HoldEventSchema, "flow/v1/hold_event_released.json"],
  [RunnerInterruptSchema, "adjutant/v1/runner_interrupt.json"],
  [RunnerReleaseSchema, "adjutant/v1/runner_release.json"],
  [RunnerControlStatusSchema, "adjutant/v1/runner_control_status_quiesced.json"],
  [RunnerControlStatusSchema, "adjutant/v1/runner_control_status_refused.json"],
  [HoldVmRequestSchema, "nexus/v1/hold_vm_request.json"],
  [ReleaseVmRequestSchema, "nexus/v1/release_vm_request.json"],
  [VmEventSchema, "nexus/v1/vm_event_held.json"],
  [VmEventSchema, "nexus/v1/vm_event_released_stopped.json"],
  [VmRefSchema, "nexus/v1/vm_ref_held.json"],
];

describe("agent holds", () => {
  it("round-trips the JSON samples", () => {
    for (const [schema, name] of cases) {
      expect(toWireJson(schema, fromJsonString(schema, sample(name))), name).toEqual(
        JSON.parse(sample(name)),
      );
    }
  });

  it("says active: false instead of 404", () => {
    const none = read(ActiveHoldResponseSchema, "flow/v1/active_hold_response_none.json");
    expect(none.active).toBe(false);
    expect(none.hold).toBeUndefined();
    expect(toWireJson(ActiveHoldResponseSchema, none)).toEqual({ active: false });
  });

  it("names one exact attempt and correlates Nexus by hold_id", () => {
    const hold = read(HoldSchema, "flow/v1/hold_paused_unconfirmed.json");
    expect(hold.generation).toBe(3);
    expect(hold.origin).toBe("flow");
    expect(hold.attempt?.attempt.case).toBe("worker");
    const ev = read(VmEventSchema, "nexus/v1/vm_event_held.json");
    expect(ev.hold?.holdId).toBe(hold.holdId);
    expect(ev.hold?.generation).toBe(hold.vm?.vmHoldGeneration);
    const status = read(RunnerControlStatusSchema, "adjutant/v1/runner_control_status_quiesced.json");
    expect(status.attempt?.attempt.case).toBe("agent");
  });

  it("keeps the issuer next to the subject, and unset on older records", () => {
    const hold = read(HoldSchema, "flow/v1/hold_released_delegated.json");
    expect(hold.releasedBy?.subject).toBe(hold.actor?.subject);
    expect(hold.releasedBy?.issuer).not.toBe(hold.actor?.issuer);
    expect(read(HoldSchema, "flow/v1/hold_released.json").actor?.issuer).toBeUndefined();
  });

  it("records where a hold came from", () => {
    const hold = read(HoldSchema, "flow/v1/hold_nexus_origin.json");
    expect(hold.origin).toBe("nexus");
    expect(hold.actor?.kind).toBe("user");
    expect(hold.vm?.vmHoldGeneration).toBe(8);
    expect(read(HoldSchema, "flow/v1/hold_released.json").origin).toBe("flow");
  });
});
