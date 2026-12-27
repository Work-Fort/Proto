package wire_test

import (
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
)

// TestDelegatedHoldFields pins the contract that the security review cleared
// (wi_50f3f775): exact names and numbers, and nothing that isn't verified.
func TestDelegatedHoldFields(t *testing.T) {
	for _, c := range []struct {
		msg  proto.Message
		want []protoreflect.Name // in order of field number, from 1
	}{
		{&flowv1.DelegatedHoldActor{}, []protoreflect.Name{"issuer", "subject"}},
		{&flowv1.DelegatedCreateHoldRequest{}, []protoreflect.Name{"target_kind", "target_id", "reason", "actor"}},
		{&flowv1.DelegatedReleaseHoldRequest{}, []protoreflect.Name{"hold_id", "generation", "actor"}},
		// Unchanged: an older Flow would ignore a new field here.
		{&flowv1.CreateHoldRequest{}, []protoreflect.Name{"target_kind", "target_id", "reason", "actor"}},
		{&flowv1.ReleaseHoldRequest{}, []protoreflect.Name{"generation", "actor"}},
		{&commonv1.ActorRef{}, []protoreflect.Name{"id", "username", "kind", "subject", "issuer"}},
	} {
		d := c.msg.ProtoReflect().Descriptor()
		if d.Fields().Len() != len(c.want) {
			t.Errorf("%s has %d fields, want %d", d.Name(), d.Fields().Len(), len(c.want))
		}
		for i, name := range c.want {
			if f := d.Fields().ByName(name); f == nil || int(f.Number()) != i+1 {
				t.Errorf("%s.%s is not field %d", d.Name(), name, i+1)
			}
		}
	}
	for _, m := range []proto.Message{&flowv1.DelegatedCreateHoldRequest{}, &flowv1.DelegatedReleaseHoldRequest{}} {
		d := m.ProtoReflect().Descriptor()
		if got := d.Fields().ByName("actor").Message().Name(); got != "DelegatedHoldActor" {
			t.Errorf("%s.actor is a %s", d.Name(), got)
		}
	}
	if f := (&commonv1.ActorRef{}).ProtoReflect().Descriptor().Fields().ByName("issuer"); !f.HasPresence() {
		t.Error("ActorRef.issuer can't be told apart from an empty one")
	}
}

// TestDelegatedHoldVectors checks the vectors against the types and the rules
// that hold.proto documents. What Flow and its delegates do is for them to test.
func TestDelegatedHoldVectors(t *testing.T) {
	seen := map[string]bool{}
	for _, v := range loadContractVectors(t, "delegated_holds.json") {
		if seen[v.ID] {
			t.Errorf("%s is there twice", v.ID)
		}
		seen[v.ID] = true
		t.Run(v.ID, func(t *testing.T) {
			if v.Title == "" || len(v.Services) == 0 || len(v.Steps) == 0 {
				t.Fatal("title, services and steps are required")
			}
			for i, s := range v.Steps {
				checkContractStep(t, i, s)
				if s.Kind == "call" && s.RequestType != "" {
					checkHoldCall(t, i, s)
				}
			}
		})
	}
	for _, id := range []string{
		"delegated-hold-and-release", "delegated-additional-issuer", "delegated-issuer-collision",
		"delegated-release-hold-id-mismatch", "delegated-release-stale-generation",
		"delegated-actor-required", "delegated-agent-issuer", "delegated-issuer-exact",
		"delegated-subject-raw", "delegated-actor-ambiguous", "delegated-rights-per-operation",
		"delegated-rights-withdrawn-before-retry", "delegated-older-flow-no-fallback",
		"delegated-legacy-refused", "direct-hold-unchanged", "delegated-older-record-keeps-no-issuer",
	} {
		if !seen[id] {
			t.Errorf("vector %s is missing", id)
		}
	}
}

// checkHoldCall checks the route of a hold or release, and that its answer
// follows from the request where the request alone decides it.
func checkHoldCall(t *testing.T, i int, s contractStep) {
	t.Helper()
	status := s.Expect.HTTPStatus
	want := func(code int, why string) {
		t.Helper()
		// An older Flow doesn't read the body.
		if status != code && status != 404 && status != 405 {
			t.Errorf("step %d: %s has status %d, want %d", i, why, status, code)
		}
	}
	var hold *flowv1.Hold
	if status < 300 {
		hold, _ = decodeStrict(t, s.Expect.ResponseType, s.Expect.Response).(*flowv1.Hold)
		if hold == nil {
			t.Fatalf("step %d: answers with a %s", i, s.Expect.ResponseType)
		}
	}
	checkActor := func(actor *flowv1.DelegatedHoldActor, record, delegate *commonv1.ActorRef) {
		t.Helper()
		if actor.GetIssuer() == "" || actor.GetSubject() == "" {
			want(400, "an incomplete actor")
		} else if actor.GetIssuer() == agentIssuer {
			want(403, "an agent as actor")
		}
		if hold != nil && (record.GetIssuer() != actor.GetIssuer() || record.GetSubject() != actor.GetSubject() || delegate == nil) {
			t.Errorf("step %d: recorded %v through %v for %v", i, record, delegate, actor)
		}
	}

	const releaseSuffix = "/release"
	switch r := decodeStrict(t, s.RequestType, s.Request).(type) {
	case *flowv1.DelegatedCreateHoldRequest:
		if s.Route != "POST /v1/delegated/holds" {
			t.Errorf("step %d: route %s", i, s.Route)
		}
		checkActor(r.GetActor(), hold.GetActor(), hold.GetDelegate())
	case *flowv1.DelegatedReleaseHoldRequest:
		id, ok := strings.CutPrefix(s.Route, "POST /v1/delegated/holds/")
		if !ok || !strings.HasSuffix(id, releaseSuffix) {
			t.Fatalf("step %d: route %s", i, s.Route)
		}
		if r.GetHoldId() != strings.TrimSuffix(id, releaseSuffix) {
			want(400, "a hold_id that isn't the one in the path")
		}
		checkActor(r.GetActor(), hold.GetReleasedBy(), hold.GetReleasedDelegate())
		if status == 409 {
			c, _ := decodeStrict(t, s.Expect.ResponseType, s.Expect.Response).(*flowv1.HoldConflict)
			if c.GetCode() == "stale_generation" && c.GetHold().GetGeneration() == r.GetGeneration() {
				t.Errorf("step %d: generation %d is not stale", i, r.GetGeneration())
			}
		}
	case *flowv1.CreateHoldRequest:
		if s.Route != "POST /v1/holds" {
			t.Errorf("step %d: route %s", i, s.Route)
		}
		if r.GetActor() != nil {
			want(403, "legacy delegation")
		}
	case *flowv1.ReleaseHoldRequest:
		if !strings.HasPrefix(s.Route, "POST /v1/holds/") || !strings.HasSuffix(s.Route, releaseSuffix) {
			t.Errorf("step %d: route %s", i, s.Route)
		}
		if r.GetActor() != nil {
			want(403, "legacy delegation")
		}
	default:
		t.Errorf("step %d: unexpected request %s", i, s.RequestType)
	}
}
