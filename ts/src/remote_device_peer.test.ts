import type { DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ClaimRemoteDeviceOwnershipRequestSchema,
  ClaimRemoteDeviceOwnershipResponseSchema,
  ClusterStateSnapshotSchema,
  ConfirmRemoteDevicePeerLeaseRequestSchema,
  ConfirmRemoteDevicePeerLeaseResponseSchema,
  CreateRemoteDevicePeerBridgeRequestSchema,
  CreateRemoteDevicePeerBridgeResponseSchema,
  DeleteRemoteDevicePeerBridgeRequestSchema,
  NotifyRemoteDevicePeerLeaseEndedRequestSchema,
  PeerAttachRemoteDeviceRequestSchema,
  PeerAttachRemoteDeviceResponseSchema,
  PeerExtendRemoteDeviceLeaseRequestSchema,
  PeerLeaseRemoteDeviceRequestSchema,
  PeerUnleaseRemoteDeviceRequestSchema,
  QueryLocalRemoteDevicesRequestSchema,
  QueryLocalRemoteDevicesResponseSchema,
  RecordRemoteDeviceCoverageRequestSchema,
  RecordRemoteDeviceCoverageResponseSchema,
  ReleaseRemoteDeviceOwnershipRequestSchema,
  ReleaseRemoteDeviceOwnershipResponseSchema,
  RemoteDevicePeerErrorCode,
  RemoteDevicePeerErrorSchema,
  RemoteDevicePeerStreamCloseFrameSchema,
  RemoteDevicePeerStreamOpenRequestSchema,
  RemoteDevicePeerStreamOpenResponseSchema,
  RenewRemoteDeviceOwnershipRequestSchema,
  RenewRemoteDeviceOwnershipResponseSchema,
  ResolveRemoteDevicePeerVmRequestSchema,
  ResolveRemoteDevicePeerVmResponseSchema,
  SyncRemoteDeviceLeaseProjectionRequestSchema,
  SyncRemoteDeviceLeaseProjectionResponseSchema,
  UpdateRemoteDevicePeerBridgeRequestSchema,
  UpdateRemoteDevicePeerBridgeResponseSchema,
  fromWireJsonString,
  toWireJson,
} from "./index.js";

