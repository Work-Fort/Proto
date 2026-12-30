import {
  clone,
  create,
  equals,
  fromBinary,
  fromJson,
  toBinary,
  toJson,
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
  do: "start" | "patch" | "get" | "reload" | "apply" | "wake" | "ack" | "expire" | "hold" | "release" | "connect"
    | "submit" | "instance" | "resource" | "refer" | "unrefer";
  flags?: JsonValue;
  ok?: boolean;
  id?: string;
  agent?: string;
  late?: boolean;
  revision?: string;
  body?: JsonValue;
  status?: number;
  code?: string;
  reload_error?: string;
  answer?: JsonValue;
  audit?: Audit;
  running?: Record<string, number>;
  started?: string[];
  without_nexus?: boolean;
  instance?: string;
  project?: string;
  url?: string;
  goes_to?: string | null;
  node?: string;
  jobs_url?: string;
  subscription?: string;
  name?: string;
  owners?: string[];
  shares?: string[];
  routed?: boolean;
  routing_shares?: string[];
}
interface Rule {
  principals?: string[];
  capabilities: string[];
  project: string;
  instances?: string[];
}
interface Policy {
  groups: Record<string, string[]>;
  rules: Rule[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/flow_runtime_settings_v1.json", import.meta.url), "utf8"),
) as {
  modes: { id: string; value: JsonValue; number: number; written: JsonValue; patch_ok: boolean }[];
  snapshots: { id: string; state: string; body: JsonValue }[];
  urls: { id: string; value: string; stored: string | null }[];
  patches: { id: string; body: JsonObject; status: number }[];
  sequences: { id: string; steps: Step[] }[];
  access: { id: string; method: string; caller: string; rules: Rule[]; status: number }[];
  grants: { id: string; caller_capabilities: string[]; before: Policy; after: Policy; status: number }[];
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

const origin =
  /^([hH][tT][tT][pP][sS]?):\/\/([A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+)*|\[[0-9A-Fa-f:.]+\])(?::([1-9][0-9]{0,4}))?\/?$/;
const image = /^[A-Za-z0-9]+(?:[._:/-]+[A-Za-z0-9]+)*(?:@sha256:[0-9a-f]{64})?$/;
const networkName = /^[A-Za-z0-9][A-Za-z0-9._-]*$/;
const shareName = /^[A-Za-z0-9][A-Za-z0-9._-]*(?:\/[A-Za-z0-9_][A-Za-z0-9._-]*)*$/;
const scopeId = /^(?:prj|ins)_[A-Za-z0-9_-]+$/;
const subscriptionId = /^wh_[A-Za-z0-9_-]+$/;

/** The form of an origin that Flow stores; undefined if the URL is refused. */
function canonicalUrl(value: string): string | undefined {
  const m = origin.exec(value);
  if (!m || Number(m[3] ?? 0) > 65535) return undefined;
  const scheme = m[1]!.toLowerCase();
  const port = m[3] === undefined || m[3] === (scheme === "http" ? "80" : "443") ? "" : `:${m[3]}`;
  return `${scheme}://${m[2]!.toLowerCase()}${port}`;
}

const eachOnce = (values: string[], valid: RegExp) =>
  new Set(values).size === values.length && values.every((v) => valid.test(v));

/** Puts the URLs in their canonical form and says whether the settings are valid by themselves. */
function checkSettings(s: proto.RuntimeSettings): boolean {
  const canonical = (url: string) => canonicalUrl(url) ?? "";
  s.nexusUrls = s.nexusUrls.map(canonical);
  const jobs = s.defaultNexusJobsUrl === "" ? [] : [(s.defaultNexusJobsUrl = canonical(s.defaultNexusJobsUrl))];
  for (const d of s.scopedNexusJobsUrls) jobs.push((d.url = canonical(d.url)));
  return (
    validMode(s.autoSwitch) &&
    (s.nexusVmImage === "" || (image.test(s.nexusVmImage) && !s.nexusVmImage.includes("//"))) &&
    (s.nexusNetwork === "" || networkName.test(s.nexusNetwork)) &&
    eachOnce(s.nexusWorkerShares, shareName) &&
    eachOnce(s.nexusUrls, origin) &&
    eachOnce(jobs, origin) &&
    s.scopedNexusJobsUrls.every((d) => d.scopes.length > 0 && eachOnce(d.scopes, scopeId)) &&
    eachOnce(
      s.nexusWebhookSubscriptions.map((h) => h.subscriptionId),
      subscriptionId,
    )
  );
}

/** Whether jobs of the instance may go to url. */
const takesJobs = (s: proto.RuntimeSettings, url: string, project: string, instance: string) =>
  url !== "" &&
  (url === s.defaultNexusJobsUrl ||
    s.scopedNexusJobsUrls.some((d) => d.url === url && (d.scopes.includes(project) || d.scopes.includes(instance))));

/** The settings that came after the first ones. */
const nexusPart = (from: proto.RuntimeSettings) => {
  const s = clone(proto.RuntimeSettingsSchema, from);
  return {
    nexusVmImage: s.nexusVmImage,
    nexusNetwork: s.nexusNetwork,
    nexusWorkerShares: s.nexusWorkerShares,
    nexusUrls: s.nexusUrls,
    defaultNexusJobsUrl: s.defaultNexusJobsUrl,
    scopedNexusJobsUrls: s.scopedNexusJobsUrls,
    nexusWebhookSubscriptions: s.nexusWebhookSubscriptions,
  };
};

/** A reference for the rules of runtime_settings.proto. */
class Server {
  private settings?: proto.RuntimeSettings;
  private revision = 0n;
  private updatedAt = "";
  private updatedBy = "";
  private history = new Map<bigint, proto.RuntimeSettings>();
  private waiting: { id: string; agent: string; started: boolean }[] = [];
  private held = new Set<string>();
  private connected = new Set<string>();
  private nexusSeeded = false;
  private instances = new Map<string, Step>();
  /** By share, only those with a record. */
  private owners = new Map<string, string[]>();
  private references = new Map<string, Step>();
  private applied = 0n;
  private applyError = "";
  running: Record<string, number> = {};
  started: string[] = [];

  start(flags: JsonValue, withoutNexus: boolean, reloadError: string): boolean {
    const seed = fromJson(proto.RuntimeSettingsSchema, flags);
    if (withoutNexus) Object.assign(seed, nexusPart(create(proto.RuntimeSettingsSchema)));
    if (!this.settings) {
      if (seed.autoSwitch === AutoSwitchMode.UNSPECIFIED) seed.autoSwitch = AutoSwitchMode.OFF;
      if (!checkSettings(seed)) return false;
      this.settings = seed;
      this.revision = 1n;
      this.history.set(1n, seed);
      this.updatedAt = "2026-12-30T08:00:00Z";
      this.nexusSeeded = !withoutNexus;
    } else if (!this.nexusSeeded && !withoutNexus) {
      const next = Object.assign(clone(proto.RuntimeSettingsSchema, this.settings), nexusPart(seed));
      if (!checkSettings(next)) return false;
      this.settings = next;
      this.history.set(++this.revision, next);
      this.updatedAt = "2026-12-30T08:00:00Z";
      this.updatedBy = "";
      this.nexusSeeded = true;
    }
    this.applied = 0n;
    this.running = { auto_switch: 0, wake_controller: 0 };
    this.connected.clear();
    this.apply(this.revision, reloadError);
    return true;
  }

  reload(reloadError: string): void {
    this.apply(this.revision, reloadError);
  }

  /** One try to apply a revision; one that isn't the latest, or is applied, does nothing. */
  apply(revision: bigint, reloadError: string): void {
    if (revision !== this.revision || revision === this.applied) return;
    const settings = this.history.get(revision)!;
    this.applyError = reloadError;
    if (reloadError) return;
    const wanted: Record<string, boolean> = {
      auto_switch: settings.autoSwitch !== AutoSwitchMode.OFF,
      wake_controller: settings.wakeController,
    };
    for (const [loop, on] of Object.entries(wanted)) {
      if (on && this.running[loop] === 0) this.running[loop]++;
      else if (!on && this.running[loop]! > 0) this.running[loop]!--;
    }
    this.applied = revision;
    this.startAgents();
  }

  wake(id: string, agent: string): void {
    this.waiting.push({ id, agent, started: false });
    this.startAgents();
  }

  /** The wake was acknowledged or has expired. */
  endWake(id: string): boolean {
    const i = this.waiting.findIndex((w) => w.id === id);
    if (i >= 0) this.waiting.splice(i, 1);
    return i >= 0;
  }

  hold(agent: string, on: boolean): void {
    if (on) this.held.add(agent);
    else this.held.delete(agent);
    this.startAgents();
  }

  connect(agent: string): void {
    this.connected.add(agent);
  }

  /** One start serves all wakes that wait for the agent. */
  private startAgents(): void {
    if (!this.running.wake_controller) return;
    for (const w of this.waiting) {
      if (w.started || this.held.has(w.agent) || this.connected.has(w.agent)) continue;
      this.started.push(w.agent);
      for (const other of this.waiting) if (other.agent === w.agent) other.started = true;
    }
  }

  setInstance(step: Step): void {
    this.instances.set(step.instance!, step);
  }

  setOwners(share: string, owners: string[]): void {
    this.owners.set(share, owners);
  }

  refer(step: Step): void {
    this.references.set(step.id!, step);
  }

  unrefer(id: string): boolean {
    return this.references.delete(id);
  }

  /** Where a new job goes; null if it is refused. */
  jobDestination({ url, project, instance }: Step): string | null {
    const to = url ?? this.settings!.defaultNexusJobsUrl;
    return takesJobs(this.settings!, to, project!, instance!) ? to : null;
  }

  /** Whether next lacks something that is referred to and that the settings have now. */
  private takesAway(next: proto.RuntimeSettings): boolean {
    const has = (s: proto.RuntimeSettings, ref: Step) => [
      s.nexusUrls.includes(ref.node ?? ""),
      takesJobs(s, ref.jobs_url ?? "", ref.project!, ref.instance!),
      s.nexusWebhookSubscriptions.some((h) => h.subscriptionId === ref.subscription),
    ];
    return [...this.references.values()].some((ref) => {
      const then = has(next, ref);
      return has(this.settings!, ref).some((now, i) => now && !then[i]);
    });
  }

  /** Whether every instance that gets the default shares may use them. */
  private sharesAllowed(shares: string[]): boolean {
    return [...this.instances.values()]
      .filter((i) => !i.shares && !(i.routed && i.routing_shares))
      .every((i) =>
        shares.every((share) => {
          const owners = this.owners.get(share.split("/")[0]!);
          return !owners || owners.includes(i.instance!) || owners.includes(i.project!);
        }),
      );
  }

  patch(body: JsonValue, late: boolean, reloadError: string): { status: number; code?: string; audit?: Audit } {
    let req: proto.PatchRuntimeSettingsRequest;
    try {
      // Strict, unlike fromWireJson: an unknown field is refused.
      req = fromJson(proto.PatchRuntimeSettingsRequestSchema, body);
    } catch {
      return { status: 422 };
    }
    if (req.expectedRevision === 0n || req.expectedRevision !== this.revision) {
      return { status: 409, code: "stale_revision" };
    }
    const old = this.settings!;
    const next = clone(proto.RuntimeSettingsSchema, old);
    next.autoSwitch = req.autoSwitch ?? old.autoSwitch;
    next.wakeController = req.wakeController ?? old.wakeController;
    next.advertiseNotificationPath = req.advertiseNotificationPath ?? old.advertiseNotificationPath;
    next.nexusVmImage = req.nexusVmImage ?? old.nexusVmImage;
    next.nexusNetwork = req.nexusNetwork ?? old.nexusNetwork;
    if (req.nexusWorkerShares) next.nexusWorkerShares = req.nexusWorkerShares.shares;
    if (req.nexusUrls) next.nexusUrls = req.nexusUrls.urls;
    next.defaultNexusJobsUrl = req.defaultNexusJobsUrl ?? old.defaultNexusJobsUrl;
    if (req.scopedNexusJobsUrls) next.scopedNexusJobsUrls = req.scopedNexusJobsUrls.destinations;
    if (req.nexusWebhookSubscriptions) next.nexusWebhookSubscriptions = req.nexusWebhookSubscriptions.subscriptions;
    if (!checkSettings(next)) return { status: 422 };
    const same = (a: JsonValue, b: JsonValue) => JSON.stringify(a) === JSON.stringify(b);
    if (!same(old.nexusWorkerShares, next.nexusWorkerShares) && !this.sharesAllowed(next.nexusWorkerShares)) {
      return { status: 422 };
    }
    if (this.takesAway(next)) return { status: 422, code: "in_use" };

    // Every setting, also the empty ones.
    const all = (s: proto.RuntimeSettings) =>
      toJson(proto.RuntimeSettingsSchema, s, { alwaysEmitImplicit: true, useProtoFieldName: true }) as JsonObject;
    const [was, will] = [all(old), all(next)];
    const nexusChanges = proto.RuntimeSettingsSchema.fields
      .filter((f) => f.number > 3)
      .map((f) => ({ setting: f.name, from: was[f.name]!, to: will[f.name]! }))
      .filter((c) => !same(c.from, c.to));

    const name = (m: proto.AutoSwitchMode) => `AUTO_SWITCH_MODE_${AutoSwitchMode[m]}`;
    const changes: Audit["changes"] = [
      { setting: "auto_switch", from: name(old.autoSwitch), to: name(next.autoSwitch) },
      { setting: "wake_controller", from: old.wakeController, to: next.wakeController },
      {
        setting: "advertise_notification_path",
        from: old.advertiseNotificationPath,
        to: next.advertiseNotificationPath,
      },
    ].filter((c) => c.from !== c.to);
    changes.push(...nexusChanges);
    let audit: Audit | undefined;
    if (changes.length > 0) {
      this.settings = next;
      this.revision++;
      this.history.set(this.revision, next);
      this.updatedAt = "2026-12-30T09:00:00Z";
      this.updatedBy = "alice";
      audit = { actor: "alice", revision: String(this.revision), changes };
    }
    if (late) this.applyError = `revision ${this.revision} is being applied`;
    else this.apply(this.revision, reloadError);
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
          expect(server.start(step.flags!, step.without_nexus ?? false, step.reload_error ?? "")).toBe(step.ok);
          break;
        case "patch": {
          const done = server.patch(step.body!, step.late ?? false, step.reload_error ?? "");
          audit = done.audit;
          expect(done.status).toBe(step.status);
          expect(step.code).toBe(done.code);
          expect(step.answer !== undefined).toBe(done.status === 200);
          if (done.status !== 200) expect(equals(schema, before, server.get())).toBe(true);
          break;
        }
        case "reload":
          server.reload(step.reload_error ?? "");
          break;
        case "wake":
          server.wake(step.id!, step.agent!);
          break;
        case "apply":
          server.apply(BigInt(step.revision!), step.reload_error ?? "");
          break;
        case "ack":
        case "expire":
          expect(server.endWake(step.id!)).toBe(true);
          break;
        case "hold":
        case "release":
          server.hold(step.agent!, step.do === "hold");
          break;
        case "connect":
          server.connect(step.agent!);
          break;
        case "submit":
          expect(server.jobDestination(step)).toBe(step.goes_to);
          break;
        case "instance":
          server.setInstance(step);
          break;
        case "resource":
          server.setOwners(step.name!, step.owners!);
          break;
        case "refer":
          server.refer(step);
          break;
        case "unrefer":
          expect(server.unrefer(step.id!)).toBe(true);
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
      if (step.started) expect(server.started).toEqual(step.started);
    }
  });

