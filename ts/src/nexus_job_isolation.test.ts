import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  body: JsonValue;
}

const { requests, jobs } = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_job_isolation.json", import.meta.url), "utf8"),
) as { requests: Vector[]; jobs: Vector[] };

const evidence = (id: string) =>
  fromJson(proto.JobSchema, jobs.find((v) => v.id === id)!.body).isolationEvidence;

describe("job isolation vectors", () => {
  it.each(requests)("request $id", ({ id, body }) => {
    const msg = fromJson(proto.SubmitJobRequestSchema, body);
    expect(proto.toWireJson(proto.SubmitJobRequestSchema, msg)).toEqual(body);
    expect(msg.isolation === undefined).toBe(id === "omitted");
  });

  it.each(jobs)("job $id", ({ body }) => {
    const msg = fromJson(proto.JobSchema, body);
    const copy = fromBinary(proto.JobSchema, toBinary(proto.JobSchema, msg));
    expect(proto.toWireJson(proto.JobSchema, copy)).toEqual(body);
  });

  it("keeps an unknown profile as a requirement without a profile", () => {
    const body = { isolation: { profile: "ISOLATION_PROFILE_FROM_THE_FUTURE" } };
    const { isolation } = proto.fromWireJson(proto.SubmitJobRequestSchema, body);
    expect(isolation?.profile).toBe(proto.IsolationProfile.UNSPECIFIED);
  });

  it("tells not observed from observed to be empty", () => {
    expect(evidence("offline-passed")[0].guestRoutes?.values).toEqual([]);
    const [missing] = evidence("not-observed");
    expect(missing.guestRoutes).toBeUndefined();
    expect(missing.kvmVmActive).toBeUndefined();
    expect(missing.channelMode).toBe(proto.IsolationChannelMode.UNSPECIFIED);
    expect(evidence("wrong-vmm")[0].kvmVmActive).toBe(false);

    const routes = (body: JsonValue) =>
      proto.fromWireJson(proto.IsolationEvidenceSchema, body).guestRoutes?.values;
    expect(routes({ guest_routes: { values: [] } })).toEqual([]);
    expect(routes({ guest_routes: null })).toBeUndefined();
  });
});
