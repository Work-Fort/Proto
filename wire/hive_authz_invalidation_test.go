package wire_test

import (
	"encoding/json"
	"net/http"
	"os"
	"slices"
	"testing"

	"google.golang.org/protobuf/proto"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	"github.com/Work-Fort/Proto/wire"
)

type authzCaller struct {
	Type         string   `json:"type"`
	Principal    string   `json:"principal"`
	Capabilities []string `json:"capabilities"`
}

type authzFort struct {
	Principals []struct {
		ID        string `json:"id"`
		Kind      string `json:"kind"`
		Access    string `json:"access"`
		DeviceUse bool   `json:"device_use"`
	} `json:"principals"`
	Grants []struct {
		Owner  string `json:"owner"`
		Kind   string `json:"kind"`
		Serial string `json:"serial"`
		Agent  string `json:"agent"`
	} `json:"grants"`
}

type authzLease struct {
	ID        string `json:"id"`
	Owner     string `json:"owner"`
	Kind      string `json:"kind"`
	Serial    string `json:"serial"`
	Recipient string `json:"recipient"`
}

type authzVectors struct {
	OwnerLend struct {
		authzFort
		Checks []struct {
			ID     string          `json:"id"`
			Caller *authzCaller    `json:"caller"`
			Body   json.RawMessage `json:"body"`
			Status int             `json:"status"`
			Answer json.RawMessage `json:"answer"`
		} `json:"checks"`
		Reads []struct {
			ID   string          `json:"id"`
			Body json.RawMessage `json:"body"`
			Use  bool            `json:"use"`
		} `json:"reads"`
		Lends []struct {
			ID          string            `json:"id"`
			RequestedBy string            `json:"requested_by"`
			Recipient   string            `json:"recipient"`
			Device      json.RawMessage   `json:"device"`
			Asks        []json.RawMessage `json:"asks"`
			Leased      bool              `json:"leased"`
		} `json:"lends"`
	} `json:"owner_lend"`
	Feed []struct {
		ID             string            `json:"id"`
		Epoch          string            `json:"epoch"`
		DroppedThrough uint64            `json:"dropped_through,string"`
		Current        uint64            `json:"current,string"`
		Events         []json.RawMessage `json:"events"`
		Query          json.RawMessage   `json:"query"`
		Live           []json.RawMessage `json:"live"`
		Delivers       []json.RawMessage `json:"delivers"`
	} `json:"feed"`
	Consumer struct {
		Leases    []authzLease `json:"leases"`
		Sequences []struct {
			ID    string `json:"id"`
			Steps []struct {
				Do       string          `json:"do"`
				Event    json.RawMessage `json:"event"`
				Lease    string          `json:"lease"`
				Allowed  bool            `json:"allowed"`
				Status   *int            `json:"status"`
				Serving  []string        `json:"serving"`
				Position []string        `json:"position"`
				Taken    []string        `json:"taken"`
			} `json:"steps"`
		} `json:"sequences"`
	} `json:"consumer"`
}

func loadAuthzVectors(t *testing.T) authzVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/hive_authz_invalidation.json")
	if err != nil {
		t.Fatal(err)
	}
	var v authzVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.OwnerLend.Checks) == 0 || len(v.OwnerLend.Reads) == 0 || len(v.OwnerLend.Lends) == 0 ||
		len(v.Feed) == 0 || len(v.Consumer.Sequences) == 0 {
		t.Fatal("vectors are missing")
	}
	return v
}

// check is a reference for the owner-lend check of agent_api.proto, and for the
// standing check of a device where the two differ.
func (f *authzFort) check(caller *authzCaller, req *hivev1.CheckAuthzRequest) (int, *hivev1.CheckAuthzResponse) {
	res := req.GetResource()
	if caller == nil {
		return http.StatusUnauthorized, nil
	}
	if caller.Type != "service" || !slices.Contains(caller.Capabilities, "authz:check") {
		return http.StatusForbidden, nil
	}
	if req.OwnerLend && (req.Capability != "device:use" || req.Principal == "" || req.Principal == caller.Principal ||
		res.GetType() != "device" || res.GetKind() == "" || res.GetSerial() == "" || res.GetOwner() == "") {
		return http.StatusUnprocessableEntity, nil
	}
	deny := func(reason string) (int, *hivev1.CheckAuthzResponse) {
		return http.StatusOK, &hivev1.CheckAuthzResponse{Reason: reason}
	}
	allow := func(reason string) (int, *hivev1.CheckAuthzResponse) {
		return http.StatusOK, &hivev1.CheckAuthzResponse{Allowed: true, Reason: reason}
	}
	for _, p := range f.Principals {
		if p.ID != req.Principal {
			continue
		}
		if !p.DeviceUse || p.Kind == "agent" && p.Access != "AGENT_ACCESS_STATE_ACTIVE" {
			return deny("missing_capability")
		}
		if req.OwnerLend {
			return allow("owner_lend")
		}
		for _, g := range f.Grants {
			if g.Agent == p.ID && g.Owner == res.GetOwner() && g.Kind == res.GetKind() && g.Serial == res.GetSerial() {
				return allow("granted_agent")
			}
		}
		return deny("not_granted")
	}
	return deny("unknown_principal")
}

