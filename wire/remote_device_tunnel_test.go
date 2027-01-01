package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

// remoteDeviceTunnelSamples are the control frames of Nexus's
// /v1/remote-devices/connect WebSocket.
func remoteDeviceTunnelSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"nexus/v1/remote_device_register.json": &nexusv1.RegisterRemoteDevicesFrame{
			Type: "register",
			Devices: []*nexusv1.RemoteDeviceRegistration{
				{Kind: "adb", Serial: "s1", Label: "Test phone", LocalId: "usb:1", Busy: true},
				{Kind: "adb", Serial: "s2"},
			},
		},
		"nexus/v1/remote_device_register_session_only.json": &nexusv1.RegisterRemoteDevicesFrame{
			Type: "register",
			Devices: []*nexusv1.RemoteDeviceRegistration{
				{Kind: "serial", Serial: "session-1", Label: "Serial port", SessionOnly: true},
			},
		},
		"nexus/v1/remote_device_registered.json": &nexusv1.RemoteDevicesRegisteredFrame{
			Type: "registered",
			Devices: []*nexusv1.RegisteredRemoteDevice{
				{Id: "rdev_1", Kind: "adb", Serial: "s1", LocalId: "usb:1"},
				{Id: "rdev_2", Kind: "adb", Serial: "s2"},
			},
		},
		"nexus/v1/remote_device_lease_updated.json": &nexusv1.RemoteDeviceLeaseUpdatedFrame{
			Type:            "lease_updated",
			DeviceId:        "rdev_1",
			LeaseGeneration: 7,
			Lease: &nexusv1.RemoteDeviceLease{
				LeaseId: "l1", DeviceId: "rdev_1", Lessee: "agent-1", VmId: "vm-1",
				LeasedAt: "2026-12-24T04:10:00Z", ExpiresAt: "2026-12-24T05:10:00Z",
				Endpoint: "10.0.0.1:5555", LentBy: "u-1",
				LastStreamClose: &nexusv1.RemoteDeviceStreamClose{
					Reason: "busy", Side: "client", ClosedAt: "2026-12-24T04:30:00Z",
				},
			},
		},
		"nexus/v1/remote_device_lease_ended.json": &nexusv1.RemoteDeviceLeaseUpdatedFrame{
			Type: "lease_updated", DeviceId: "rdev_1", LeaseGeneration: 7,
		},
		"nexus/v1/remote_device_stream_open.json": &nexusv1.RemoteDeviceStreamOpenFrame{
			Type: "stream_open", StreamId: 1, DeviceId: "rdev_1",
			LeaseId: "l1", LeaseGeneration: 7, Kind: "adb", Recipient: "agent-1",
		},
		"nexus/v1/remote_device_stream_ready.json": &nexusv1.RemoteDeviceStreamReadyFrame{
			Type: "stream_ready", StreamId: 1,
		},
		"nexus/v1/remote_device_stream_close.json": &nexusv1.RemoteDeviceStreamCloseFrame{
			Type: "stream_close", StreamId: 1, Reason: "busy",
		},
		"nexus/v1/remote_device_tunnel_error.json": &nexusv1.RemoteDeviceTunnelErrorFrame{
			Type: "error", Code: "frame_too_large", Message: "data frames carry at most 262144 bytes",
		},
	}
}

// The frames as Nexus and its clients write them by hand decode into the types
// and are written back the same, except that an ended lease's null is left out.
func TestRemoteDeviceTunnelFrames(t *testing.T) {
	for _, tc := range []struct {
		raw  string
		msg  proto.Message
		want string // empty: same as raw
	}{
		{`{"type":"register","devices":[{"kind":"adb","serial":"s1","label":"Test phone","local_id":"usb:1","busy":true},{"kind":"adb","serial":"s2"}]}`,
			&nexusv1.RegisterRemoteDevicesFrame{}, ""},
		{`{"type":"register","devices":[]}`, &nexusv1.RegisterRemoteDevicesFrame{}, `{"type":"register"}`},
		{`{"type":"registered","devices":[{"id":"rdev_1","kind":"adb","serial":"s1","local_id":"usb:1"}]}`,
			&nexusv1.RemoteDevicesRegisteredFrame{}, ""},
		{`{"type":"lease_updated","device_id":"rdev_1","lease":{"lease_id":"l1","device_id":"rdev_1","vm_id":"vm-1","leased_at":"2026-12-24T04:10:00Z"}}`,
			&nexusv1.RemoteDeviceLeaseUpdatedFrame{}, ""},
		{`{"type":"lease_updated","device_id":"rdev_1","lease":null}`,
			&nexusv1.RemoteDeviceLeaseUpdatedFrame{}, `{"type":"lease_updated","device_id":"rdev_1"}`},
		{`{"type":"stream_open","stream_id":4294967295,"device_id":"rdev_1"}`,
			&nexusv1.RemoteDeviceStreamOpenFrame{}, ""},
		{`{"type":"stream_ready","stream_id":1}`, &nexusv1.RemoteDeviceStreamReadyFrame{}, ""},
		{`{"type":"stream_close","stream_id":1,"reason":"busy"}`, &nexusv1.RemoteDeviceStreamCloseFrame{}, ""},
		{`{"type":"stream_close","stream_id":1}`, &nexusv1.RemoteDeviceStreamCloseFrame{}, ""},
		{`{"type":"error","code":"bad_message","message":"control frames are JSON objects"}`,
			&nexusv1.RemoteDeviceTunnelErrorFrame{}, ""},
	} {
		if err := wire.Unmarshal([]byte(tc.raw), tc.msg); err != nil {
			t.Errorf("%s: %v", tc.raw, err)
			continue
		}
		got, err := wire.Marshal(tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		want := tc.want
		if want == "" {
			want = tc.raw
		}
		if string(got) != want {
			t.Errorf("got %s, want %s", got, want)
		}
	}
}

func TestRemoteDeviceTunnelLeaseEnded(t *testing.T) {
	for _, raw := range []string{
		`{"type":"lease_updated","device_id":"rdev_1","lease":null}`,
		`{"type":"lease_updated","device_id":"rdev_1"}`,
	} {
		var msg nexusv1.RemoteDeviceLeaseUpdatedFrame
		if err := wire.Unmarshal([]byte(raw), &msg); err != nil {
			t.Fatal(err)
		}
		if msg.Lease != nil {
			t.Errorf("%s: got lease %v, want none", raw, msg.Lease)
		}
	}
}