  const emptyServer = () => {
    const server = new Server();
    expect(server.start({}, false, "")).toBe(true);
    return server;
  };

  it.each(vectors.urls)("url $id", ({ value, stored }) => {
    for (const patch of [
      { nexus_urls: { urls: [value] } },
      { default_nexus_jobs_url: value },
      { scoped_nexus_jobs_urls: { destinations: [{ url: value, scopes: ["prj_1"] }] } },
    ] as JsonObject[]) {
      const server = emptyServer();
      const { status } = server.patch({ expected_revision: "1", ...patch }, false, "");
      expect(status).toBe(stored === null ? 422 : 200);
      const s = server.get().settings!;
      const urls = [...s.nexusUrls, s.defaultNexusJobsUrl, ...s.scopedNexusJobsUrls.map((d) => d.url)];
      expect(urls.filter((u) => u !== "")).toEqual(stored === null ? [] : [stored]);
    }
  });

  it.each(vectors.patches)("patch $id", ({ body, status }) => {
    expect(emptyServer().patch({ expected_revision: "1", ...body }, false, "").status).toBe(status);
  });

  it("has no place for a secret or a path on the host", () => {
    const names = (m: DescMessage): string[] => m.fields.flatMap((f) => [f.name, ...(f.message ? names(f.message) : [])]);
    const all = [...names(proto.GetRuntimeSettingsResponseSchema), ...names(proto.PatchRuntimeSettingsRequestSchema)];
    const suspect = /secret|token|password|credential|key|cert|file|path/;
    expect(new Set(all.filter((n) => suspect.test(n)))).toEqual(new Set(["advertise_notification_path"]));
    expect(proto.NexusWebhookSubscriptionSchema.fields.map((f) => f.name)).toEqual(["subscription_id"]);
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
    expect(
      write({
        expectedRevision: 4n,
        nexusVmImage: "",
        nexusNetwork: "",
        nexusWorkerShares: {},
        nexusUrls: {},
        defaultNexusJobsUrl: "",
        scopedNexusJobsUrls: {},
        nexusWebhookSubscriptions: {},
      }),
    ).toBe(
      '{"expected_revision":"4","nexus_vm_image":"","nexus_network":"","nexus_worker_shares":{},"nexus_urls":{},"default_nexus_jobs_url":"","scoped_nexus_jobs_urls":{},"nexus_webhook_subscriptions":{}}',
    );
  });

