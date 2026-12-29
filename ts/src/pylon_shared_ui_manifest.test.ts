import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vectors {
  manifests: { id: string; valid: boolean; body: JsonValue }[];
  negotiation: { id: string; shell: number[]; bundle: number[]; minimum: number; selected: number | null }[];
  voidable: {
    id: string;
    built_with: string;
    loaded: string;
    compatible_since: string | null;
    compatible: boolean;
  }[];
  assets: {
    served: { build_id: string; files: string[] };
    requests: { id: string; path: string; status: number }[];
  };
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/pylon_shared_ui_manifest.json", import.meta.url), "utf8"),
) as Vectors;

const builds = "/api/shared-ui/builds/";
const segments = "[A-Za-z0-9_-][A-Za-z0-9._-]*(/[A-Za-z0-9_-][A-Za-z0-9._-]*)*";
const entryPath = new RegExp(`^${segments}$`);
const exportPath = new RegExp(`^\\./${segments}$`);
/** The expression semver.org gives. */
const semver =
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+([0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$/;

/** Check 1 of shared_ui.proto. */
function validManifest(m: proto.SharedUIManifest): boolean {
  const versions = m.supportedShellInterfaceVersions;
  return (
    /^[0-9a-f]{64}$/.test(m.buildId) &&
    m.assetBasePath === `${builds}${m.buildId}/` &&
    entryPath.test(m.entryPath) &&
    /^sha256-[A-Za-z0-9+/]{43}=$/.test(m.entryIntegrity) &&
    versions.length > 0 &&
    versions.every((v) => v > 0) &&
    semver.test(m.builtWithVoidableUi) &&
    semver.test(m.builtWithVoidableTheme) &&
    new Set(m.modules.map((mod) => mod.key)).size === m.modules.length &&
    m.modules.every((mod) => mod.key !== "" && exportPath.test(mod.exportPath) && mod.minShellInterfaceVersion > 0)
  );
}

const compareText = (a: string, b: string) => (a === b ? 0 : a < b ? -1 : 1);
/** Compares decimals without leading zeros, of any length. */
const compareNumbers = (a: string, b: string) => a.length - b.length || compareText(a, b);

/** Precedence of two parsed versions (semver.org, item 11). */
function compareSemver(a: RegExpExecArray, b: RegExpExecArray): number {
  for (const i of [1, 2, 3]) {
    const c = compareNumbers(a[i] ?? "", b[i] ?? "");
    if (c !== 0) return c;
  }
  if (a[4] === b[4]) return 0;
  if (a[4] === undefined) return 1;
  if (b[4] === undefined) return -1;
  const x = a[4].split(".");
  const y = b[4].split(".");
  for (const [i, p] of x.entries()) {
    const q = y[i];
    if (q === undefined) return 1;
    const numeric = [p, q].map((s) => /^\d+$/.test(s));
    const c =
      numeric[0] !== numeric[1] ? (numeric[0] ? -1 : 1) : numeric[0] ? compareNumbers(p, q) : compareText(p, q);
    if (c !== 0) return c;
  }
  return x.length - y.length;
}

/** Check 2 of shared_ui.proto, for one library. */
function voidableCompatible(builtWith: string, loaded: string, since: string | null): boolean {
  const built = semver.exec(builtWith);
  const have = semver.exec(loaded);
  if (!built || !have) return false;
  if (since === null) return builtWith === loaded;
  const lowest = semver.exec(since);
  return lowest !== null && compareSemver(lowest, built) <= 0 && compareSemver(built, have) <= 0;
}

describe("shared UI vectors", () => {
  it.each(vectors.manifests)("manifest $id", ({ body, valid }) => {
    const schema = proto.SharedUIManifestSchema;
    const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
    expect(proto.toWireJson(schema, msg)).toEqual(body);
    expect(validManifest(msg)).toBe(valid);
  });

  it.each(vectors.negotiation)("interface version $id", ({ shell, bundle, minimum, selected }) => {
    const common = bundle.filter((v) => v >= minimum && shell.includes(v));
    expect(common.length > 0 ? Math.max(...common) : null).toBe(selected);
  });

  it.each(vectors.voidable)("Voidable $id", ({ built_with, loaded, compatible_since, compatible }) => {
    expect(voidableCompatible(built_with, loaded, compatible_since)).toBe(compatible);
  });

  it.each(vectors.assets.requests)("asset $id", ({ path, status }) => {
    const { build_id, files } = vectors.assets.served;
    expect(files.some((file) => path === `${builds}${build_id}/${file}`) ? 200 : 404).toBe(status);
  });

  it("exports the module schema", () => {
    expect(proto.SharedUIModuleSchema.typeName).toBe("workfort.pylon.v1.SharedUIModule");
  });
});
