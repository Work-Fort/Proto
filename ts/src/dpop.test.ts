import { createHash, createPrivateKey, createPublicKey, sign, verify } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { Ed25519PublicJwkSchema, fromWireJson, toWireJson } from "./index.js";

interface Step {
  now: number;
  authorization: string;
  signed_with: string;
  proof_header: string;
  proof_payload: string;
  dpop: string;
  expect: { http_status: number; error?: string };
}

const fixture = JSON.parse(
  readFileSync(new URL("../../contract-tests/dpop_ed25519.json", import.meta.url), "utf8"),
) as {
  keys: {
    id: string;
    private_key_jwk: { kty: string; crv: string; d: string; x: string };
    jkt: string;
  }[];
  registration: { wake_token: string; ath: string; bound_key: string };
  relay: { method: string; url: string; max_age_seconds: number; max_future_skew_seconds: number };
  cases: { id: string; steps: Step[] }[];
};

const { registration, relay } = fixture;
const key = (id: string) => fixture.keys.find((k) => k.id === id)!;
const b64url = (s: string) => Buffer.from(s).toString("base64url");
const sha256 = (s: string) => createHash("sha256").update(s).digest("base64url");
const thumbprint = (x: string) => sha256(JSON.stringify({ crv: "Ed25519", kty: "OKP", x }));

/**
 * A minimal relay: the WWW-Authenticate error, or undefined when the wake is
 * accepted. It checks the fixture; services use a maintained library.
 */
function check(s: Step, used: Set<string>): string | undefined {
  const [scheme, token] = s.authorization.split(" ");
  if (scheme !== "DPoP" || token !== registration.wake_token) return "invalid_token";
  const [h, p, sig] = s.dpop.split(".") as [string, string, string];
  const header = JSON.parse(Buffer.from(h, "base64url").toString());
  const claims = JSON.parse(Buffer.from(p, "base64url").toString());
  const { jwk } = header;
  if (
    header.typ !== "dpop+jwt" ||
    header.alg !== "EdDSA" ||
    jwk.kty !== "OKP" ||
    jwk.crv !== "Ed25519" ||
    "d" in jwk ||
    !verify(
      null,
      Buffer.from(`${h}.${p}`),
      createPublicKey({ key: jwk, format: "jwk" }),
      Buffer.from(sig, "base64url"),
    ) ||
    claims.htm !== relay.method ||
    claims.htu !== relay.url ||
    claims.ath !== sha256(token) ||
    !claims.jti ||
    !(claims.iat >= s.now - relay.max_age_seconds) ||
    !(claims.iat <= s.now + relay.max_future_skew_seconds)
  ) {
    return "invalid_dpop_proof";
  }
  if (thumbprint(jwk.x) !== key(registration.bound_key).jkt) return "invalid_token";
  if (used.has(claims.jti)) return "invalid_dpop_proof";
  used.add(claims.jti);
  return undefined;
}

describe("DPoP fixture", () => {
  it.each(fixture.keys)("key $id", ({ private_key_jwk: { d, ...jwk }, jkt }) => {
    expect(createPublicKey(createPrivateKey({ key: { ...jwk, d }, format: "jwk" })).export({ format: "jwk" })).toEqual(jwk);
    expect(thumbprint(jwk.x)).toBe(jkt);
    expect(toWireJson(Ed25519PublicJwkSchema, fromWireJson(Ed25519PublicJwkSchema, jwk))).toEqual(jwk);
  });

  it("has the hash of the wake token", () => {
    expect(sha256(registration.wake_token)).toBe(registration.ath);
  });

  it.each(fixture.cases)("$id", ({ id, steps }) => {
    const used = new Set<string>();
    for (const s of steps) {
      const input = `${b64url(s.proof_header)}.${b64url(s.proof_payload)}`;
      const signer = createPrivateKey({ key: key(s.signed_with).private_key_jwk, format: "jwk" });
      const proof = `${input}.${sign(null, Buffer.from(input), signer).toString("base64url")}`;
      if (id === "tampered") expect(proof).not.toBe(s.dpop);
      else expect(proof).toBe(s.dpop);
      const error = check(s, used);
      expect(error).toBe(s.expect.error);
      expect(s.expect.http_status).toBe(error ? 401 : 202);
    }
  });
});