func TestOwnerLendChecks(t *testing.T) {
	v := loadAuthzVectors(t).OwnerLend
	for _, c := range v.Checks {
		t.Run(c.ID, func(t *testing.T) {
			req := decodeStrict(t, "workfort.hive.v1.CheckAuthzRequest", c.Body).(*hivev1.CheckAuthzRequest)
			checkBinary(t, req)
			status, res := v.check(c.Caller, req)
			if status != c.Status {
				t.Fatalf("status %d, want %d", status, c.Status)
			}
			if (res == nil) != (c.Answer == nil) {
				t.Fatalf("answer %v, want %s", res, c.Answer)
			}
			if res != nil {
				checkWire(t, res, c.Answer)
			}
		})
	}
}

func mayOwnerLend(res *hivev1.CheckAuthzResponse) bool {
	return res.GetAllowed() && res.GetReason() == "owner_lend"
}

func TestOwnerLendReads(t *testing.T) {
	for _, c := range loadAuthzVectors(t).OwnerLend.Reads {
		res := decodeStrict(t, "workfort.hive.v1.CheckAuthzResponse", c.Body).(*hivev1.CheckAuthzResponse)
		if got := mayOwnerLend(res); got != c.Use {
			t.Errorf("%s: use %v, want %v", c.ID, got, c.Use)
		}
	}
}

// The asking service picks the one check from who made the request, and a denial
// is final.
func TestOwnerLendIsNoRetry(t *testing.T) {
	v := loadAuthzVectors(t).OwnerLend
	service := &authzCaller{Type: "service", Principal: "svc-nexus", Capabilities: []string{"authz:check"}}
	for _, c := range v.Lends {
		t.Run(c.ID, func(t *testing.T) {
			device := decodeStrict(t, "workfort.hive.v1.AuthzResource", c.Device).(*hivev1.AuthzResource)
			ask := &hivev1.CheckAuthzRequest{
				Capability: "device:use", Principal: c.Recipient, Resource: device,
				OwnerLend: c.RequestedBy == device.Owner,
			}
			if len(c.Asks) != 1 {
				t.Fatalf("%d checks, want one", len(c.Asks))
			}
			checkWire(t, ask, c.Asks[0])
			_, res := v.check(service, ask)
			leased := res.GetAllowed()
			if ask.OwnerLend {
				leased = mayOwnerLend(res)
			}
			if leased != c.Leased {
				t.Errorf("leased %v, want %v", leased, c.Leased)
			}
		})
	}
}

func decodeInvalidation(t *testing.T, raw json.RawMessage) *hivev1.AuthzInvalidationEvent {
	t.Helper()
	return decodeStrict(t, "workfort.hive.v1.AuthzInvalidationEvent", raw).(*hivev1.AuthzInvalidationEvent)
}

func TestAuthzInvalidationFeed(t *testing.T) {
	for _, c := range loadAuthzVectors(t).Feed {
		t.Run(c.ID, func(t *testing.T) {
			q := decodeStrict(t, "workfort.hive.v1.StreamAuthzInvalidationsRequest", c.Query).(*hivev1.StreamAuthzInvalidationsRequest)
			checkBinary(t, q)
			var sent []*hivev1.AuthzInvalidationEvent
			if q.Epoch != c.Epoch || q.AfterSeq < c.DroppedThrough || q.AfterSeq > c.Current {
				sent = append(sent, &hivev1.AuthzInvalidationEvent{
					Epoch: c.Epoch, Kind: hivev1.AuthzInvalidationKind_AUTHZ_INVALIDATION_KIND_GAP, HighWaterSeq: c.Current,
				})
			} else {
				for _, raw := range c.Events {
					if e := decodeInvalidation(t, raw); e.Seq > q.AfterSeq {
						sent = append(sent, e)
					}
				}
			}
			for _, raw := range c.Live {
				sent = append(sent, decodeInvalidation(t, raw))
			}
			if len(sent) != len(c.Delivers) {
				t.Fatalf("%d events, want %d", len(sent), len(c.Delivers))
			}
			for i, raw := range c.Delivers {
				want := decodeInvalidation(t, raw)
				checkBinary(t, want)
				if want.OccurredAt == nil {
					t.Error("no occurred_at")
				}
				sent[i].OccurredAt = want.OccurredAt
				if !proto.Equal(sent[i], want) {
					t.Errorf("event %d: got %v, want %v", i, sent[i], want)
				}
			}
		})
	}
}

// authzConsumer is a reference for the consumer rules of authz_invalidation.proto.
type authzConsumer struct {
	leases    []authzLease
	connected bool
	epoch     string
	last      uint64
	due       map[string]bool // needs a check that begins from now on
	asked     map[string]bool // a check is under way, and nothing voided it
	ended     map[string]bool
	free      map[string]bool // ended, and the teardown is proven
}

