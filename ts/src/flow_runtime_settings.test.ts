import {
  clone,
  create,
  equals,
  fromBinary,
  fromJson,
  toBinary,
  type DescMessage,
  type JsonObject,
  type JsonValue,
  type MessageInitShape,
  type MessageShape,
} from "@bufbuild/protobuf";
import { timestampFromDate } from "@bufbuild/protobuf/wkt";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Audit {
  actor: string;
  revision: string;
  changes: { setting: string; from: JsonValue; to: JsonValue }[];
}
interface Step {
  do: "start" | "patch" | "get" | "reload" | "wake";
  flags?: JsonValue;
  ok?: boolean;
  id?: string;
  body?: JsonValue;
  status?: number;
  code?: string;
  reload_error?: string;
  answer?: JsonValue;
  audit?: Audit;
  running?: Record<string, number>;
  delivered?: string[];
}
interface Rule {
  capabilities: string[];
  project: string;
  instances?: string[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/flow_runtime_settings_v1.json", import.meta.url), "utf8"),
) as {
  modes: { id: string; value: JsonValue; number: number; written: JsonValue; patch_ok: boolean }[];
  snapshots: { id: string; state: string; body: JsonValue }[];
  sequences: { id: string; steps: Step[] }[];
  access: { id: string; method: string; caller: string; rules: Rule[]; status: number }[];
  grants: { id: string; caller_capabilities: string[]; rule: Rule; status: number }[];
};

const { AutoSwitchMode } = proto;
const validMode = (m: proto.AutoSwitchMode) => m >= AutoSwitchMode.OFF && m <= AutoSwitchMode.ON;

/** Reads a body strictly and checks what is written after a binary trip. */
function check<T extends DescMessage>(schema: T, body: JsonValue): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

/** Checks what holds for every answer. */
function checkSnapshot(body: JsonValue): proto.GetRuntimeSettingsResponse {
  const m = check(proto.GetRuntimeSettingsResponseSchema, body);
  expect(m.appliedRevision <= m.savedRevision).toBe(true);
  expect(m.applyError !== "").toBe(m.appliedRevision < m.savedRevision);
  // No path and no raw error.
  expect(m.applyError).not.toMatch(/[/\\\n]/);
  expect(m.initialized).toBe(m.savedRevision > 0n);
  expect(m.initialized).toBe(m.settings !== undefined);
  return m;
}

/** A reference for the rules of runtime_settings.proto. */
class Server {
  private settings?: proto.RuntimeSettings;
  private revision = 0n;
  private updatedAt = "";
  private updatedBy = "";
  private waiting: string[] = [];
  private applied = 0n;
  private applyError = "";
  running: Record<string, number> = {};
  delivered: string[] = [];

  start(flags: JsonValue, reloadError: string): boolean {
    if (!this.settings) {
      const seed = fromJson(proto.RuntimeSettingsSchema, flags);
      if (seed.autoSwitch === AutoSwitchMode.UNSPECIFIED) seed.autoSwitch = AutoSwitchMode.OFF;
      if (!validMode(seed.autoSwitch)) return false;
      this.settings = seed;
      this.revision = 1n;
      this.updatedAt = "2026-12-30T08:00:00Z";
    }
    this.applied = 0n;
    this.running = { auto_switch: 0, wake_controller: 0 };
    this.reload(reloadError);
    return true;
  }

  reload(reloadError: string): void {
    this.applyError = reloadError;
    if (reloadError) return;
    const wanted: Record<string, boolean> = {
      auto_switch: this.settings!.autoSwitch !== AutoSwitchMode.OFF,
      wake_controller: this.settings!.wakeController,
    };
    for (const [loop, on] of Object.entries(wanted)) {
      if (on && this.running[loop] === 0) this.running[loop]++;
      else if (!on && this.running[loop]! > 0) this.running[loop]!--;
    }
    this.applied = this.revision;
    this.deliver();
  }

  wake(id: string): void {
    this.waiting.push(id);
    this.deliver();
  }

  private deliver(): void {
    if (this.running.wake_controller) this.delivered.push(...this.waiting.splice(0));
  }

  patch(body: JsonValue, reloadError: string): { status: number; audit?: Audit } {
    let req: proto.PatchRuntimeSettingsRequest;
    try {
      // Strict, unlike fromWireJson: an unknown field is refused.
      req = fromJson(proto.PatchRuntimeSettingsRequestSchema, body);
    } catch {
      return { status: 422 };
    }
    if (req.expectedRevision === 0n || req.expectedRevision !== this.revision) return { status: 409 };
    const old = this.settings!;
    const next = clone(proto.RuntimeSettingsSchema, old);
    next.autoSwitch = req.autoSwitch ?? old.autoSwitch;
    next.wakeController = req.wakeController ?? old.wakeController;
    next.advertiseNotificationPath = req.advertiseNotificationPath ?? old.advertiseNotificationPath;
    if (!validMode(next.autoSwitch)) return { status: 422 };

    const name = (m: proto.AutoSwitchMode) => `AUTO_SWITCH_MODE_${AutoSwitchMode[m]}`;
    const changes = [
      { setting: "auto_switch", from: name(old.autoSwitch), to: name(next.autoSwitch) },
      { setting: "wake_controller", from: old.wakeController, to: next.wakeController },
      {
        setting: "advertise_notification_path",
        from: old.advertiseNotificationPath,
        to: next.advertiseNotificationPath,
      },
    ].filter((c) => c.from !== c.to);
    let audit: Audit | undefined;
    if (changes.length > 0) {
      this.settings = next;
      this.revision++;
      this.updatedAt = "2026-12-30T09:00:00Z";
      this.updatedBy = "alice";
      audit = { actor: "alice", revision: String(this.revision), changes };
    }
    if (this.applied < this.revision) this.reload(reloadError);
    return { status: 200, audit };
  }

