package wire_test

import (
	"encoding/json"
	"maps"
	"math"
	"os"
	"slices"
	"strconv"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type remoteLeaseVectors struct {
	Now      time.Time `json:"now"`
	Requests []struct {
		ID        string          `json:"id"`
		Type      string          `json:"type"`
		Body      json.RawMessage `json:"body"`
		Mode      string          `json:"mode"`
		ExpiresAt string          `json:"expires_at"`
		Error     string          `json:"error"`
	} `json:"requests"`
	Reports []struct {
		ID    string          `json:"id"`
		Type  string          `json:"type"`
		Body  json.RawMessage `json:"body"`
		Reads string          `json:"reads"`
	} `json:"reports"`
	Extends []struct {
		ID    string          `json:"id"`
		Lease json.RawMessage `json:"lease"`
		Patch json.RawMessage `json:"patch"`
		Error string          `json:"error"`
		After json.RawMessage `json:"after"`
	} `json:"extends"`
	KindsBeforeBinding []string `json:"kinds_before_binding"`
	Streams            []struct {
		ID    string `json:"id"`
		Steps []struct {
			Frame  json.RawMessage `json:"frame"`
			Accept bool            `json:"accept"`
			Open   []uint32        `json:"open"`
		} `json:"steps"`
	} `json:"streams"`
}

func loadRemoteLeaseVectors(t *testing.T) remoteLeaseVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/nexus_remote_device_lease.json")
	if err != nil {
		t.Fatal(err)
	}
	var v remoteLeaseVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Requests) == 0 || len(v.Reports) == 0 || len(v.Extends) == 0 || len(v.Streams) == 0 {
		t.Fatal("vectors are missing")
	}
	return v
}

// leaseDuration is the three duration fields, the same in every message.
type leaseDuration struct {
	TTL          json.RawMessage `json:"ttl_sec"` // a number, or a string for int64
	ExpiresAt    string          `json:"expires_at"`
	UntilRevoked bool            `json:"until_revoked"`
}

func durationOf(t *testing.T, m proto.Message) leaseDuration {
	t.Helper()
	raw, err := wire.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	var d leaseDuration
	if err := json.Unmarshal(raw, &d); err != nil {
		t.Fatal(err)
	}
	return d
}

// maxLeaseDeadline is the last second that a google.protobuf.Timestamp can hold.
var maxLeaseDeadline = time.Date(9999, 12, 31, 23, 59, 59, 0, time.UTC).Unix()

// resolve applies the request rules of vm_api.proto, "Duration".
func (d leaseDuration) resolve(t *testing.T, now time.Time, isPatch bool) (mode string, deadline time.Time, refused string) {
	t.Helper()
	var ttl int64
	if len(d.TTL) > 0 {
		s := string(d.TTL)
		if u, err := strconv.Unquote(s); err == nil {
			s = u
		}
		n, err := strconv.ParseInt(s, 10, 64)
		if err != nil {
			t.Fatal(err)
		}
		ttl = n
	}
	given := 0
	for _, set := range []bool{ttl != 0, d.ExpiresAt != "", d.UntilRevoked} {
		if set {
			given++
		}
	}
	switch {
	case given > 1:
		return "", time.Time{}, "conflict"
	case given == 0 && isPatch:
		return "", time.Time{}, "missing"
	case ttl < 0:
		return "", time.Time{}, "negative"
	case ttl > maxLeaseDeadline-now.Unix():
		return "", time.Time{}, "range"
	case ttl > 0:
		return "deadline", time.Unix(now.Unix()+ttl, 0).UTC(), ""
	case d.UntilRevoked:
		return "until_revoked", time.Time{}, ""
	case d.ExpiresAt == "":
		return "default", time.Time{}, ""
	}
	at, err := time.Parse(time.RFC3339, d.ExpiresAt)
	if err != nil {
		return "", time.Time{}, "malformed"
	}
	if !at.After(now) {
		return "", time.Time{}, "past"
	}
	return "deadline", at.UTC(), ""
}