func (c *authzConsumer) suspend(match func(authzLease) bool) {
	for _, l := range c.leases {
		if match(l) {
			c.due[l.ID] = true
			delete(c.asked, l.ID)
		}
	}
}

func anyLease(authzLease) bool { return true }

func (c *authzConsumer) lose() {
	c.connected = false
	c.suspend(anyLease)
}

func fits(selector, value string) bool { return selector == "" || selector == value }

func (c *authzConsumer) take(e *hivev1.AuthzInvalidationEvent) {
	if e.Kind == hivev1.AuthzInvalidationKind_AUTHZ_INVALIDATION_KIND_GAP {
		c.epoch, c.last = e.Epoch, e.HighWaterSeq
		c.suspend(anyLease)
		return
	}
	if e.Epoch != c.epoch || e.Seq <= c.last {
		c.lose()
		return
	}
	c.last = e.Seq
	switch e.Kind {
	case hivev1.AuthzInvalidationKind_AUTHZ_INVALIDATION_KIND_DEVICE_GRANT:
		c.suspend(func(l authzLease) bool {
			return fits(e.Owner, l.Owner) && fits(e.DeviceKind, l.Kind) && fits(e.DeviceSerial, l.Serial)
		})
	case hivev1.AuthzInvalidationKind_AUTHZ_INVALIDATION_KIND_AGENT_ACCESS,
		hivev1.AuthzInvalidationKind_AUTHZ_INVALIDATION_KIND_TEAM_MEMBERSHIP:
		c.suspend(func(l authzLease) bool { return fits(e.AgentId, l.Recipient) })
	default:
		c.suspend(anyLease)
	}
}

func TestAuthzInvalidationConsumer(t *testing.T) {
	v := loadAuthzVectors(t).Consumer
	for _, s := range v.Sequences {
		t.Run(s.ID, func(t *testing.T) {
			c := authzConsumer{leases: v.Leases, due: map[string]bool{}, asked: map[string]bool{},
				ended: map[string]bool{}, free: map[string]bool{}}
			c.suspend(anyLease)
			for i, step := range s.Steps {
				switch step.Do {
				case "open":
					c.connected = true
				case "lost":
					c.lose()
				case "event":
					c.take(decodeInvalidation(t, step.Event))
				case "ask":
					c.asked[step.Lease] = c.connected
				case "answer":
					if c.asked[step.Lease] {
						delete(c.due, step.Lease)
						if !step.Allowed {
							c.ended[step.Lease] = true
						}
					}
					delete(c.asked, step.Lease)
				case "failed":
					delete(c.asked, step.Lease)
				case "bridge_delete":
					if c.ended[step.Lease] && step.Status != nil && *step.Status == http.StatusNoContent {
						c.free[step.Lease] = true
					}
				default:
					t.Fatalf("step %d: %q", i, step.Do)
				}
				serving, taken := []string{}, []string{}
				for _, l := range c.leases {
					if c.connected && !c.due[l.ID] && !c.ended[l.ID] {
						serving = append(serving, l.ID)
					}
					if !c.free[l.ID] {
						taken = append(taken, l.ID)
					}
				}
				if !slices.Equal(serving, step.Serving) {
					t.Errorf("step %d, %s: serving %v, want %v", i, step.Do, serving, step.Serving)
				}
				if step.Taken != nil && !slices.Equal(taken, step.Taken) {
					t.Errorf("step %d, %s: taken %v, want %v", i, step.Do, taken, step.Taken)
				}
				if step.Position != nil {
					raw, err := wire.Marshal(&hivev1.StreamAuthzInvalidationsRequest{Epoch: c.epoch, AfterSeq: c.last})
					if err != nil {
						t.Fatal(err)
					}
					var q struct {
						Epoch    string `json:"epoch"`
						AfterSeq string `json:"after_seq"`
					}
					if err := json.Unmarshal(raw, &q); err != nil {
						t.Fatal(err)
					}
					if got := []string{q.Epoch, q.AfterSeq}; !slices.Equal(got, step.Position) {
						t.Errorf("step %d, %s: position %v, want %v", i, step.Do, got, step.Position)
					}
				}
			}
		})
	}
}

// An event carries only opaque IDs: no policy text, grants or reason.
func TestAuthzInvalidationFields(t *testing.T) {
	want := []string{"epoch", "seq", "occurred_at", "kind", "owner", "device_kind", "device_serial", "agent_id", "team_id", "high_water_seq"}
	fields := (&hivev1.AuthzInvalidationEvent{}).ProtoReflect().Descriptor().Fields()
	var got []string
	for i := range fields.Len() {
		got = append(got, string(fields.Get(i).Name()))
	}
	if !slices.Equal(got, want) {
		t.Errorf("fields %v, want %v", got, want)
	}
}
