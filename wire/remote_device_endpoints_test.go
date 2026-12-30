package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

// remoteDeviceEndpointSamples are the first two snapshots of one VM run: empty
// before boot, then two leases, the second until it is revoked.
func remoteDeviceEndpointSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"nexus/v1/remote_device_endpoints_empty.json": &nexusv1.RemoteDeviceEndpointSnapshot{
			VmInstanceId: "run-1", Revision: 1,
		},
		"nexus/v1/remote_device_endpoints.json": &nexusv1.RemoteDeviceEndpointSnapshot{
			VmInstanceId: "run-1", Revision: 2,
			Endpoints: []*nexusv1.RemoteDeviceEndpoint{
				{LeaseId: "l1", Kind: "adb", Endpoint: "10.0.0.1:5555", ExpiresAt: "2026-12-27T05:10:00Z"},
				{LeaseId: "l2", Kind: "adb", Endpoint: "10.0.0.1:5556", UntilRevoked: true},
			},
		},
	}
}

// Missing, null and empty endpoints all read as the empty set. A missing
// revision reads as 0, which readers refuse.
func TestRemoteDeviceEndpointSnapshotEmpty(t *testing.T) {
	for raw, revision := range map[string]uint64{
		`{"vm_instance_id":"run-1","revision":"1"}`:                  1,
		`{"vm_instance_id":"run-1","revision":"1","endpoints":null}`: 1,
		`{"vm_instance_id":"run-1","revision":1,"endpoints":[]}`:     1,
		`{"vm_instance_id":"run-1"}`:                                 0,
	} {
		var msg nexusv1.RemoteDeviceEndpointSnapshot
		if err := wire.Unmarshal([]byte(raw), &msg); err != nil {
			t.Fatalf("%s: %v", raw, err)
		}
		if msg.Revision != revision || len(msg.Endpoints) != 0 {
			t.Errorf("%s: got revision %d and %d endpoints", raw, msg.Revision, len(msg.Endpoints))
		}
	}
}

// The file is readable by everything in the VM, so an endpoint has only these
// fields: no key, token, owner, recipient or device serial.
func TestRemoteDeviceEndpointFields(t *testing.T) {
	want := []string{"lease_id", "kind", "endpoint", "expires_at", "until_revoked"}
	fields := (&nexusv1.RemoteDeviceEndpoint{}).ProtoReflect().Descriptor().Fields()
	if fields.Len() != len(want) {
		t.Fatalf("got %d fields, want %v", fields.Len(), want)
	}
	for i, name := range want {
		if got := string(fields.Get(i).Name()); got != name {
			t.Errorf("field %d is %s, want %s", i, got, name)
		}
	}
}