func TestRemoteDeviceLeaseDurationRequests(t *testing.T) {
	v := loadRemoteLeaseVectors(t)
	for _, c := range v.Requests {
		t.Run(c.ID, func(t *testing.T) {
			mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(c.Type))
			if err != nil {
				t.Fatal(err)
			}
			m := mt.New().Interface()
			if err := wire.Unmarshal(c.Body, m); err != nil {
				if c.Error != "malformed" {
					t.Fatal(err)
				}
				return
			}
			checkBinary(t, m)
			_, isPatch := m.(*nexusv1.ExtendRemoteDeviceLeaseRequest)
			if p, ok := m.(*nexusv1.PeerExtendRemoteDeviceLeaseRequest); ok {
				// Forwarding a PATCH doesn't give it a duration.
				m, isPatch = p.GetRequest(), true
				if p.Request == nil {
					m = &nexusv1.ExtendRemoteDeviceLeaseRequest{}
				}
			}
			mode, deadline, refused := durationOf(t, m).resolve(t, v.Now, isPatch)
			got := ""
			if mode == "deadline" {
				got = deadline.Format(time.RFC3339)
			}
			if mode != c.Mode || got != c.ExpiresAt || refused != c.Error {
				t.Errorf("got %q %q %q, want %q %q %q", mode, got, refused, c.Mode, c.ExpiresAt, c.Error)
			}
			// More than an int32 of seconds always fits as a deadline.
			if refused == "" && c.ID == "lend_hundred_years" && deadline.Unix()-v.Now.Unix() <= math.MaxInt32 {
				t.Error("the long deadline is not longer than an int32")
			}
		})
	}
}

func (d leaseDuration) reads() string {
	switch {
	case d.UntilRevoked == (d.ExpiresAt != ""):
		return "unknown"
	case d.UntilRevoked:
		return "until_revoked"
	}
	return "deadline"
}

func TestRemoteDeviceLeaseDurationReports(t *testing.T) {
	for _, c := range loadRemoteLeaseVectors(t).Reports {
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, c.Type, c.Body)
			checkBinary(t, m)
			if got := durationOf(t, m).reads(); got != c.Reads {
				t.Errorf("reads as %s, want %s", got, c.Reads)
			}
		})
	}
}

func TestRemoteDeviceLeaseExtends(t *testing.T) {
	v := loadRemoteLeaseVectors(t)
	for _, c := range v.Extends {
		t.Run(c.ID, func(t *testing.T) {
			lease := decodeStrict(t, "workfort.nexus.v1.RemoteDeviceLease", c.Lease).(*nexusv1.RemoteDeviceLease)
			patch := &nexusv1.ExtendRemoteDeviceLeaseRequest{}
			if err := wire.Unmarshal(c.Patch, patch); err != nil {
				t.Fatal(err)
			}
			mode, deadline, refused := durationOf(t, patch).resolve(t, v.Now, true)
			if refused != c.Error {
				t.Errorf("refused %q, want %q", refused, c.Error)
			}
			if refused == "" {
				lease.UntilRevoked, lease.ExpiresAt = mode == "until_revoked", ""
				if !lease.UntilRevoked {
					lease.ExpiresAt = deadline.Format(time.RFC3339)
				}
			}
			checkWire(t, lease, c.After)
		})
	}
}

// heldLease is the current lease of a device on the client.
type heldLease struct {
	*nexusv1.RemoteDeviceLease
	generation uint64 // 0 from an older Nexus
}

// streamClient is a reference for the client's side of "Lease fence" and "Stream
// binding" in remote_device_tunnel.proto, for one connection.
type streamClient struct {
	oldKinds []string
	offered  []*nexusv1.RemoteDeviceRegistration        // the last register
	devices  map[string]*nexusv1.RegisteredRemoteDevice // by device ID
	leases   map[string]heldLease                       // by device ID
	lastID   map[string]string                          // last lease ID, by device ID
	highest  map[string]uint64                          // generation, by device ID
	bound    bool                                       // Nexus sends bindings
	open     map[uint32]string                          // device ID, by stream ID
}

// endLease ends the device's lease and its streams.
func (c *streamClient) endLease(deviceID string) {
	delete(c.leases, deviceID)
	for id, device := range c.open {
		if device == deviceID {
			delete(c.open, id)
		}
	}
}

// keep drops the devices that the condition doesn't hold for.
func (c *streamClient) keep(still func(*nexusv1.RegisteredRemoteDevice) bool) {
	for id, d := range c.devices {
		if !still(d) {
			delete(c.devices, id)
			c.endLease(id)
		}
	}
}

func (c *streamClient) isOffered(d *nexusv1.RegisteredRemoteDevice) bool {
	return slices.ContainsFunc(c.offered, func(o *nexusv1.RemoteDeviceRegistration) bool {
		return o.Kind == d.Kind && o.Serial == d.Serial
	})
}

func (c *streamClient) register(f *nexusv1.RegisterRemoteDevicesFrame) {
	c.offered = f.Devices
	c.keep(c.isOffered)
}

