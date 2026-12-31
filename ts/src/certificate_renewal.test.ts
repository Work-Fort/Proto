import { fromBinary, fromJson, toBinary, toJson, type JsonValue } from "@bufbuild/protobuf";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CertificateRenewalOperationSchema,
  CertificateRenewalState,
  CertificateRenewalStatusSchema,
  RetryCertificateRenewalInstallRequestSchema,
  fromWireJson,
  type CertificateRenewalEntry,
  type CertificateRenewalOperation,
} from "./index.js";

const { entry_digests: examples } = JSON.parse(
  readFileSync(new URL("../../contract-tests/certificate_renewals.json", import.meta.url), "utf8"),
) as {
  entry_digests: {
    id: string;
    operation: JsonValue;
    entry_id: string;
    canonical_base64: string;
    digest: string;
  }[];
};

/** The canonical form that certificate_renewal.proto documents. */
const canonical = (op: CertificateRenewalOperation, e: CertificateRenewalEntry) =>
  Buffer.concat(
    [
      "workfort.issuer.certificate-renewal-entry.v1",
      op.operationId,
      op.issuer,
      op.generation.toString(),
      op.operator?.identityIssuer ?? "",
      op.operator?.subject ?? "",
      (op.issuedAt?.seconds ?? 0n).toString(),
      (op.expiresAt?.seconds ?? 0n).toString(),
      e.entryId,
      e.profile,
      e.expectedKey?.keyId ?? "",
      e.expectedKey?.publicKeyFingerprint ?? "",
      e.csrDer,
      e.tbsDer,
      e.expectedPriorVersion,
    ].flatMap((v) => {
      const bytes = Buffer.from(v as string);
      return [Buffer.from(`${bytes.length}:`), bytes, Buffer.from("\n")];
    }),
  );

describe("certificate renewals", () => {
  it.each(examples)("computes the entry digest: $id", (x) => {
    const op = fromJson(CertificateRenewalOperationSchema, x.operation);
    const entry = op.entries.find((e) => e.entryId === x.entry_id)!;
    const bytes = canonical(op, entry);
    expect(bytes.toString("base64")).toBe(x.canonical_base64);
    const digest = `v1:sha256:${createHash("sha256").update(bytes).digest("hex")}`;
    expect(digest).toBe(x.digest);
    expect(entry.entryDigest).toBe(digest);
  });

  it("keeps an empty csr_der and its digest", () => {
    const x = examples.find((e) => e.id === "no-csr")!;
    const schema = CertificateRenewalOperationSchema;
    const op = fromJson(schema, x.operation);
    expect(op.entries[0]!.csrDer).toHaveLength(0);
    // Field 13 is an empty value, between the key's fingerprint and tbs_der.
    const { expectedKey, tbsDer } = op.entries[0]!;
    const around = Buffer.concat([
      Buffer.from(`${expectedKey!.publicKeyFingerprint}\n0:\n${tbsDer.length}:`),
      tbsDer,
    ]);
    expect(Buffer.from(x.canonical_base64, "base64").includes(around)).toBe(true);

    const json = toJson(schema, op, { useProtoFieldName: true });
    expect(json).toEqual(x.operation);
    for (const got of [fromJson(schema, json), fromBinary(schema, toBinary(schema, op))]) {
      expect(got).toEqual(op);
      const digest = createHash("sha256").update(canonical(got, got.entries[0]!)).digest("hex");
      expect(`v1:sha256:${digest}`).toBe(x.digest);
    }
  });

  it("reads a state it doesn't know as unknown", () => {
    const body = { state: "CERTIFICATE_RENEWAL_STATE_FROM_THE_FUTURE" };
    expect(fromWireJson(CertificateRenewalStatusSchema, body).state).toBe(
      CertificateRenewalState.UNSPECIFIED,
    );
  });

  it("has no place for a certificate in RetryInstall", () => {
    const body = { operation_id: "ren_1", generation: "7", certificate_der: "AA==" };
    expect(() => fromJson(RetryCertificateRenewalInstallRequestSchema, body)).toThrow();
  });
});