  const rights = ["settings:read", "settings:write"];
  const isGlobal = (r: Rule) => r.project === "*" && !r.instances?.length;
  // Only a global rule gives a right, by name or with "*".
  const gives = (r: Rule, right: string) =>
    isGlobal(r) && (r.capabilities.includes(right) || r.capabilities.includes("*"));
  const naming = (p: Policy) => p.rules.filter((r) => rights.some((right) => r.capabilities.includes(right)));
  /** Who has which right: the entries of the rules, and the members of their groups. */
  const holders = (p: Policy) =>
    new Set(
      p.rules.flatMap((r) =>
        rights
          .filter((right) => gives(r, right))
          .flatMap((right) =>
            r
              .principals!.flatMap((e) => [e, ...(e.startsWith("group:") ? (p.groups[e.slice(6)] ?? []) : [])])
              .map((who) => `${right} ${who}`),
          ),
      ),
    );

  it.each(vectors.access)("access $id", ({ method, caller, rules, status }) => {
    const need = ({ GET: ["settings:read"], PATCH: rights } as Record<string, string[]>)[method]!;
    expect(need).toBeDefined();
    // The kind of caller makes no difference.
    expect(["person", "service"]).toContain(caller);
    const allowed = need.every((right) => rules.some((r) => gives(r, right)));
    expect(allowed ? 200 : 403).toBe(status);
  });

  it.each(vectors.grants)("grant $id", ({ caller_capabilities, before, after, status }) => {
    const facts = (p: Policy) => JSON.stringify([[...holders(p)].sort(), naming(p)]);
    const allowed =
      caller_capabilities.includes("policy:super_admin") ||
      (caller_capabilities.includes("policy:operate") && facts(before) === facts(after));
    expect(!allowed ? 403 : naming(after).every(isGlobal) ? 200 : 422).toBe(status);
  });
});
