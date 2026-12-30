package wire_test

import (
	"encoding/json"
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
	Now        time.Time `json:"now"`
	DefaultSec int64     `json:"default_sec"`
	Requests   []struct {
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
		After json.RawMessage `json:"after"`
	} `json:"extends"`
	KindsBeforeBinding []string `json:"kinds_before_binding"`
	Streams            []struct {
		ID    string `json:"id"`
		Steps []struct {
			Frame  json.RawMessage `json:"frame"`
			Accept bool            `json:"accept"`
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
func (d leaseDuration) resolve(t *testing.T, now time.Time) (mode string, deadline time.Time, refused string) {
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
			mode, deadline, refused := durationOf(t, m).resolve(t, v.Now)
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
			patch := decodeStrict(t, "workfort.nexus.v1.ExtendRemoteDeviceLeaseRequest", c.Patch)
			mode, deadline, refused := durationOf(t, patch).resolve(t, v.Now)
			if refused == "" {
				if mode == "default" {
					deadline = v.Now.Add(time.Duration(v.DefaultSec) * time.Second)
				}
				lease.UntilRevoked, lease.ExpiresAt = mode == "until_revoked", ""
				if !lease.UntilRevoked {
					lease.ExpiresAt = deadline.Format(time.RFC3339)
				}
			}
			checkWire(t, lease, c.After)
		})
	}
}

// streamClient is a reference for the client's side of "Stream binding" in
// remote_device_tunnel.proto, for one connection.
type streamClient struct {
	oldKinds    []string
	kinds       map[string]string
	leases      map[string]*nexusv1.RemoteDeviceLease
	generations map[string]uint64 // by lease ID
	highest     map[string]uint64 // by device ID
}

func (c *streamClient) accepts(f *nexusv1.RemoteDeviceStreamOpenFrame) bool {
	kind, lease := c.kinds[f.DeviceId], c.leases[f.DeviceId]
	if kind == "" || lease == nil {
		return false
	}
	if f.LeaseId == "" && f.LeaseGeneration == 0 && f.Kind == "" && f.Recipient == "" {
		return slices.Contains(c.oldKinds, kind)
	}
	if f.LeaseId == "" || f.LeaseGeneration == 0 || f.Kind == "" || f.Recipient == "" ||
		f.Kind != kind || f.LeaseId != lease.LeaseId || f.Recipient != lease.Lessee || f.Recipient == lease.LentBy {
		return false
	}
	if seen := c.generations[f.LeaseId]; seen != 0 {
		return f.LeaseGeneration == seen
	}
	if f.LeaseGeneration <= c.highest[f.DeviceId] {
		return false
	}
	c.generations[f.LeaseId], c.highest[f.DeviceId] = f.LeaseGeneration, f.LeaseGeneration
	return true
}

func TestRemoteDeviceStreamBinding(t *testing.T) {
	v := loadRemoteLeaseVectors(t)
	for _, s := range v.Streams {
		t.Run(s.ID, func(t *testing.T) {
			c := streamClient{v.KindsBeforeBinding, map[string]string{}, map[string]*nexusv1.RemoteDeviceLease{},
				map[string]uint64{}, map[string]uint64{}}
			for i, step := range s.Steps {
				var head struct {
					Type string `json:"type"`
				}
				if err := json.Unmarshal(step.Frame, &head); err != nil {
					t.Fatal(err)
				}
				switch head.Type {
				case "registered":
					f := decodeStrict(t, "workfort.nexus.v1.RemoteDevicesRegisteredFrame", step.Frame).(*nexusv1.RemoteDevicesRegisteredFrame)
					for _, d := range f.Devices {
						c.kinds[d.Id] = d.Kind
					}
				case "lease_updated":
					f := decodeStrict(t, "workfort.nexus.v1.RemoteDeviceLeaseUpdatedFrame", step.Frame).(*nexusv1.RemoteDeviceLeaseUpdatedFrame)
					c.leases[f.DeviceId] = f.Lease
				case "stream_open":
					f := decodeStrict(t, "workfort.nexus.v1.RemoteDeviceStreamOpenFrame", step.Frame).(*nexusv1.RemoteDeviceStreamOpenFrame)
					checkBinary(t, f)
					if got := c.accepts(f); got != step.Accept {
						t.Errorf("step %d: accept %v, want %v", i, got, step.Accept)
					}
				default:
					t.Fatalf("step %d: type %q", i, head.Type)
				}
			}
		})
	}
}