func (c *streamClient) registered(f *nexusv1.RemoteDevicesRegisteredFrame) {
	c.keep(func(d *nexusv1.RegisteredRemoteDevice) bool {
		return slices.ContainsFunc(f.Devices, func(n *nexusv1.RegisteredRemoteDevice) bool { return n.Id == d.Id })
	})
	for _, d := range f.Devices {
		if c.isOffered(d) {
			c.devices[d.Id] = d
		}
	}
}

func (c *streamClient) leaseUpdated(f *nexusv1.RemoteDeviceLeaseUpdatedFrame) {
	id, generation, lease := f.DeviceId, f.LeaseGeneration, f.Lease
	if lease != nil && lease.DeviceId != id {
		return
	}
	c.bound = c.bound || generation != 0
	current, held := c.leases[id]
	switch {
	case generation == 0 && lease == nil:
		c.endLease(id)
		return
	case generation == 0 && c.bound, generation < c.highest[id]:
		return
	case lease == nil:
		c.highest[id] = generation
		c.endLease(id)
		return
	case generation != 0 && generation == c.highest[id]:
		if held && lease.LeaseId == current.LeaseId && lease.Lessee == current.Lessee && lease.LentBy == current.LentBy {
			c.leases[id] = heldLease{lease, generation}
		}
		return
	case generation != 0 && lease.LeaseId == c.lastID[id]:
		return
	}
	c.highest[id] = generation
	if c.devices[id] == nil {
		return
	}
	if !held || lease.LeaseId != current.LeaseId {
		c.endLease(id)
	}
	c.leases[id], c.lastID[id] = heldLease{lease, generation}, lease.LeaseId
}

func (c *streamClient) streamOpen(f *nexusv1.RemoteDeviceStreamOpenFrame) bool {
	unbound := f.LeaseId == "" && f.LeaseGeneration == 0 && f.Kind == "" && f.Recipient == ""
	c.bound = c.bound || !unbound
	device, lease := c.devices[f.DeviceId], c.leases[f.DeviceId]
	if device == nil || lease.RemoteDeviceLease == nil {
		return false
	}
	ok := f.LeaseId != "" && f.LeaseGeneration != 0 && f.Kind != "" && f.Recipient != "" &&
		f.Kind == device.Kind && f.LeaseId == lease.LeaseId && f.LeaseGeneration == lease.generation &&
		f.Recipient == lease.Lessee && f.Recipient != lease.LentBy
	if unbound {
		ok = !c.bound && slices.Contains(c.oldKinds, device.Kind)
	}
	if ok {
		c.open[f.StreamId] = f.DeviceId
	}
	return ok
}

func TestRemoteDeviceStreamBinding(t *testing.T) {
	v := loadRemoteLeaseVectors(t)
	for _, s := range v.Streams {
		t.Run(s.ID, func(t *testing.T) {
			c := streamClient{
				oldKinds: v.KindsBeforeBinding,
				devices:  map[string]*nexusv1.RegisteredRemoteDevice{},
				leases:   map[string]heldLease{},
				lastID:   map[string]string{},
				highest:  map[string]uint64{},
				open:     map[uint32]string{},
			}
			for i, step := range s.Steps {
				var head struct {
					Type string `json:"type"`
				}
				if err := json.Unmarshal(step.Frame, &head); err != nil {
					t.Fatal(err)
				}
				switch head.Type {
				case "register":
					c.register(decodeStrict(t, "workfort.nexus.v1.RegisterRemoteDevicesFrame", step.Frame).(*nexusv1.RegisterRemoteDevicesFrame))
				case "registered":
					c.registered(decodeStrict(t, "workfort.nexus.v1.RemoteDevicesRegisteredFrame", step.Frame).(*nexusv1.RemoteDevicesRegisteredFrame))
				case "lease_updated":
					f := decodeStrict(t, "workfort.nexus.v1.RemoteDeviceLeaseUpdatedFrame", step.Frame).(*nexusv1.RemoteDeviceLeaseUpdatedFrame)
					checkBinary(t, f)
					c.leaseUpdated(f)
				case "stream_open":
					f := decodeStrict(t, "workfort.nexus.v1.RemoteDeviceStreamOpenFrame", step.Frame).(*nexusv1.RemoteDeviceStreamOpenFrame)
					checkBinary(t, f)
					if got := c.streamOpen(f); got != step.Accept {
						t.Errorf("step %d: accept %v, want %v", i, got, step.Accept)
					}
					continue
				default:
					t.Fatalf("step %d: type %q", i, head.Type)
				}
				if got := slices.Sorted(maps.Keys(c.open)); !slices.Equal(got, step.Open) {
					t.Errorf("step %d: open streams %v, want %v", i, got, step.Open)
				}
			}
		})
	}
}
