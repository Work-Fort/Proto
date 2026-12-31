import { describe, expect, it } from "vitest";

import { ServiceListSchema, fromWireJson, toWireJson } from "./index.js";

const audience = "example-fort";
const jwksUrl = "https://fort.example.com/.well-known/jwks.json";
const localJwksUrl = "http://localhost:8080/.well-known/jwks.json";

// The same cases as TestServiceListOIDCRoundTrip in wire/service_list_oidc_test.go:
// name, wire body, and the audience and key set URL read from it.
const cases: [string, Record<string, unknown>, string, string][] = [
  ["audience and key set", { oidc_audience: audience, oidc_jwks_url: jwksUrl }, audience, jwksUrl],
  ["http key set", { oidc_audience: audience, oidc_jwks_url: localJwksUrl }, audience, localJwksUrl],
  ["key set not resolved", { oidc_audience: audience }, audience, ""],
  ["no audience", { oidc_jwks_url: jwksUrl }, "", jwksUrl],
  ["neither", { services: [{ name: "flow" }] }, "", ""],
];

describe("OIDC audience and key set of Pylon's ServiceList (public entry)", () => {
  it.each(cases)("round-trips %s", (_name, body, oidcAudience, oidcJwksUrl) => {
    const list = fromWireJson(ServiceListSchema, JSON.parse(JSON.stringify(body)));
    expect(list).toMatchObject({ oidcAudience, oidcJwksUrl });
    expect(toWireJson(ServiceListSchema, list)).toEqual(body);
  });
});