/** Reads a sample and checks that it is written back unchanged. */
const readFile = <D extends DescMessage>(schema: D, name: string) => {
  const url = new URL(`../../samples/nexus/v1/${name}.json`, import.meta.url);
  const raw = readFileSync(url, "utf8");
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

const read = <D extends DescMessage>(schema: D, name: string) => readFile(schema, `remote_device_peer_${name}`);

describe("remote device peer messages", () => {
  it("round-trips the local query", () => {
    const request = read(QueryLocalRemoteDevicesRequestSchema, "query_request");
    expect(request.caller?.credentialScopes).toEqual(["device:use"]);
    const { devices } = read(QueryLocalRemoteDevicesResponseSchema, "query_response");
    expect(devices.map((d) => d.activeLeaseGeneration)).toEqual([7n, 0n]);
    expect(request.expectedRegistrationEpoch).toBe(3n);
    expect(devices.map((d) => d.registrationEpoch)).toEqual([3n, 1n]);
  });

  it("round-trips the lease calls", () => {
    expect(read(PeerLeaseRemoteDeviceRequestSchema, "lease_request").caller?.originNodeId).toBe("node-c");
    expect(read(PeerExtendRemoteDeviceLeaseRequestSchema, "extend_request").expectedLeaseGeneration).toBe(7n);
    expect(read(PeerUnleaseRemoteDeviceRequestSchema, "unlease_request").leaseGeneration).toBe(7n);
  });

  it("round-trips the attach of a VM and of a job", () => {
    const vm = read(PeerAttachRemoteDeviceRequestSchema, "attach_request_vm");
    expect(vm.target?.target).toMatchObject({ case: "vm", value: { vmId: "vm-1", vmInstanceId: "run-1" } });
    const job = read(PeerAttachRemoteDeviceRequestSchema, "attach_request_job");
    expect(job.target?.target).toMatchObject({ case: "job", value: { jobId: "job-1", attemptId: "attempt-2" } });
    for (const msg of [vm, job]) expect(msg.caller?.originNodeId).toBe(msg.targetNodeId);
    expect(job.workerPrincipal).not.toBe(job.caller?.subject);
    expect(job.ttlSec).toBe(3600n);
    expect(read(PeerAttachRemoteDeviceResponseSchema, "attach_response").leaseGeneration).toBe(7n);
    expect(read(RemoteDevicePeerErrorSchema, "error_request_id_conflict").code).toBe(
      RemoteDevicePeerErrorCode.REQUEST_ID_CONFLICT,
    );
  });

  it("names an attached job by target only", () => {
    for (const msg of [
      read(CreateRemoteDevicePeerBridgeRequestSchema, "bridge_create_request_job"),
      read(UpdateRemoteDevicePeerBridgeRequestSchema, "bridge_update_request_job"),
      read(DeleteRemoteDevicePeerBridgeRequestSchema, "bridge_delete_request_job"),
      read(ConfirmRemoteDevicePeerLeaseRequestSchema, "confirm_request_job"),
      read(NotifyRemoteDevicePeerLeaseEndedRequestSchema, "lease_ended_request_job"),
    ]) {
      expect(msg.target?.target.case).toBe("job");
      expect([msg.vmId, msg.vmInstanceId]).toEqual(["", ""]);
    }
  });

  it("tells a committed lease from a pending one", () => {
    expect(read(ConfirmRemoteDevicePeerLeaseResponseSchema, "confirm_response")).toMatchObject({ active: true, committed: false });
    expect(read(ConfirmRemoteDevicePeerLeaseResponseSchema, "confirm_response_committed").committed).toBe(true);
    expect(read(RemoteDevicePeerStreamOpenRequestSchema, "stream_open_request_job").vmId).toBe("");
  });

  it("refuses a target with a VM and a job", () => {
    const raw = '{"target":{"vm":{"vm_id":"vm-1"},"job":{"job_id":"job-1"}}}';
    expect(() => fromWireJsonString(DeleteRemoteDevicePeerBridgeRequestSchema, raw)).toThrow();
  });

  it("round-trips VM resolution and bridges", () => {
    expect(read(ResolveRemoteDevicePeerVmRequestSchema, "resolve_vm_request").vmRef).toBe("build-vm");
    expect(read(ResolveRemoteDevicePeerVmResponseSchema, "resolve_vm_response").vmInstanceId).toBe("run-1");
    expect(read(CreateRemoteDevicePeerBridgeRequestSchema, "bridge_create_request").vmInstanceId).toBe("run-1");
    expect(read(CreateRemoteDevicePeerBridgeResponseSchema, "bridge_create_response").endpoint).toBe("10.0.0.1:5555");
    expect(read(UpdateRemoteDevicePeerBridgeRequestSchema, "bridge_update_request").caller?.subject).toBe("u-1");
    expect(read(UpdateRemoteDevicePeerBridgeResponseSchema, "bridge_update_response").leaseGeneration).toBe(7n);
    expect(read(DeleteRemoteDevicePeerBridgeRequestSchema, "bridge_delete_request").reason).toBe("released");
  });

  it("round-trips lease confirmation and end", () => {
    expect(read(ConfirmRemoteDevicePeerLeaseRequestSchema, "confirm_request").vmNodeId).toBe("node-b");
    expect(read(ConfirmRemoteDevicePeerLeaseResponseSchema, "confirm_response").active).toBe(true);
    const stale = read(ConfirmRemoteDevicePeerLeaseResponseSchema, "confirm_response_stale");
    expect(stale.active).toBe(false);
    expect(stale.error?.code).toBe(RemoteDevicePeerErrorCode.STALE_GENERATION);
    expect(read(NotifyRemoteDevicePeerLeaseEndedRequestSchema, "lease_ended_request").reason).toBe("vm stopped");
  });

  it("round-trips the stream frames and the error", () => {
    expect(read(RemoteDevicePeerStreamOpenRequestSchema, "stream_open_request").leaseGeneration).toBe(7n);
    expect(read(RemoteDevicePeerStreamOpenResponseSchema, "stream_open_response").ok).toBe(true);
    expect(read(RemoteDevicePeerStreamOpenResponseSchema, "stream_open_response_refused").ok).toBe(false);
    expect(read(RemoteDevicePeerStreamCloseFrameSchema, "stream_close").side).toBe("tcp");
    expect(read(RemoteDevicePeerErrorSchema, "error").code).toBe(RemoteDevicePeerErrorCode.VM_INSTANCE_MISMATCH);
    const stale = read(RemoteDevicePeerErrorSchema, "error_stale_epoch");
    expect(stale.code).toBe(RemoteDevicePeerErrorCode.STALE_REGISTRATION_EPOCH);
    expect(stale.registrationEpoch).toBe(3n);
  });

  it("round-trips the ownership calls", () => {
    const claim = read(ClaimRemoteDeviceOwnershipRequestSchema, "ownership_claim_request");
    const claimed = read(ClaimRemoteDeviceOwnershipResponseSchema, "ownership_claim_response");
    expect(claimed.registrationEpoch).toBe(claim.expectedPrevEpoch + 1n);
    expect(claimed.projectionRevision).toBe(0n);
    const renew = read(RenewRemoteDeviceOwnershipRequestSchema, "ownership_renew_request");
    expect(renew.expectedRegistrationEpoch).toBe(claimed.registrationEpoch);
    expect(read(RenewRemoteDeviceOwnershipResponseSchema, "ownership_renew_response").registrationEpoch).toBe(3n);
    expect(read(ReleaseRemoteDeviceOwnershipRequestSchema, "ownership_release_request").sessionId).toBe("session-2");
    expect(read(ReleaseRemoteDeviceOwnershipResponseSchema, "ownership_release_response").released).toBe(true);
    expect(read(RecordRemoteDeviceCoverageRequestSchema, "ownership_coverage_request").coveredAtIndex).toBe(120n);
    expect(read(RecordRemoteDeviceCoverageResponseSchema, "ownership_coverage_response").nodeId).toBe("node-a");
  });

  it("orders the lease projection and clears it without a lease", () => {
    const grant = read(SyncRemoteDeviceLeaseProjectionRequestSchema, "ownership_lease_projection_request");
    expect(grant.lease?.leaseId).toBe("l1");
    const synced = read(SyncRemoteDeviceLeaseProjectionResponseSchema, "ownership_lease_projection_response");
    expect(synced.projectionRevision).toBe(grant.expectedProjectionRevision + 1n);
    const clear = read(SyncRemoteDeviceLeaseProjectionRequestSchema, "ownership_lease_projection_clear_request");
    expect(clear.lease).toBeUndefined();
    expect(clear.expectedProjectionRevision).toBe(synced.projectionRevision);
  });

  it("keeps tombstones in the cluster snapshot", () => {
    const { remoteDevices } = readFile(ClusterStateSnapshotSchema, "cluster_state_snapshot_remote_devices");
    expect(remoteDevices.map((d) => [d.active, d.registrationEpoch])).toEqual([
      [true, 3n],
      [false, 5n],
    ]);
    expect(remoteDevices[0]?.lease?.vmId).toBe("vm-1");
    expect(remoteDevices[1]?.lease).toBeUndefined();
  });
});
