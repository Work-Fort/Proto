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
// node-b, asked for on node-c.
func remoteDevicePeerSamples() map[string]proto.Message {
	caller := &nexusv1.PeerCallerIdentity{
		Subject: "u-1", AuthMethod: "oidc", Email: "u1@example.com",
		Groups: []string{"developers"}, OriginNodeId: "node-c",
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
	const p = "nexus/v1/remote_device_peer_"
	return map[string]proto.Message{
		p + "query_request.json": &nexusv1.QueryLocalRemoteDevicesRequest{Caller: keyCaller, DeviceId: "rdev_1"},
		p + "query_response.json": &nexusv1.QueryLocalRemoteDevicesResponse{
			NodeId: "node-a",
			Devices: []*nexusv1.LocalRemoteDeviceRecord{
				{
					Device: &nexusv1.RemoteDevice{
						Id: "rdev_1", Kind: "adb", Serial: "s1", Owner: "u-1",
						Lease: &nexusv1.RemoteDeviceLease{LeaseId: "l1", DeviceId: "rdev_1", VmId: "vm-1"},
					},
					OwnerNodeId: "node-a", ActiveLeaseId: "l1", ActiveLeaseGeneration: 7,
				},
				{
					Device:      &nexusv1.RemoteDevice{Id: "rdev_2", Kind: "adb", Serial: "s2", Owner: "u-1"},
					OwnerNodeId: "node-a",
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
			OidcAuthorization: "Bearer example",
		},
		p + "extend_request.json": &nexusv1.PeerExtendRemoteDeviceLeaseRequest{
			Caller:          caller,
			Request:         &nexusv1.ExtendRemoteDeviceLeaseRequest{LeaseId: "l1", TtlSec: 3600},
			ExpectedLeaseId: "l1", ExpectedLeaseGeneration: 7,
		},
		p + "unlease_request.json": &nexusv1.PeerUnleaseRemoteDeviceRequest{
			Caller: caller, LeaseId: "l1", LeaseGeneration: 7, Reason: "released",
		},
		p + "bridge_create_request.json": &nexusv1.CreateRemoteDevicePeerBridgeRequest{
			LeaseId: "l1", LeaseGeneration: 7, DeviceId: "rdev_1", DeviceKind: "adb",
			DeviceSerial: "s1", DeviceOwner: "u-1", VmId: "vm-1", VmInstanceId: "run-1",
			DeviceNodeId: "node-a", BridgeToken: "example-token",
			ExpiresAt: "2026-12-27T05:10:00Z", Caller: caller,
		},
		p + "bridge_create_response.json": &nexusv1.CreateRemoteDevicePeerBridgeResponse{
			LeaseId: "l1", LeaseGeneration: 7, VmId: "vm-1", VmInstanceId: "run-1",
			VmOwner: "u-1", Endpoint: "10.0.0.1:5555", ExpiresAt: "2026-12-27T05:10:00Z",
		},
		p + "bridge_update_request.json": &nexusv1.UpdateRemoteDevicePeerBridgeRequest{
			LeaseGeneration: 7, VmId: "vm-1", VmInstanceId: "run-1",
			ExpiresAt: "2026-12-27T06:10:00Z", Caller: caller,
		},
		p + "bridge_update_response.json": &nexusv1.UpdateRemoteDevicePeerBridgeResponse{
			LeaseId: "l1", LeaseGeneration: 7, VmInstanceId: "run-1", ExpiresAt: "2026-12-27T06:10:00Z",
		},
		p + "bridge_delete_request.json": &nexusv1.DeleteRemoteDevicePeerBridgeRequest{
			LeaseGeneration: 7, VmId: "vm-1", VmInstanceId: "run-1", Reason: "released",
		},
		p + "confirm_request.json": &nexusv1.ConfirmRemoteDevicePeerLeaseRequest{
			LeaseGeneration: 7, DeviceId: "rdev_1", VmId: "vm-1", VmInstanceId: "run-1",
			VmNodeId: "node-b", BridgeToken: "example-token",
		},
		p + "confirm_response.json": &nexusv1.ConfirmRemoteDevicePeerLeaseResponse{
			Active: true, ExpiresAt: "2026-12-27T05:10:00Z",
		},
		p + "confirm_response_stale.json": &nexusv1.ConfirmRemoteDevicePeerLeaseResponse{Error: stale},
		p + "lease_ended_request.json": &nexusv1.NotifyRemoteDevicePeerLeaseEndedRequest{
			LeaseGeneration: 7, VmId: "vm-1", VmInstanceId: "run-1",
			BridgeToken: "example-token", Reason: "vm stopped",
		},
		p + "stream_open_request.json": &nexusv1.RemoteDevicePeerStreamOpenRequest{
			LeaseId: "l1", LeaseGeneration: 7, DeviceId: "rdev_1", VmId: "vm-1",
			VmInstanceId: "run-1", VmNodeId: "node-b", BridgeToken: "example-token",
		},
		p + "stream_open_response.json":         &nexusv1.RemoteDevicePeerStreamOpenResponse{Ok: true, StreamId: 1},
		p + "stream_open_response_refused.json": &nexusv1.RemoteDevicePeerStreamOpenResponse{Error: stale},
		p + "stream_close.json":                 &nexusv1.RemoteDevicePeerStreamCloseFrame{Reason: "connection closed", Side: "tcp"},
		p + "error.json": &nexusv1.RemoteDevicePeerError{
			Code:     nexusv1.RemoteDevicePeerErrorCode_REMOTE_DEVICE_PEER_ERROR_CODE_VM_INSTANCE_MISMATCH,
			Message:  "vm-1 was restarted",
			DeviceId: "rdev_1", LeaseId: "l1", LeaseGeneration: 7, VmId: "vm-1", VmInstanceId: "run-1",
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

// Missing answers read as refusals: no bind without active, no data without ok.
func TestRemoteDevicePeerRefusedByDefault(t *testing.T) {
	var confirm nexusv1.ConfirmRemoteDevicePeerLeaseResponse
	if err := wire.Unmarshal([]byte(`{}`), &confirm); err != nil {
		t.Fatal(err)
	}
	var open nexusv1.RemoteDevicePeerStreamOpenResponse
	if err := wire.Unmarshal([]byte(`{}`), &open); err != nil {
		t.Fatal(err)
	}
	if confirm.Active || open.Ok {
		t.Errorf("got active %v and ok %v, want false", confirm.Active, open.Ok)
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
		} {
			if d.Fields().ByName(name) != nil {
				t.Errorf("%s has %s", d.Name(), name)
			}
		}
	}
}
