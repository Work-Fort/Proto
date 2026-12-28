package wire_test

import (
	"encoding/json"
	"os"
	"reflect"
	"testing"

	"google.golang.org/protobuf/proto"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type observeOnlyVectors struct {
	Requests []struct {
		ID          string          `json:"id"`
		Type        string          `json:"type"`
		ObserveOnly bool            `json:"observe_only"`
		Accepted    bool            `json:"accepted"`
		Body        json.RawMessage `json:"body"`
	} `json:"requests"`
	Vms []struct {
		ID       string          `json:"id"`
		MayStart bool            `json:"may_start"`
		Body     json.RawMessage `json:"body"`
	} `json:"vms"`
	ExplicitFalse []struct {
		ID      string          `json:"id"`
		Type    string          `json:"type"`
		Body    json.RawMessage `json:"body"`
		Written json.RawMessage `json:"written"`
	} `json:"explicit_false"`
}

func loadObserveOnlyVectors(t *testing.T) observeOnlyVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/nexus_health_observe_only.json")
	if err != nil {
		t.Fatal(err)
	}
	var v observeOnlyVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Requests) == 0 || len(v.Vms) == 0 || len(v.ExplicitFalse) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// healthCheckOf returns the check in a request that carries one.
func healthCheckOf(t *testing.T, m proto.Message) interface {
	GetObserveOnly() bool
	GetMaxRestarts() int32
} {
	t.Helper()
	switch m := m.(type) {
	case *nexusv1.CreateVmRequest:
		return m.HealthCheck
	case *nexusv1.SetVmHealthCheckRequest:
		return m
	}
	t.Fatalf("no health check in %T", m)
	return nil
}

func TestHealthObserveOnlyRequests(t *testing.T) {
	for _, v := range loadObserveOnlyVectors(t).Requests {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, m)
			check := healthCheckOf(t, m)
			if check.GetObserveOnly() != v.ObserveOnly {
				t.Errorf("observe_only is %v", check.GetObserveOnly())
			}
			if got := !check.GetObserveOnly() || check.GetMaxRestarts() == 0; got != v.Accepted {
				t.Errorf("accepted %v, want %v", got, v.Accepted)
			}
		})
	}
}

func TestHealthObserveOnlyReadBack(t *testing.T) {
	for _, v := range loadObserveOnlyVectors(t).Vms {
		t.Run(v.ID, func(t *testing.T) {
			vm := decodeStrict(t, "workfort.nexus.v1.Vm", v.Body).(*nexusv1.Vm)
			checkBinary(t, vm)
			if got := vm.GetHealthCheck().GetObserveOnly(); got != v.MayStart {
				t.Errorf("may start %v, want %v", got, v.MayStart)
			}
		})
	}
}

// TestHealthObserveOnlyFalseIsOmitted checks that the default isn't written, so
// existing checks look the same on the wire.
func TestHealthObserveOnlyFalseIsOmitted(t *testing.T) {
	for _, v := range loadObserveOnlyVectors(t).ExplicitFalse {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Written)
			fromFalse := m.ProtoReflect().New().Interface()
			if err := wire.Unmarshal(v.Body, fromFalse); err != nil {
				t.Fatal(err)
			}
			out, err := wire.Marshal(fromFalse)
			if err != nil {
				t.Fatal(err)
			}
			var got, want any
			if json.Unmarshal(out, &got) != nil || json.Unmarshal(v.Written, &want) != nil || !reflect.DeepEqual(got, want) {
				t.Errorf("got %s\nwant %s", out, v.Written)
			}
		})
	}
}
