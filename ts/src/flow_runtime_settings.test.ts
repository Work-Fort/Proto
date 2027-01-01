import {
  clone,
  create,
  enumFromJson,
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
import { isIPv4, isIPv6 } from "node:net";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Audit {
  actor: string;
  revision: string;
  changes: { setting: string; from: JsonValue; to: JsonValue }[];
}
interface Step {
  do: "start" | "patch" | "get" | "reload" | "apply" | "wake" | "ack" | "expire" | "hold" | "release" | "connect"
    | "submit" | "instance" | "resource" | "refer" | "unrefer"
    | "trust" | "contact" | "replay" | "reconcile" | "admit" | "launch";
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
  without_worker_timeout?: boolean;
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
  credentials?: Record<string, string[]>;
  config_dir_urls?: string[];
  daemon_routing_shares?: string[];
  unlimited?: boolean;
  origins?: JsonValue;
  purpose?: string;
  sends?: string[];
  asks?: string[];
  unavailable?: string[];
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
  worker_timeouts: { id: string; value?: JsonValue; seconds: number | null; stored: number | null }[];
  sequences: { id: string; steps: Step[] }[];
  access: { id: string; method: string; caller: string; rules: Rule[]; status: number }[];
  origin_access: { id: string; method: string; rules: Rule[]; status: number }[];
  grants: { id: string; caller_capabilities: string[]; before: Policy; after: Policy; status: number }[];
};

const { AutoSwitchMode, NexusCredential, NexusPurpose } = proto;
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

const origin = /^([hH][tT][tT][pP][sS]?):\/\/(\[[0-9A-Fa-f:.]+\]|[A-Za-z0-9._-]+)(?::([1-9][0-9]{0,4}))?\/?$/;
const hostName = /^[a-z0-9_](?:[a-z0-9_-]{0,61}[a-z0-9_])?(?:\.[a-z0-9_](?:[a-z0-9_-]{0,61}[a-z0-9_])?)*$/;
const numericHost = /(?:^|\.)(?:[0-9]+|0x[0-9a-f]*)$/;
const folderName = /^[a-z0-9][a-z0-9._-]{0,127}$/;
const image = /^[A-Za-z0-9]+(?:[._:/-]+[A-Za-z0-9]+)*(?:@sha256:[0-9a-f]{64})?$/;
const networkName = /^[A-Za-z0-9][A-Za-z0-9._-]*$/;
const shareName = /^[A-Za-z0-9][A-Za-z0-9._-]*(?:\/[A-Za-z0-9_][A-Za-z0-9._-]*)*$/;
const scopeId = /^(?:prj|ins)_[A-Za-z0-9_-]+$/;
const subscriptionId = /^wh_[A-Za-z0-9_-]+$/;

/** The form of a lowercase host that Flow stores; undefined if it is refused. */
function canonicalHost(host: string): string | undefined {
  if (host.startsWith("[")) {
    const ip = host.slice(1, -1);
    if (!isIPv6(ip)) return undefined;
    // The URL parser writes IPv6 addresses as RFC 5952 does.
    const canonical = new URL(`http://[${ip}]`).hostname;
    return /^\[::ffff:[0-9a-f]+:[0-9a-f]+\]$/.test(canonical) ? undefined : canonical;
  }
  const valid = numericHost.test(host) ? isIPv4(host) : host.length <= 253 && hostName.test(host);
  return valid ? host : undefined;
}

/** The form of an origin that Flow stores; undefined if the URL is refused. */
function canonicalUrl(value: string): string | undefined {
  const m = origin.exec(value);
  if (!m || Number(m[3] ?? 0) > 65535) return undefined;
  const host = canonicalHost(m[2]!.toLowerCase());
  if (host === undefined) return undefined;
  const scheme = m[1]!.toLowerCase();
  const port = m[3] === undefined || m[3] === (scheme === "http" ? "80" : "443") ? "" : `:${m[3]}`;
  return `${scheme}://${host}${port}`;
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

/** The job destinations, the default first. */
const jobUrls = (s: proto.RuntimeSettings) => [
  ...(s.defaultNexusJobsUrl ? [s.defaultNexusJobsUrl] : []),
  ...s.scopedNexusJobsUrls.map((d) => d.url),
];

const originKey = (o: proto.TrustedNexusOrigin) => `${o.url} ${o.purpose} ${o.credential}`;

/** A reference for the rules of runtime_settings.proto and nexus_origins.proto. */
class Server {
  private trusted: proto.TrustedNexusOrigin[] = [];
  private trustedRevision = 0n;
  private trustedAt = "";
  private trustedBy = "";
  /** What this run sends for each purpose. */
  private uses = new Map<proto.NexusPurpose, proto.NexusCredential[]>();
  /** --nexus-routing-shares */
  private routing?: string[];
  private settings?: proto.RuntimeSettings;
  private revision = 0n;
  private updatedAt = "";
  private updatedBy = "";
  private history = new Map<bigint, proto.RuntimeSettings>();
  private waiting: { id: string; agent: string; started: boolean }[] = [];
  private held = new Set<string>();
  private connected = new Set<string>();
  private nexusSeeded = false;
  private timeoutSeeded = false;
  private instances = new Map<string, Step>();
  /** By share, only those with a record. */
  private owners = new Map<string, string[]>();
  private references = new Map<string, Step>();
  private applied = 0n;
  private applyError = "";
  running: Record<string, number> = {};
  started: string[] = [];

  /** approveAll is for the tests of single values. */
  constructor(private readonly approveAll = false) {}

  start(step: Omit<Step, "do">): boolean {
    const withoutNexus = step.without_nexus ?? false;
    const seed = fromJson(proto.RuntimeSettingsSchema, step.flags!);
    if (seed.nexusUrls.length === 0) seed.nexusUrls = [...(step.config_dir_urls ?? [])];
    const importsNexus = !this.nexusSeeded && !withoutNexus;
    if (withoutNexus) Object.assign(seed, nexusPart(create(proto.RuntimeSettingsSchema)));
    const knowsTimeout = !withoutNexus && !step.without_worker_timeout;
    seed.workerTimeoutSeconds = knowsTimeout ? (seed.workerTimeoutSeconds ?? 7200) : undefined;
    if (!this.settings) {
      if (seed.autoSwitch === AutoSwitchMode.UNSPECIFIED) seed.autoSwitch = AutoSwitchMode.OFF;
      if (!checkSettings(seed)) return false;
      this.settings = seed;
      this.revision = 1n;
      this.history.set(1n, seed);
      this.updatedAt = "2026-12-30T08:00:00Z";
      this.nexusSeeded = !withoutNexus;
      this.timeoutSeeded = knowsTimeout;
    } else if (!this.nexusSeeded && !withoutNexus) {
      const next = Object.assign(clone(proto.RuntimeSettingsSchema, this.settings), nexusPart(seed));
      if (!checkSettings(next)) return false;
      this.settings = next;
      this.history.set(++this.revision, next);
      this.updatedAt = "2026-12-30T08:00:00Z";
      this.updatedBy = "";
      this.nexusSeeded = true;
    }
    if (knowsTimeout && !this.timeoutSeeded) {
      this.settings = clone(proto.RuntimeSettingsSchema, this.settings);
      this.settings.workerTimeoutSeconds = seed.workerTimeoutSeconds;
      this.history.set(++this.revision, this.settings);
      this.updatedAt = "2026-12-30T08:00:00Z";
      this.updatedBy = "";
      this.timeoutSeeded = true;
    }
    const use = (purpose: string, otherwise: string) =>
      (step.credentials?.[purpose] ?? [otherwise]).map((c) => enumFromJson(proto.NexusCredentialSchema, c));
    const jobs = use("NEXUS_PURPOSE_JOBS", "NEXUS_CREDENTIAL_JOBS_KEY");
    this.uses = new Map([
      [NexusPurpose.WORKERS, use("NEXUS_PURPOSE_WORKERS", "NEXUS_CREDENTIAL_WORKER_KEY")],
      [NexusPurpose.JOBS, jobs],
      [NexusPurpose.WEBHOOK_REPLAY, jobs],
    ]);
    this.routing = step.daemon_routing_shares;
    if (importsNexus) this.seedTrusted();
    this.applied = 0n;
    this.running = { auto_switch: 0, wake_controller: 0 };
    this.connected.clear();
    this.apply(this.revision, step.reload_error ?? "");
    return true;
  }

  /**
   * Approves the servers of the first import, for what they are used for there. A
   * node gets no approval that would give it the credential for jobs.
   */
  private seedTrusted(): void {
    const approve = (url: string, purpose: proto.NexusPurpose) =>
      this.uses
        .get(purpose)!
        .forEach((credential) =>
          this.trusted.push(create(proto.TrustedNexusOriginSchema, { url, credential, purpose })),
        );
    this.settings!.nexusUrls.forEach((url) => approve(url, NexusPurpose.WORKERS));
    for (const url of jobUrls(this.settings!)) {
      approve(url, NexusPurpose.JOBS);
      approve(url, NexusPurpose.WEBHOOK_REPLAY);
    }
    this.sortTrusted();
    this.trustedRevision = 1n;
    this.trustedAt = "2026-12-30T08:00:00Z";
  }

  private sortTrusted(): void {
    this.trusted.sort((a, b) =>
      a.url !== b.url ? (a.url < b.url ? -1 : 1) : a.purpose - b.purpose || a.credential - b.credential,
    );
  }

  /** Whether url is approved for the purpose with everything that Flow would send. */
  private mayContact(url: string, purpose: proto.NexusPurpose): boolean {
    return this.missing(url, purpose).length === 0;
  }

  /** The credentials in use for the purpose that url isn't approved for. */
  private missing(url: string, purpose: proto.NexusPurpose): proto.NexusCredential[] {
    if (this.approveAll) return [];
    return (this.uses.get(purpose) ?? []).filter(
      (c) => !this.trusted.some((o) => o.url === url && o.credential === c && o.purpose === purpose),
    );
  }

  /** The settings with a server that isn't approved for its use. */
  private untrusted(s: proto.RuntimeSettings): string[] {
    const uses: [string, proto.NexusPurpose, string[]][] = [
      ["nexus_urls", NexusPurpose.WORKERS, s.nexusUrls],
      ["default_nexus_jobs_url", NexusPurpose.JOBS, s.defaultNexusJobsUrl ? [s.defaultNexusJobsUrl] : []],
      ["scoped_nexus_jobs_urls", NexusPurpose.JOBS, s.scopedNexusJobsUrls.map((d) => d.url)],
    ];
    return uses.filter(([, purpose, urls]) => !urls.every((u) => this.mayContact(u, purpose))).map(([name]) => name);
  }

  /** The servers in use that Flow may send nothing to. */
  private blocked(): MessageInitShape<typeof proto.NexusBlockedUseSchema>[] {
    if (!this.settings) return [];
    const nodes = this.settings.nexusUrls;
    const jobs = jobUrls(this.settings);
    const refs = [...this.references.values()];
    const pinned = (urls: (string | undefined)[]) => urls.filter((u) => u !== undefined);
    const uses: [proto.NexusPurpose, string[], string[]][] = [
      [NexusPurpose.WORKERS, nodes, pinned(refs.map((r) => r.node))],
      [NexusPurpose.JOBS, jobs, pinned(refs.map((r) => r.jobs_url))],
      [NexusPurpose.WEBHOOK_REPLAY, [...jobs, ...nodes], []],
    ];
    return uses
      .flatMap(([purpose, urls, references]) =>
        [...new Set([...urls, ...references])].map((url) => ({
          url,
          purpose,
          missingApprovals: this.missing(url, purpose),
          blockedReferences: references.filter((u) => u === url).length,
        })),
      )
      .filter((b) => b.missingApprovals.length > 0)
      .sort((a, b) => (a.url !== b.url ? (a.url < b.url ? -1 : 1) : a.purpose - b.purpose));
  }

  patchTrusted(body: JsonValue): { status: number; code?: string; audit?: Audit } {
    let req: proto.PatchTrustedNexusOriginsRequest;
    try {
      req = fromJson(proto.PatchTrustedNexusOriginsRequestSchema, body);
    } catch {
      return { status: 422 };
    }
    for (const o of [...req.add, ...req.remove]) {
      const url = canonicalUrl(o.url);
      if (!url || !o.credential || !NexusCredential[o.credential] || !o.purpose || !NexusPurpose[o.purpose]) {
        return { status: 422 };
      }
      o.url = url;
    }
    const remove = new Set(req.remove.map(originKey));
    if (req.add.some((o) => remove.has(originKey(o)))) return { status: 422 };
    if (req.expectedRevision === 0n || req.expectedRevision !== this.trustedRevision) {
      return { status: 409, code: "stale_revision" };
    }
    const old = this.trusted;
    const next = old.filter((o) => !remove.has(originKey(o)));
    let changed = next.length !== old.length;
    for (const o of req.add) {
      if (next.some((have) => originKey(have) === originKey(o))) continue;
      next.push(o);
      changed = true;
    }
    let audit: Audit | undefined;
    if (changed) {
      const list = () => this.trusted.map((o) => proto.toWireJson(proto.TrustedNexusOriginSchema, o));
      const from = list();
      this.trusted = next;
      this.sortTrusted();
      this.trustedRevision++;
      this.trustedAt = "2026-12-30T09:00:00Z";
      this.trustedBy = "root";
      audit = {
        actor: "root",
        revision: String(this.trustedRevision),
        changes: [{ setting: "trusted_nexus_origins", from, to: list() }],
      };
    }
    this.apply(this.revision, "");
    return { status: 200, audit };
  }

  getTrusted(): proto.GetTrustedNexusOriginsResponse {
    return create(proto.GetTrustedNexusOriginsResponseSchema, {
      origins: this.trusted,
      revision: this.trustedRevision,
      credentialsInUse: [...this.uses].map(([purpose, credentials]) => ({ purpose, credentials })),
      updatedAt: this.trustedAt ? timestampFromDate(new Date(this.trustedAt)) : undefined,
      updatedBy: this.trustedBy,
      blocked: this.blocked(),
    });
  }

  /** What Flow sends to url for the purpose: undefined if it sends nothing. */
  contact({ url, purpose }: Step): string[] | undefined {
    const p = enumFromJson(proto.NexusPurposeSchema, purpose!);
    if (!this.mayContact(url!, p)) return undefined;
    return this.uses.get(p)!.map((c) => `NEXUS_CREDENTIAL_${NexusCredential[c]}`);
  }

  /** Whom Flow asks for missed webhook events, and whose are unavailable. */
  replay(): { asks: string[]; unavailable: string[] } {
    const urls = [...new Set([...jobUrls(this.settings!), ...this.settings!.nexusUrls])];
    const may = (url: string) => this.mayContact(url, NexusPurpose.WEBHOOK_REPLAY);
    return { asks: urls.filter(may), unavailable: urls.filter((url) => !may(url)) };
  }

  /** The server that Flow contacts for a run or job, only ever the one it is pinned to; null if that is blocked. */
  reconcile(id: string): string | null {
    const ref = this.references.get(id)!;
    const [url, purpose] = ref.node ? [ref.node, NexusPurpose.WORKERS] : [ref.jobs_url!, NexusPurpose.JOBS];
    return this.mayContact(url, purpose) ? url : null;
  }

  /** Records a new reference, unless the settings lack what it refers to. */
  admit(ref: Step): boolean {
    const s = this.settings!;
    const { node, jobs_url: jobs, subscription } = ref;
    if (node && !(s.nexusUrls.includes(node) && this.mayContact(node, NexusPurpose.WORKERS))) return false;
    if (jobs && !(takesJobs(s, jobs, ref.project!, ref.instance!) && this.mayContact(jobs, NexusPurpose.JOBS))) {
      return false;
    }
    if (subscription && !s.nexusWebhookSubscriptions.some((h) => h.subscriptionId === subscription)) return false;
    this.references.set(ref.id!, ref);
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
    // A missing approval holds back only the use of that server.
    const [untrusted] = this.untrusted(settings);
    if (untrusted) this.applyError = `${untrusted} has a server that is not approved for the credentials in use`;
    const wanted: Record<string, boolean> = {
      auto_switch: settings.autoSwitch !== AutoSwitchMode.OFF,
      wake_controller: settings.wakeController,
    };
    for (const [loop, on] of Object.entries(wanted)) {
      if (on && this.running[loop] === 0) this.running[loop]++;
      else if (!on && this.running[loop]! > 0) this.running[loop]!--;
    }
    if (!untrusted) this.applied = revision;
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
    return takesJobs(this.settings!, to, project!, instance!) && this.mayContact(to, NexusPurpose.JOBS) ? to : null;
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

  /** The shares of the instance's workers, unless they are the defaults. */
  private ownShares(i: Step): string[] | undefined {
    return (i.routed ? (i.routing_shares ?? this.routing) : undefined) ?? i.shares;
  }

  /**
   * Whether workers of the instance may use the share. Without a record, only the
   * shares that Flow gives out by default are open.
   */
  private mayUse(i: Step, share: string, defaults: string[]): boolean {
    const slash = share.indexOf("/");
    const names = [share];
    if (slash >= 0 && folderName.test(share.slice(slash + 1))) names.push(`${share.slice(0, slash)}/*`);
    const records = names.map((n) => this.owners.get(n)).filter((owners) => owners !== undefined);
    if (i.unlimited || records.some((owners) => owners.includes(i.instance!) || owners.includes(i.project!))) return true;
    return records.length === 0 && (defaults.includes(share) || (this.routing?.includes(share) ?? false));
  }

  /** Whether every instance that gets the default shares may use them. */
  private sharesAllowed(defaults: string[]): boolean {
    return [...this.instances.values()]
      .filter((i) => !this.ownShares(i))
      .every((i) => defaults.every((share) => this.mayUse(i, share, defaults)));
  }

  mayLaunch(instance: string): boolean {
    const i = this.instances.get(instance)!;
    const defaults = this.settings!.nexusWorkerShares;
    return (this.ownShares(i) ?? defaults).every((share) => this.mayUse(i, share, defaults));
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
    next.workerTimeoutSeconds = req.workerTimeoutSeconds ?? old.workerTimeoutSeconds;
    if (!checkSettings(next)) return { status: 422 };
    const same = (a: JsonValue, b: JsonValue) => JSON.stringify(a) === JSON.stringify(b);
    // Every setting, also the empty ones.
    const all = (s: proto.RuntimeSettings) =>
      toJson(proto.RuntimeSettingsSchema, s, { alwaysEmitImplicit: true, useProtoFieldName: true }) as JsonObject;
    const [was, will] = [all(old), all(next)];
    if (this.untrusted(next).some((name) => !same(was[name]!, will[name]!))) {
      return { status: 422, code: "untrusted_origin" };
    }
    if (!same(old.nexusWorkerShares, next.nexusWorkerShares) && !this.sharesAllowed(next.nexusWorkerShares)) {
      return { status: 422 };
    }
    if (this.takesAway(next)) return { status: 422, code: "in_use" };

    const laterChanges = proto.RuntimeSettingsSchema.fields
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
    changes.push(...laterChanges);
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
    const trustedSchema = proto.GetTrustedNexusOriginsResponseSchema;
    for (const step of steps) {
      const before = server.get();
      const beforeTrusted = server.getTrusted();
      let audit: Audit | undefined;
      switch (step.do) {
        case "start":
          expect(server.start(step)).toBe(step.ok);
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
        case "trust": {
          const done = server.patchTrusted(step.body!);
          audit = done.audit;
          expect(done.status).toBe(step.status);
          expect(step.code).toBe(done.code);
          expect(step.origins !== undefined).toBe(done.status === 200);
          if (done.status !== 200) {
            expect(equals(schema, before, server.get())).toBe(true);
            expect(equals(trustedSchema, beforeTrusted, server.getTrusted())).toBe(true);
          }
          break;
        }
        case "contact":
          expect(server.contact(step)).toEqual(step.sends);
          break;
        case "replay":
          expect(server.replay()).toEqual({ asks: step.asks, unavailable: step.unavailable });
          break;
        case "reconcile":
          expect(server.reconcile(step.id!)).toBe(step.goes_to);
          break;
        case "admit":
          expect(server.admit(step)).toBe(step.ok);
          break;
        case "launch":
          expect(server.mayLaunch(step.instance!)).toBe(step.ok);
          break;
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
      if (step.origins !== undefined) {
        expect(proto.toWireJson(trustedSchema, server.getTrusted())).toEqual(step.origins);
        check(trustedSchema, step.origins);
      }
      if (step.running) expect(server.running).toEqual(step.running);
      if (step.started) expect(server.started).toEqual(step.started);
    }
  });

  const emptyServer = () => {
    const server = new Server(true);
    expect(server.start({ flags: {} })).toBe(true);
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

  // An explicit 0 (unlimited) is never the same as an absent field.
  it.each(vectors.worker_timeouts)("worker timeout $id", ({ value, seconds, stored }) => {
    const body: JsonObject = value === undefined ? {} : { worker_timeout_seconds: value };
    for (const schema of [proto.RuntimeSettingsSchema, proto.PatchRuntimeSettingsRequestSchema]) {
      if (stored === null) {
        expect(() => proto.fromWireJson(schema, body)).toThrow();
        continue;
      }
      const msg = fromBinary(schema, toBinary(schema, proto.fromWireJson(schema, body)));
      expect(msg.workerTimeoutSeconds).toBe(seconds ?? undefined);
      expect(proto.toWireJson(schema, msg)).toEqual(seconds === null ? {} : { worker_timeout_seconds: seconds });
    }
    const server = new Server();
    expect(server.start({ flags: { worker_timeout_seconds: 3600 } })).toBe(true);
    const { status } = server.patch({ expected_revision: "1", ...body }, false, "");
    expect(status).toBe(stored === null ? 422 : 200);
    expect(server.get().settings!.workerTimeoutSeconds).toBe(stored ?? 3600);
  });

  it("has no place for a secret or a path on the host", () => {
    const names = (m: DescMessage): string[] => m.fields.flatMap((f) => [f.name, ...(f.message ? names(f.message) : [])]);
    const all = [...names(proto.GetRuntimeSettingsResponseSchema), ...names(proto.PatchRuntimeSettingsRequestSchema)];
    const suspect = /secret|token|password|credential|key|cert|file|path/;
    expect(new Set(all.filter((n) => suspect.test(n)))).toEqual(new Set(["advertise_notification_path"]));
    // This says which kind of credential, as an enum, and nothing more about it.
    expect(proto.TrustedNexusOriginSchema.fields.map((f) => [f.name, f.fieldKind])).toEqual([
      ["url", "scalar"],
      ["credential", "enum"],
      ["purpose", "enum"],
    ]);
    expect(proto.NexusBlockedUseSchema.fields.map((f) => f.name)).toEqual([
      "url",
      "purpose",
      "missing_approvals",
      "blocked_references",
    ]);
    expect(proto.NexusWebhookSubscriptionSchema.fields.map((f) => f.name)).toEqual(["subscription_id"]);
  });

  it("writes an explicit false, 0 or OFF and leaves out what is unset", () => {
    const write = (init: MessageInitShape<typeof proto.PatchRuntimeSettingsRequestSchema>) =>
      proto.toWireJsonString(
        proto.PatchRuntimeSettingsRequestSchema,
        create(proto.PatchRuntimeSettingsRequestSchema, init),
      );
    expect(write({ expectedRevision: 4n })).toBe('{"expected_revision":"4"}');
    for (const seconds of [0, 7200]) {
      expect(write({ expectedRevision: 4n, workerTimeoutSeconds: seconds })).toBe(
        `{"expected_revision":"4","worker_timeout_seconds":${seconds}}`,
      );
    }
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
  // Only a global rule gives a right: by name, with "*" or policy:super_admin, or with
  // policy:operate, which gives all but policy:super_admin.
  const gives = (r: Rule, right: string) =>
    isGlobal(r) &&
    (["*", "policy:super_admin", right].some((c) => r.capabilities.includes(c)) ||
      (r.capabilities.includes("policy:operate") && right !== "policy:super_admin"));
  const naming = (p: Policy) => p.rules.filter((r) => rights.some((right) => r.capabilities.includes(right)));
  /** The rules that give policy:super_admin. */
  const superRules = (p: Policy) => p.rules.filter((r) => gives(r, "policy:super_admin"));
  /** Who has policy:super_admin: the entries of the rules, and the members of their groups. */
  const superAdmins = (p: Policy) =>
    new Set(
      superRules(p).flatMap((r) =>
        r.principals!.flatMap((e) => [e, ...(e.startsWith("group:") ? (p.groups[e.slice(6)] ?? []) : [])]),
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

  it.each(vectors.origin_access)("origin access $id", ({ method, rules, status }) => {
    // Any one of these is enough.
    const admins = ["policy:operate", "policy:super_admin"];
    const need = ({ GET: ["settings:read", ...admins], PATCH: admins } as Record<string, string[]>)[method]!;
    expect(need).toBeDefined();
    expect(need.some((right) => rules.some((r) => gives(r, right))) ? 200 : 403).toBe(status);
  });

  it.each(vectors.grants)("grant $id", ({ caller_capabilities, before, after, status }) => {
    // The only thing that policy:operate may not change.
    const facts = (p: Policy) => JSON.stringify([[...superAdmins(p)].sort(), superRules(p)]);
    const allowed =
      caller_capabilities.includes("policy:super_admin") ||
      (caller_capabilities.includes("policy:operate") && facts(before) === facts(after));
    expect(!allowed ? 403 : naming(after).every(isGlobal) ? 200 : 422).toBe(status);
  });
});
