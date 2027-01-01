package wire_test

import (
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

// remoteDevicePeerSamples are one lease of device rdev_1 on node-a by vm-1 on
// node-b, asked for on node-c. The device is registered to node-a with epoch 3.
func remoteDevicePeerSamples() map[string]proto.Message {
	caller := &nexusv1.PeerCallerIdentity{
		Subject: "u-1", AuthMethod: "oidc", Email: "u1@example.com",
		Groups: []string{"developers"}, OriginNodeId: "node-c",
	}
	// An attach comes from the node that authenticated the caller.
	attachCaller := &nexusv1.PeerCallerIdentity{
		Subject: "u-1", AuthMethod: "oidc", Email: "u1@example.com",
		Groups: []string{"developers"}, OriginNodeId: "node-b",
	}
	keyCaller := &nexusv1.PeerCallerIdentity{
		Subject: "agent-1", AuthMethod: "api_key", OriginNodeId: "node-c",
		CredentialScopes: []string{"device:use"},
	}
	stale := &nexusv1.RemoteDevicePeerError{
		Code:     nexusv1.RemoteDevicePeerErrorCode_REMOTE_DEVICE_PEER_ERROR_CODE_STALE_GENERATION,
		Message:  "lease generation 7 is not current",
		DeviceId: "rdev_1", LeaseId: "l1", LeaseGeneration: 7,
	}
	lease := &nexusv1.RemoteDeviceLease{
		LeaseId: "l1", DeviceId: "rdev_1", Lessee: "agent-1", VmId: "vm-1",
		LeasedAt: "2026-12-27T04:10:00Z", ExpiresAt: "2026-12-27T05:10:00Z",
		Endpoint: "10.0.0.1:5555",
	}
	jobTarget := &nexusv1.PeerRemoteDeviceTarget{Target: &nexusv1.PeerRemoteDeviceTarget_Job{
		Job: &nexusv1.PeerAttachJobTarget{JobId: "job-1", AttemptId: "attempt-2"},
	}}
	vmTarget := &nexusv1.PeerRemoteDeviceTarget{Target: &nexusv1.PeerRemoteDeviceTarget_Vm{
		Vm: &nexusv1.PeerAttachVMTarget{VmId: "vm-1", VmInstanceId: "run-1"},
	}}
	sessionGrantees := []*nexusv1.RemoteDeviceSessionGrantee{{Kind: "agent", Id: "agt_1"}, {Kind: "team", Id: "tm_1"}}
	const p = "nexus/v1/remote_device_peer_"
	return map[string]proto.Message{
		p + "query_request.json": &nexusv1.QueryLocalRemoteDevicesRequest{
			Caller: keyCaller, DeviceId: "rdev_1", ExpectedRegistrationEpoch: 3,
		},
		p + "query_response.json": &nexusv1.QueryLocalRemoteDevicesResponse{
			NodeId: "node-a",
			Devices: []*nexusv1.LocalRemoteDeviceRecord{
				{
					Device: &nexusv1.RemoteDevice{
						Id: "rdev_1", Kind: "adb", Serial: "s1", Owner: "u-1",
						Lease: &nexusv1.RemoteDeviceLease{LeaseId: "l1", DeviceId: "rdev_1", VmId: "vm-1"},
					},
					OwnerNodeId: "node-a", ActiveLeaseId: "l1", ActiveLeaseGeneration: 7, RegistrationEpoch: 3,
				},
				{
					Device:      &nexusv1.RemoteDevice{Id: "rdev_2", Kind: "adb", Serial: "s2", Owner: "u-1"},
					OwnerNodeId: "node-a", RegistrationEpoch: 1,
				},
			},
		},
		p + "query_response_session.json": &nexusv1.QueryLocalRemoteDevicesResponse{
			NodeId: "node-a",
			Devices: []*nexusv1.LocalRemoteDeviceRecord{
				{
					Device:      &nexusv1.RemoteDevice{Id: "rdev_3", Kind: "serial", Serial: "session-1", Owner: "u-1", SessionOnly: true},
					OwnerNodeId: "node-a", RegistrationEpoch: 1,
					SessionGrants: &nexusv1.RemoteDeviceSessionGrants{
						DeviceId: "rdev_3", Kind: "serial", Serial: "session-1", Grants: sessionGrantees,
					},
				},
				{
					Device:      &nexusv1.RemoteDevice{Id: "rdev_4", Kind: "serial", Serial: "session-2", Owner: "u-1", SessionOnly: true},
					OwnerNodeId: "node-a", RegistrationEpoch: 1,
					SessionGrants: &nexusv1.RemoteDeviceSessionGrants{DeviceId: "rdev_4", Kind: "serial", Serial: "session-2"},
				},
			},
		},
		p + "resolve_vm_request.json": &nexusv1.ResolveRemoteDevicePeerVmRequest{
			Caller: caller, VmRef: "build-vm", DeviceNodeId: "node-a",
		},
		p + "resolve_vm_response.json": &nexusv1.ResolveRemoteDevicePeerVmResponse{
			VmId: "vm-1", VmInstanceId: "run-1", VmOwner: "u-1", VmNodeId: "node-b",
		},
		p + "lease_request.json": &nexusv1.PeerLeaseRemoteDeviceRequest{
			Caller:            caller,
			Request:           &nexusv1.LeaseRemoteDeviceRequest{VmId: "vm-1", TtlSec: 3600},
			OidcAuthorization: "Bearer example", ExpectedRegistrationEpoch: 3,
		},
		p + "session_grants_get_request.json": &nexusv1.PeerGetRemoteDeviceSessionGrantsRequest{
			Caller: caller, ExpectedRegistrationEpoch: 3,
		},
		p + "session_grants_put_request.json": &nexusv1.PeerPutRemoteDeviceSessionGrantsRequest{
			Caller: caller, Request: &nexusv1.PutRemoteDeviceSessionGrantsRequest{Grants: sessionGrantees},
			ExpectedRegistrationEpoch: 3,
		},
		p + "session_grants_put_request_clear.json": &nexusv1.PeerPutRemoteDeviceSessionGrantsRequest{
			Caller: caller, Request: &nexusv1.PutRemoteDeviceSessionGrantsRequest{}, ExpectedRegistrationEpoch: 3,
		},
		"nexus/v1/remote_device_session.json": &nexusv1.RemoteDevice{
			Id: "rdev_3", Kind: "serial", Serial: "session-1", Owner: "u-1", SessionOnly: true,
		},
		"nexus/v1/remote_device_session_grants.json": &nexusv1.RemoteDeviceSessionGrants{
			DeviceId: "rdev_3", Kind: "serial", Serial: "session-1", Grants: sessionGrantees,
		},
		"nexus/v1/remote_device_session_grants_empty.json": &nexusv1.RemoteDeviceSessionGrants{
			DeviceId: "rdev_3", Kind: "serial", Serial: "session-1",
		},
		"nexus/v1/put_remote_device_session_grants_request.json": &nexusv1.PutRemoteDeviceSessionGrantsRequest{
			Grants: sessionGrantees,
		},
		p + "attach_request_vm.json": &nexusv1.PeerAttachRemoteDeviceRequest{
			Caller: attachCaller, WorkerPrincipal: "u-1", ExpectedOwner: "u-1",
			ExpectedRegistrationEpoch: 3, ExpectedKind: "adb", TargetNodeId: "node-b",
			Target: vmTarget, RequestId: "attach-1",
		},
		p + "attach_request_job.json": &nexusv1.PeerAttachRemoteDeviceRequest{
			Caller: attachCaller, WorkerPrincipal: "agent-1", ExpectedOwner: "u-1",
			ExpectedRegistrationEpoch: 3, ExpectedKind: "adb", ExpectedSerial: "s1",
			TargetNodeId: "node-b", Target: jobTarget, TtlSec: 3600, RequestId: "attach-2",
		},
		p + "attach_response.json": &nexusv1.PeerAttachRemoteDeviceResponse{
			LeaseId: "l1", LeaseGeneration: 7, DeviceId: "rdev_1", Endpoint: "10.0.0.1:5555",
			ExpiresAt: "2026-12-27T05:10:00Z",
		},
		p + "bridge_create_request_job.json": &nexusv1.CreateRemoteDevicePeerBridgeRequest{
			LeaseId: "l1", LeaseGeneration: 7, DeviceId: "rdev_1", DeviceKind: "adb",
			DeviceSerial: "s1", DeviceOwner: "u-1", DeviceNodeId: "node-a",
			BridgeToken: "example-token", ExpiresAt: "2026-12-27T05:10:00Z", Caller: attachCaller,
			RegistrationEpoch: 3, Target: jobTarget,
		},
		p + "bridge_update_request_job.json": &nexusv1.UpdateRemoteDevicePeerBridgeRequest{
			LeaseGeneration: 7, ExpiresAt: "2026-12-27T06:10:00Z", Caller: attachCaller,
			RegistrationEpoch: 3, Target: jobTarget,
		},
		p + "bridge_delete_request_job.json": &nexusv1.DeleteRemoteDevicePeerBridgeRequest{
			LeaseGeneration: 7, Reason: "released", RegistrationEpoch: 3, Target: jobTarget,
		},
		p + "confirm_request_job.json": &nexusv1.ConfirmRemoteDevicePeerLeaseRequest{
			LeaseGeneration: 7, DeviceId: "rdev_1", VmNodeId: "node-b",
			BridgeToken: "example-token", RegistrationEpoch: 3, Target: jobTarget,
		},
		p + "lease_ended_request_job.json": &nexusv1.NotifyRemoteDevicePeerLeaseEndedRequest{
			LeaseGeneration: 7, BridgeToken: "example-token", Reason: "job finished",
			RegistrationEpoch: 3, Target: jobTarget,
		},
		p + "error_request_id_conflict.json": &nexusv1.RemoteDevicePeerError{
			Code:     nexusv1.RemoteDevicePeerErrorCode_REMOTE_DEVICE_PEER_ERROR_CODE_REQUEST_ID_CONFLICT,
			Message:  "the lease of request attach-2 has ended",
			DeviceId: "rdev_1", LeaseId: "l1", RegistrationEpoch: 3,
		},
		p + "extend_request.json": &nexusv1.PeerExtendRemoteDeviceLeaseRequest{
			Caller:          caller,
			Request:         &nexusv1.ExtendRemoteDeviceLeaseRequest{LeaseId: "l1", TtlSec: 3600},
			ExpectedLeaseId: "l1", ExpectedLeaseGeneration: 7, ExpectedRegistrationEpoch: 3,
		},
		p + "unlease_request.json": &nexusv1.PeerUnleaseRemoteDeviceRequest{
			Caller: caller, LeaseId: "l1", LeaseGeneration: 7, Reason: "released",
			ExpectedRegistrationEpoch: 3,
		},
		p + "bridge_create_request.json": &nexusv1.CreateRemoteDevicePeerBridgeRequest{
			LeaseId: "l1", LeaseGeneration: 7, DeviceId: "rdev_1", DeviceKind: "adb",
			DeviceSerial: "s1", DeviceOwner: "u-1", VmId: "vm-1", VmInstanceId: "run-1",
			DeviceNodeId: "node-a", BridgeToken: "example-token",
			ExpiresAt: "2026-12-27T05:10:00Z", Caller: caller, RegistrationEpoch: 3,
		},
		p + "bridge_create_response.json": &nexusv1.CreateRemoteDevicePeerBridgeResponse{
			LeaseId: "l1", LeaseGeneration: 7, VmId: "vm-1", VmInstanceId: "run-1",
			VmOwner: "u-1", Endpoint: "10.0.0.1:5555", ExpiresAt: "2026-12-27T05:10:00Z",
			RegistrationEpoch: 3,
		},
		p + "bridge_update_request.json": &nexusv1.UpdateRemoteDevicePeerBridgeRequest{
			LeaseGeneration: 7, VmId: "vm-1", VmInstanceId: "run-1",
			ExpiresAt: "2026-12-27T06:10:00Z", Caller: caller, RegistrationEpoch: 3,
		},
		p + "bridge_update_response.json": &nexusv1.UpdateRemoteDevicePeerBridgeResponse{
			LeaseId: "l1", LeaseGeneration: 7, VmInstanceId: "run-1", ExpiresAt: "2026-12-27T06:10:00Z",
			RegistrationEpoch: 3,
		},
		p + "bridge_delete_request.json": &nexusv1.DeleteRemoteDevicePeerBridgeRequest{
			LeaseGeneration: 7, VmId: "vm-1", VmInstanceId: "run-1", Reason: "released", RegistrationEpoch: 3,
		},
		p + "confirm_request.json": &nexusv1.ConfirmRemoteDevicePeerLeaseRequest{
			LeaseGeneration: 7, DeviceId: "rdev_1", VmId: "vm-1", VmInstanceId: "run-1",
			VmNodeId: "node-b", BridgeToken: "example-token", RegistrationEpoch: 3,
		},
		p + "confirm_response.json": &nexusv1.ConfirmRemoteDevicePeerLeaseResponse{
			Active: true, ExpiresAt: "2026-12-27T05:10:00Z", RegistrationEpoch: 3,
		},
		p + "confirm_response_committed.json": &nexusv1.ConfirmRemoteDevicePeerLeaseResponse{
			Active: true, ExpiresAt: "2026-12-27T05:10:00Z", RegistrationEpoch: 3, Committed: true,
		},
		p + "confirm_response_stale.json": &nexusv1.ConfirmRemoteDevicePeerLeaseResponse{Error: stale},
		p + "lease_ended_request.json": &nexusv1.NotifyRemoteDevicePeerLeaseEndedRequest{
			LeaseGeneration: 7, VmId: "vm-1", VmInstanceId: "run-1",
			BridgeToken: "example-token", Reason: "vm stopped", RegistrationEpoch: 3,
		},
		p + "stream_open_request.json": &nexusv1.RemoteDevicePeerStreamOpenRequest{
			LeaseId: "l1", LeaseGeneration: 7, DeviceId: "rdev_1", VmId: "vm-1",
			VmInstanceId: "run-1", VmNodeId: "node-b", BridgeToken: "example-token",
			RegistrationEpoch: 3,
		},
		p + "stream_open_request_job.json": &nexusv1.RemoteDevicePeerStreamOpenRequest{
			LeaseId: "l1", LeaseGeneration: 7, DeviceId: "rdev_1", VmNodeId: "node-b",
			BridgeToken: "example-token", RegistrationEpoch: 3,
		},
		p + "stream_open_response.json":         &nexusv1.RemoteDevicePeerStreamOpenResponse{Ok: true, StreamId: 1},
		p + "stream_open_response_refused.json": &nexusv1.RemoteDevicePeerStreamOpenResponse{Error: stale},
		p + "stream_close.json":                 &nexusv1.RemoteDevicePeerStreamCloseFrame{Reason: "connection closed", Side: "tcp"},
		p + "error.json": &nexusv1.RemoteDevicePeerError{
			Code:     nexusv1.RemoteDevicePeerErrorCode_REMOTE_DEVICE_PEER_ERROR_CODE_VM_INSTANCE_MISMATCH,
			Message:  "vm-1 was restarted",
			DeviceId: "rdev_1", LeaseId: "l1", LeaseGeneration: 7, VmId: "vm-1", VmInstanceId: "run-1",
		},
		p + "error_stale_epoch.json": &nexusv1.RemoteDevicePeerError{
			Code:     nexusv1.RemoteDevicePeerErrorCode_REMOTE_DEVICE_PEER_ERROR_CODE_STALE_REGISTRATION_EPOCH,
			Message:  "registration epoch 3 is not current",
			DeviceId: "rdev_1", RegistrationEpoch: 3,
		},
		p + "ownership_claim_request.json": &nexusv1.ClaimRemoteDeviceOwnershipRequest{
			DeviceKey: "key-1", DeviceId: "rdev_1", OwnerNodeId: "node-a", SessionId: "session-2",
			ExpectedPrevEpoch: 2, DeviceOwner: "u-1", Kind: "adb", Serial: "s1",
			Label: "Test phone", Busy: true, ConnectedAt: "2026-12-27T04:00:00Z",
		},
		p + "ownership_claim_request_session.json": &nexusv1.ClaimRemoteDeviceOwnershipRequest{
			DeviceKey: "key-3", DeviceId: "rdev_3", OwnerNodeId: "node-a", SessionId: "session-3",
			DeviceOwner: "u-1", Kind: "serial", Serial: "session-1",
			ConnectedAt: "2026-12-27T04:00:00Z", SessionOnly: true,
		},
		p + "ownership_claim_response.json": &nexusv1.ClaimRemoteDeviceOwnershipResponse{
			DeviceKey: "key-1", DeviceId: "rdev_1", RegistrationEpoch: 3,
			LivenessExpiresAt: "2026-12-27T04:00:30Z",
		},
		p + "ownership_renew_request.json": &nexusv1.RenewRemoteDeviceOwnershipRequest{
			DeviceKey: "key-1", DeviceId: "rdev_1", OwnerNodeId: "node-a", SessionId: "session-2",
			ExpectedRegistrationEpoch: 3, Label: "Test phone", Busy: true,
		},
		p + "ownership_renew_response.json": &nexusv1.RenewRemoteDeviceOwnershipResponse{
			DeviceKey: "key-1", DeviceId: "rdev_1", RegistrationEpoch: 3,
			LivenessExpiresAt: "2026-12-27T04:00:40Z",
		},
		p + "ownership_release_request.json": &nexusv1.ReleaseRemoteDeviceOwnershipRequest{
			DeviceKey: "key-1", DeviceId: "rdev_1", OwnerNodeId: "node-a", SessionId: "session-2",
			ExpectedRegistrationEpoch: 3, Reason: "client disconnected",
		},
		p + "ownership_release_response.json": &nexusv1.ReleaseRemoteDeviceOwnershipResponse{
			DeviceKey: "key-1", DeviceId: "rdev_1", RegistrationEpoch: 3, Released: true,
		},
		p + "ownership_lease_projection_request.json": &nexusv1.SyncRemoteDeviceLeaseProjectionRequest{
			DeviceKey: "key-1", DeviceId: "rdev_1", OwnerNodeId: "node-a", SessionId: "session-2",
			ExpectedRegistrationEpoch: 3, Lease: lease,
		},
		p + "ownership_lease_projection_clear_request.json": &nexusv1.SyncRemoteDeviceLeaseProjectionRequest{
			DeviceKey: "key-1", DeviceId: "rdev_1", OwnerNodeId: "node-a", SessionId: "session-2",
			ExpectedRegistrationEpoch: 3, ExpectedProjectionRevision: 1,
		},
		p + "ownership_lease_projection_response.json": &nexusv1.SyncRemoteDeviceLeaseProjectionResponse{
			DeviceKey: "key-1", DeviceId: "rdev_1", RegistrationEpoch: 3, ProjectionRevision: 1,
		},
		p + "ownership_coverage_request.json": &nexusv1.RecordRemoteDeviceCoverageRequest{
			NodeId: "node-a", CutoverId: "cutover-1", CoveredAtIndex: 120,
		},
		p + "ownership_coverage_response.json": &nexusv1.RecordRemoteDeviceCoverageResponse{
			NodeId: "node-a", CutoverId: "cutover-1", CoveredAtIndex: 120,
		},
		"nexus/v1/cluster_state_snapshot_remote_device_session.json": &nexusv1.ClusterStateSnapshot{
			RemoteDevices: []*nexusv1.ClusterRemoteDevice{{
				DeviceKey: "key-3", DeviceId: "rdev_3", OwnerNodeId: "node-a", SessionId: "session-3",
				RegistrationEpoch: 1, Active: true, DeviceOwner: "u-1", Kind: "serial", Serial: "session-1",
				ConnectedAt: 1798344000000, LastRenewedAt: 1798344010000, LivenessExpiresAt: 1798344040000,
				UpdatedAt: 1798344010000, SessionOnly: true,
			}},
		},
		"nexus/v1/cluster_state_snapshot_remote_devices.json": &nexusv1.ClusterStateSnapshot{
			RemoteDevices: []*nexusv1.ClusterRemoteDevice{
				{
					DeviceKey: "key-1", DeviceId: "rdev_1", OwnerNodeId: "node-a", SessionId: "session-2",
					RegistrationEpoch: 3, Active: true, DeviceOwner: "u-1", Kind: "adb", Serial: "s1",
					Label: "Test phone", Busy: true, ConnectedAt: 1798344000000,
					LastRenewedAt: 1798344010000, LivenessExpiresAt: 1798344040000,
					ProjectionRevision: 1, Lease: lease, UpdatedAt: 1798344010000,
				},
				{
					DeviceKey: "key-2", DeviceId: "rdev_2", OwnerNodeId: "node-b", SessionId: "session-1",
					RegistrationEpoch: 5, DeviceOwner: "u-1", Kind: "adb", Serial: "s2",
					ConnectedAt: 1798340000000, LastRenewedAt: 1798340400000,
					LivenessExpiresAt: 1798340430000, ProjectionRevision: 4, UpdatedAt: 1798340410000,
				},
			},
		},
	}
}

// A generation is a JSON string, so one above 2^53 keeps its exact value: a
// rounded generation would break the fence.
func TestRemoteDevicePeerGeneration(t *testing.T) {
	raw := `{"lease_generation":"18446744073709551615","vm_id":"vm-1"}`
	var msg nexusv1.DeleteRemoteDevicePeerBridgeRequest
	if err := wire.Unmarshal([]byte(raw), &msg); err != nil {
		t.Fatal(err)
	}
	if msg.LeaseGeneration != 1<<64-1 {
		t.Errorf("got generation %d", msg.LeaseGeneration)
	}
	got, err := wire.Marshal(&msg)
	if err != nil {
		t.Fatal(err)
	}
	if string(got) != raw {
		t.Errorf("got %s, want %s", got, raw)
	}
}

// Epochs and revisions fence like a generation, so they keep their exact value
// too.
func TestRemoteDeviceOwnershipCounters(t *testing.T) {
	raw := `{"expected_registration_epoch":"18446744073709551615","expected_projection_revision":"9007199254740993"}`
	var msg nexusv1.SyncRemoteDeviceLeaseProjectionRequest
	if err := wire.Unmarshal([]byte(raw), &msg); err != nil {
		t.Fatal(err)
	}
	if msg.ExpectedRegistrationEpoch != 1<<64-1 || msg.ExpectedProjectionRevision != 1<<53+1 {
		t.Errorf("got epoch %d and revision %d", msg.ExpectedRegistrationEpoch, msg.ExpectedProjectionRevision)
	}
	got, err := wire.Marshal(&msg)
	if err != nil {
		t.Fatal(err)
	}
	if string(got) != raw {
		t.Errorf("got %s, want %s", got, raw)
	}
}

// A body from a node that knows no epochs reads as epoch 0, which is refused
// after the cutover, and never as an epoch that could match.
func TestRemoteDevicePeerWithoutEpoch(t *testing.T) {
	raw := `{"lease_generation":"7","vm_id":"vm-1","vm_instance_id":"run-1","reason":"released"}`
	var msg nexusv1.DeleteRemoteDevicePeerBridgeRequest
	if err := wire.Unmarshal([]byte(raw), &msg); err != nil {
		t.Fatal(err)
	}
	if msg.RegistrationEpoch != 0 {
		t.Errorf("got epoch %d, want 0", msg.RegistrationEpoch)
	}
}

// A target names one VM run or one job attempt, never both, and a kind that this
// version does not know reads as no target, which is refused.
func TestRemoteDevicePeerTarget(t *testing.T) {
	var msg nexusv1.DeleteRemoteDevicePeerBridgeRequest
	both := `{"target":{"vm":{"vm_id":"vm-1","vm_instance_id":"run-1"},"job":{"job_id":"job-1","attempt_id":"attempt-2"}}}`
	if err := wire.Unmarshal([]byte(both), &msg); err == nil {
		t.Error("a target with a VM and a job was accepted")
	}
	if err := wire.Unmarshal([]byte(`{"target":{"other":{"id":"x"}}}`), &msg); err != nil {
		t.Fatal(err)
	}
	if msg.GetTarget().GetTarget() != nil {
		t.Errorf("got target %v, want none", msg.GetTarget())
	}
}

// Hot-lending keeps vm_id and vm_instance_id. A request for an attached target
// leaves them empty, so a node that ignores target finds no VM to act on.
func TestRemoteDevicePeerTargetForms(t *testing.T) {
	type bridgeRequest interface {
		proto.Message
		GetVmId() string
		GetVmInstanceId() string
		GetTarget() *nexusv1.PeerRemoteDeviceTarget
	}
	samples := remoteDevicePeerSamples()
	for _, name := range []string{
		"bridge_create_request", "bridge_update_request", "bridge_delete_request",
		"confirm_request", "lease_ended_request",
	} {
		lent := samples["nexus/v1/remote_device_peer_"+name+".json"].(bridgeRequest)
		if lent.GetVmId() == "" || lent.GetVmInstanceId() == "" || lent.GetTarget() != nil {
			t.Errorf("%s: want only vm_id and vm_instance_id", name)
		}
		attached := samples["nexus/v1/remote_device_peer_"+name+"_job.json"].(bridgeRequest)
		if attached.GetVmId() != "" || attached.GetVmInstanceId() != "" || attached.GetTarget().GetJob().GetAttemptId() == "" {
			t.Errorf("%s_job: want only a job target with an attempt", name)
		}
	}
}

// The attach carries no network address, no bearer and not the body of a lend, so
// it can be mistaken for neither.
func TestRemoteDevicePeerAttachFields(t *testing.T) {
	want := "caller worker_principal expected_owner expected_registration_epoch expected_kind " +
		"expected_serial target_node_id target ttl_sec request_id expires_at until_revoked"
	fields := (&nexusv1.PeerAttachRemoteDeviceRequest{}).ProtoReflect().Descriptor().Fields()
	var got []string
	for i := range fields.Len() {
		got = append(got, string(fields.Get(i).Name()))
	}
	if g := strings.Join(got, " "); g != want {
		t.Errorf("got fields %q, want %q", g, want)
	}
}

// The certificate of an attach proves one node only, so the caller's origin is the
// target node.
func TestRemoteDevicePeerAttachOrigin(t *testing.T) {
	samples := remoteDevicePeerSamples()
	for _, name := range []string{"attach_request_vm", "attach_request_job"} {
		msg := samples["nexus/v1/remote_device_peer_"+name+".json"].(*nexusv1.PeerAttachRemoteDeviceRequest)
		if got := msg.GetCaller().GetOriginNodeId(); got == "" || got != msg.TargetNodeId {
			t.Errorf("%s: origin %q, want target node %q", name, got, msg.TargetNodeId)
		}
	}
}

// A pending reservation lets a node bind but does not read as committed, also from
// a body without the field.
func TestRemoteDevicePeerPendingIsNotCommitted(t *testing.T) {
	var msg nexusv1.ConfirmRemoteDevicePeerLeaseResponse
	if err := wire.Unmarshal([]byte(`{"active":true,"registration_epoch":"3"}`), &msg); err != nil {
		t.Fatal(err)
	}
	if !msg.Active || msg.Committed {
		t.Errorf("got active %v and committed %v, want only active", msg.Active, msg.Committed)
	}
}

// Missing answers read as refusals: no bind without active, no data without ok,
// no released device without released.
func TestRemoteDevicePeerRefusedByDefault(t *testing.T) {
	var confirm nexusv1.ConfirmRemoteDevicePeerLeaseResponse
	if err := wire.Unmarshal([]byte(`{}`), &confirm); err != nil {
		t.Fatal(err)
	}
	var open nexusv1.RemoteDevicePeerStreamOpenResponse
	if err := wire.Unmarshal([]byte(`{}`), &open); err != nil {
		t.Fatal(err)
	}
	var release nexusv1.ReleaseRemoteDeviceOwnershipResponse
	if err := wire.Unmarshal([]byte(`{}`), &release); err != nil {
		t.Fatal(err)
	}
	if confirm.Active || open.Ok || release.Released {
		t.Errorf("got active %v, ok %v and released %v, want false", confirm.Active, open.Ok, release.Released)
	}
}

// The caller's bearer may only travel from the ingress node to the device node,
// and the bridge token only between the device node and the VM's node.
func TestRemoteDevicePeerSecrets(t *testing.T) {
	want := map[protoreflect.Name]string{
		"oidc_authorization": "PeerLeaseRemoteDeviceRequest",
		"bridge_token": "CreateRemoteDevicePeerBridgeRequest ConfirmRemoteDevicePeerLeaseRequest " +
			"NotifyRemoteDevicePeerLeaseEndedRequest RemoteDevicePeerStreamOpenRequest",
	}
	got := map[protoreflect.Name][]string{}
	msgs := nexusv1.File_workfort_nexus_v1_remote_device_peer_proto.Messages()
	for i := range msgs.Len() {
		for name := range want {
			if msgs.Get(i).Fields().ByName(name) != nil {
				got[name] = append(got[name], string(msgs.Get(i).Name()))
			}
		}
	}
	for name, w := range want {
		if g := strings.Join(got[name], " "); g != w {
			t.Errorf("%s is in %q, want %q", name, g, w)
		}
	}
}

// The public device types stay free of the internal lease and owner metadata.
func TestRemoteDevicePublicTypesHideFencing(t *testing.T) {
	for _, msg := range []proto.Message{
		&nexusv1.RemoteDevice{}, &nexusv1.RemoteDeviceList{}, &nexusv1.RemoteDeviceLease{},
	} {
		d := msg.ProtoReflect().Descriptor()
		for _, name := range []protoreflect.Name{
			"owner_node_id", "active_lease_id", "active_lease_generation",
			"lease_generation", "vm_instance_id", "bridge_token",
			"device_key", "session_id", "registration_epoch", "projection_revision",
			"liveness_expires_at",
		} {
			if d.Fields().ByName(name) != nil {
				t.Errorf("%s has %s", d.Name(), name)
			}
		}
	}
}
