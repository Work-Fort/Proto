import { fromJson, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ActionSummarySchema,
  CancelCeremonyRequestSchema,
  CeremonyErrorCode,
  CeremonyErrorSchema,
  CeremonyHandoffSchema,
  CeremonyOriginErrorSchema,
  CeremonyRequestSchema,
  CeremonyState,
  CeremonyStatusChangedSchema,
  ClaimCeremonyRequestSchema,
  CreateCeremonyOriginRequestSchema,
  CreateCeremonyOriginResponseSchema,
  CreateCeremonyRequestSchema,
  DeleteCeremonyOriginRequestSchema,
  GetCeremonyOriginResponseSchema,
  ListCeremoniesResponseSchema,
  ListCeremonyOriginsResponseSchema,
  RecordCeremonyReceiptRequestSchema,
  ServiceListSchema,
  UpdateCeremonyOriginRequestSchema,
  UpdateCeremonyOriginResponseSchema,
  CeremonyBindingSchema,
  fromWireJsonString,
  toWireJson,
  type CeremonyBinding,
} from "./index.js";

const text = (path: string) => readFileSync(new URL(`../../${path}`, import.meta.url), "utf8");

/** Reads a sample and checks that it is written back unchanged. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const raw = text(`samples/${name}`);
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

/** The canonical form that ceremony.proto documents. */
const canonical = (b: CeremonyBinding) =>
  [
    "workfort.flow.ceremony-binding.v1",
    b.fortId,
    b.requestId,
    b.ceremonyOriginId,
    b.ceremonyRegistrationRevision.toString(),
    b.deliveryServiceId,
    b.targetNodeId,
    b.recipientId,
    b.recipientKeyFingerprint,
    b.action,
    b.sourceRevisionDigest,
    b.operatorIssuer,
    b.operatorSubject,
    (b.expiresAt?.seconds ?? 0n).toString(),
    b.linkedWorkItemId,
    b.linkedGateStepId,
    b.linkedGateRevision,
  ]
    .map((v) => `${Buffer.byteLength(v, "utf8")}:${v}\n`)
    .join("");

const digest = (b: CeremonyBinding) =>
  `v1:sha256:${createHash("sha256").update(canonical(b), "utf8").digest("hex")}`;

describe("ceremonies", () => {
  const examples = (
    JSON.parse(text("contract-tests/ceremonies.json")) as {
      subject_digests: { id: string; binding: JsonValue; canonical: string; digest: string }[];
    }
  ).subject_digests;

  it.each(examples)("computes the subject digest: $id", (e) => {
    const binding = fromJson(CeremonyBindingSchema, e.binding);
    expect(canonical(binding)).toBe(e.canonical);
    expect(digest(binding)).toBe(e.digest);
  });

  it("round-trips the Flow samples", () => {
    const binding = read(CeremonyBindingSchema, "flow/v1/ceremony_binding.json");
    expect(canonical(binding)).toBe(text("samples/flow/v1/ceremony_binding_canonical.txt"));
    const pending = read(CeremonyRequestSchema, "flow/v1/ceremony_request_pending.json");
    expect(pending.subjectDigest).toBe(digest(binding));
    expect(pending.state).toBe(CeremonyState.PENDING);
    expect(pending.handoff?.ceremonyRegistrationRevision).toBe(7n);
    const ready = read(CeremonyRequestSchema, "flow/v1/ceremony_request_ready.json");
    expect(ready.receipt?.installedRevision).toBe(ready.binding?.sourceRevisionDigest);
    expect(ready.handoff).toBeUndefined();
    const failed = read(CeremonyRequestSchema, "flow/v1/ceremony_request_failed.json");
    expect(failed.errorCode).toBe(CeremonyErrorCode.PRF_UNSUPPORTED);
    expect(failed.claim).toBeUndefined();
    read(CeremonyHandoffSchema, "flow/v1/ceremony_handoff.json");
    read(CreateCeremonyRequestSchema, "flow/v1/create_ceremony_request.json");
    read(ListCeremoniesResponseSchema, "flow/v1/list_ceremonies_response.json");
    read(CancelCeremonyRequestSchema, "flow/v1/cancel_ceremony_request.json");
    read(ClaimCeremonyRequestSchema, "flow/v1/claim_ceremony_request.json");
    read(RecordCeremonyReceiptRequestSchema, "flow/v1/record_ceremony_receipt_request.json");
    expect(read(CeremonyErrorSchema, "flow/v1/ceremony_error.json").code).toBe(
      CeremonyErrorCode.CLAIM_CONFLICT,
    );
    expect(read(CeremonyStatusChangedSchema, "flow/v1/ceremony_status_changed.json").type).toBe(
      "ceremony_status",
    );
  });

  it("tells no ceremonies from a Flow without them", () => {
    expect(read(ActionSummarySchema, "flow/v1/action_summary_ceremonies.json").ceremonyCount).toBe(1);
    expect(read(ActionSummarySchema, "flow/v1/action_summary.json").ceremonyCount).toBeUndefined();
    expect(fromWireJsonString(ActionSummarySchema, '{"ceremony_count":0}').ceremonyCount).toBe(0);
  });

  it("round-trips the Pylon samples", () => {
    const list = read(ServiceListSchema, "pylon/v1/service_list_ceremony_origins.json");
    expect(list.ceremonyOrigins[0]?.revision).toBe(7n);
    expect(new URL(list.ceremonyOrigins[0]!.origin).hostname).toBe(list.ceremonyOrigins[0]!.rpId);
    expect(read(ServiceListSchema, "pylon/v1/service_list_route.json").ceremonyOrigins).toEqual([]);
    read(ListCeremonyOriginsResponseSchema, "pylon/v1/list_ceremony_origins_response.json");
    read(GetCeremonyOriginResponseSchema, "pylon/v1/get_ceremony_origin_response.json");
    read(CreateCeremonyOriginRequestSchema, "pylon/v1/create_ceremony_origin_request.json");
    read(CreateCeremonyOriginResponseSchema, "pylon/v1/create_ceremony_origin_response.json");
    read(UpdateCeremonyOriginRequestSchema, "pylon/v1/update_ceremony_origin_request.json");
    read(UpdateCeremonyOriginResponseSchema, "pylon/v1/update_ceremony_origin_response.json");
    read(DeleteCeremonyOriginRequestSchema, "pylon/v1/delete_ceremony_origin_request.json");
    read(CeremonyOriginErrorSchema, "pylon/v1/ceremony_origin_error.json");
  });
});