  get(): proto.GetRuntimeSettingsResponse {
    return create(proto.GetRuntimeSettingsResponseSchema, {
      settings: this.settings,
      savedRevision: this.revision,
      appliedRevision: this.applied,
      applyError: this.applyError,
      initialized: this.settings !== undefined,
      updatedAt: this.updatedAt ? timestampFromDate(new Date(this.updatedAt)) : undefined,
      updatedBy: this.updatedBy,
    });
  }
}

describe("flow runtime settings", () => {
  it.each(vectors.modes)("mode $id", ({ value, number, written, patch_ok }) => {
    const body = { auto_switch: value };
    const read = proto.fromWireJson(proto.RuntimeSettingsSchema, body);
    const msg = fromBinary(proto.RuntimeSettingsSchema, toBinary(proto.RuntimeSettingsSchema, read));
    expect(msg.autoSwitch).toBe(number);
    const out = proto.toWireJson(proto.RuntimeSettingsSchema, msg) as JsonObject;
    expect(out.auto_switch ?? null).toEqual(written);

    let ok = false;
    try {
      ok = validMode(fromJson(proto.PatchRuntimeSettingsRequestSchema, body).autoSwitch!);
    } catch {
      // An unknown name.
    }
    expect(ok).toBe(patch_ok);
  });

  it.each(vectors.snapshots)("snapshot $id", ({ id, state, body }) => {
    const m = checkSnapshot(body);
    expect(!m.initialized ? "none" : m.appliedRevision < m.savedRevision ? "pending" : "applied").toBe(state);
    if (id === "largest_revision") expect(m.savedRevision).toBe(2n ** 64n - 1n);
  });

  it.each(vectors.sequences)("sequence $id", ({ steps }) => {
    const server = new Server();
    const schema = proto.GetRuntimeSettingsResponseSchema;
    for (const step of steps) {
      const before = server.get();
      let audit: Audit | undefined;
      switch (step.do) {
        case "start":
          expect(server.start(step.flags!, step.reload_error ?? "")).toBe(step.ok);
          break;
        case "patch": {
          const done = server.patch(step.body!, step.reload_error ?? "");
          audit = done.audit;
          expect(done.status).toBe(step.status);
          expect(step.code).toBe(done.status === 409 ? "stale_revision" : undefined);
          expect(step.answer !== undefined).toBe(done.status === 200);
          if (done.status !== 200) expect(equals(schema, before, server.get())).toBe(true);
          break;
        }
        case "reload":
          server.reload(step.reload_error ?? "");
          break;
        case "wake":
          server.wake(step.id!);
          break;
        case "get":
          break;
        default:
          throw new Error(`unknown step ${step.do as string}`);
      }
      expect(audit).toEqual(step.audit);
      if (step.answer !== undefined) {
        checkSnapshot(step.answer);
        expect(proto.toWireJson(schema, server.get())).toEqual(step.answer);
      }
      if (step.running) expect(server.running).toEqual(step.running);
      if (step.delivered) expect(server.delivered).toEqual(step.delivered);
    }
  });

  it("writes an explicit false or OFF and leaves out what is unset", () => {
    const write = (init: MessageInitShape<typeof proto.PatchRuntimeSettingsRequestSchema>) =>
      proto.toWireJsonString(
        proto.PatchRuntimeSettingsRequestSchema,
        create(proto.PatchRuntimeSettingsRequestSchema, init),
      );
    expect(write({ expectedRevision: 4n })).toBe('{"expected_revision":"4"}');
    expect(
      write({
        expectedRevision: 4n,
        autoSwitch: AutoSwitchMode.OFF,
        wakeController: false,
        advertiseNotificationPath: false,
      }),
    ).toBe(
      '{"expected_revision":"4","auto_switch":"AUTO_SWITCH_MODE_OFF","wake_controller":false,"advertise_notification_path":false}',
    );
  });

  const isGlobal = (r: Rule) => r.project === "*" && !r.instances?.length;

  it.each(vectors.access)("access $id", ({ method, caller, rules, status }) => {
    const need = ({ GET: "settings:read", PATCH: "settings:write" } as Record<string, string>)[method]!;
    expect(need).toBeDefined();
    // The kind of caller makes no difference.
    expect(["person", "service"]).toContain(caller);
    const allowed = rules.some(
      (r) => isGlobal(r) && (r.capabilities.includes(need) || r.capabilities.includes("*")),
    );
    expect(allowed ? 200 : 403).toBe(status);
  });

  it.each(vectors.grants)("grant $id", ({ caller_capabilities, rule, status }) => {
    const allowed = caller_capabilities.includes("policy:super_admin");
    expect(!allowed ? 403 : isGlobal(rule) ? 200 : 422).toBe(status);
  });
});
