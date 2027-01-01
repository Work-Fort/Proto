import { fromBinary, toBinary } from "@bufbuild/protobuf";
import { X509Certificate } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CertificateRenewalDescriptorSchema,
  CertificateRenewalProfileDescriptorSchema,
  ServiceListSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

// What wire/certificate_renewal_descriptor_test.go writes.
const sample = JSON.parse(
  readFileSync(
    new URL("../../samples/pylon/v1/service_list_certificate_renewal.json", import.meta.url),
    "utf8",
  ),
);

// The same cases as TestCertificateRenewalServiceListRoundTrip in
// wire/certificate_renewal_descriptor_test.go.
describe("certificate renewal descriptor (public entry)", () => {
  it("round-trips a descriptor with two keys and two profiles", () => {
    const schema = CertificateRenewalDescriptorSchema;
    const d = fromWireJson(schema, sample.certificate_renewal);
    expect(d).toMatchObject({
      fort: "example-fort",
      api: "https://renewals.fort.example:8443",
      issuer: "example-issuer",
      identityIssuer: "https://id.fort.example",
      clientId: "renewal-desktop",
      redirectUri: "http://127.0.0.1/callback",
      audience: "certificate-renewals",
      scopes: ["renewals:prepare", "renewals:complete"],
      signingKeys: [
        { keyId: "offline-1", label: "YubiKey 1", serial: 12345678, slot: "83" },
        { keyId: "offline-2", label: "YubiKey 2", serial: 4000000000, slot: "83" },
      ],
      profiles: [{ name: "online", maxValiditySecs: 2592000n }, { name: "agent" }],
    });
    expect(d.profiles[1]!.maxValiditySecs).toBeUndefined();
    expect(toWireJson(schema, d)).toEqual(sample.certificate_renewal);
    expect(fromBinary(schema, toBinary(schema, d))).toEqual(d);
  });

  it("keeps the DER of every certificate", () => {
    const d = fromWireJson(CertificateRenewalDescriptorSchema, sample.certificate_renewal);
    const keys = d.signingKeys.map((k) => new X509Certificate(k.issuerCertDer));
    const current = d.profiles.map((p) => new X509Certificate(p.currentCertDer));
    expect(keys.map((c) => c.subject)).toEqual(["CN=Example Offline CA 1", "CN=Example Offline CA 2"]);
    expect(current.map((c) => c.subject)).toEqual(["CN=Example Online CA", "CN=Example Agent CA"]);
    current.forEach((c, i) => expect(c.verify(keys[i]!.publicKey)).toBe(true));
  });

  it("round-trips a ServiceList with and without a descriptor", () => {
    const schema = ServiceListSchema;
    const bare = { services: [{ name: "flow" }] };
    for (const body of [sample, { certificate_renewal: sample.certificate_renewal }, bare]) {
      const list = fromWireJson(schema, body);
      expect(list.certificateRenewal?.fort).toBe(body === bare ? undefined : "example-fort");
      expect(toWireJson(schema, list)).toEqual(body);
      expect(fromBinary(schema, toBinary(schema, list))).toEqual(list);
    }
  });

  it("tells a limit of 0 from no limit", () => {
    const schema = CertificateRenewalProfileDescriptorSchema;
    for (const [body, limit] of [
      [{ name: "online", max_validity_secs: "0" }, 0n],
      [{ name: "online" }, undefined],
    ] as const) {
      const p = fromWireJson(schema, body);
      expect(p.maxValiditySecs).toBe(limit);
      expect(toWireJson(schema, p)).toEqual(body);
      expect(fromBinary(schema, toBinary(schema, p))).toEqual(p);
    }
  });
});
