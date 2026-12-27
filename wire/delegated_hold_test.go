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
		{&flowv1.DelegatedHoldActor{}, []protoreflect.Name{"actor_issuer", "actor_subject"}},
		{&flowv1.CreateDelegatedHoldRequest{}, []protoreflect.Name{"target_kind", "target_id", "reason", "actor"}},
		{&flowv1.ReleaseDelegatedHoldRequest{}, []protoreflect.Name{"hold_id", "generation", "actor"}},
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
	for _, m := range []proto.Message{&flowv1.CreateDelegatedHoldRequest{}, &flowv1.ReleaseDelegatedHoldRequest{}} {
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
			stored := map[string]*flowv1.Hold{}
			for i, s := range v.Steps {
				checkContractStep(t, i, s)
				if s.Kind == "call" && s.RequestType != "" {
					checkHoldCall(t, i, s, stored)
				}
				if s.Kind == "call" && s.Expect.ResponseType == "workfort.flow.v1.Hold" {
					h := decodeStrict(t, s.Expect.ResponseType, s.Expect.Response).(*flowv1.Hold)
					stored[h.GetHoldId()] = h
				}
			}
		})
	}
	for _, id := range []string{
		"delegated-hold-and-release", "delegated-additional-issuer", "delegated-issuer-collision",
		"delegated-hold-already-open", "delegated-hold-already-open-older-record",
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
// follows from the request and from the holds that earlier steps showed.
func checkHoldCall(t *testing.T, i int, s contractStep, stored map[string]*flowv1.Hold) {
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
	checkActor := func(actor *flowv1.DelegatedHoldActor) {
		t.Helper()
		if actor.GetActorIssuer() == "" || actor.GetActorSubject() == "" {
			want(400, "an incomplete actor")
		} else if actor.GetActorIssuer() == agentIssuer {
			want(403, "an agent as actor")
		}
	}
	checkRecorded := func(actor *flowv1.DelegatedHoldActor, record, delegate *commonv1.ActorRef) {
		t.Helper()
		if record.GetIssuer() != actor.GetActorIssuer() || record.GetSubject() != actor.GetActorSubject() || delegate == nil {
			t.Errorf("step %d: recorded %v through %v for %v", i, record, delegate, actor)
		}
	}
	// checkCreated: only a 201 makes a hold. A 200 returns the open one as it is,
	// whoever asked for it, so an earlier step must have shown it.
	checkCreated := func(kind, id string) {
		t.Helper()
		if hold == nil {
			return
		}
		if hold.GetTarget().GetKind() != kind || hold.GetTarget().GetId() != id {
			t.Errorf("step %d: holds %v, want %s %s", i, hold.GetTarget(), kind, id)
		}
		before := stored[hold.GetHoldId()]
		switch status {
		case 201:
			if before != nil {
				t.Errorf("step %d: %s is not new", i, hold.GetHoldId())
			}
		case 200:
			if before == nil || before.GetReleasedAt() != nil {
				t.Errorf("step %d: no earlier step shows %s open", i, hold.GetHoldId())
			} else if !proto.Equal(before, hold) {
				t.Errorf("step %d: the open hold changed from %v to %v", i, before, hold)
			}
		default:
			t.Errorf("step %d: a hold with status %d", i, status)
		}
	}
	// checkCreatorKept: a release doesn't rewrite who asked for the hold.
	checkCreatorKept := func() {
		t.Helper()
		before := stored[hold.GetHoldId()]
		if hold == nil || before == nil {
			return
		}
		if !proto.Equal(before.GetActor(), hold.GetActor()) || !proto.Equal(before.GetDelegate(), hold.GetDelegate()) ||
			before.GetGeneration() != hold.GetGeneration() {
			t.Errorf("step %d: the release changed %v to %v", i, before, hold)
		}
	}

	const releaseSuffix = "/release"
	switch r := decodeStrict(t, s.RequestType, s.Request).(type) {
	case *flowv1.CreateDelegatedHoldRequest:
		if s.Route != "POST /v1/delegated/holds" {
			t.Errorf("step %d: route %s", i, s.Route)
		}
		checkActor(r.GetActor())
		checkCreated(r.GetTargetKind(), r.GetTargetId())
		if status == 201 {
			checkRecorded(r.GetActor(), hold.GetActor(), hold.GetDelegate())
		}
	case *flowv1.ReleaseDelegatedHoldRequest:
		id, ok := strings.CutPrefix(s.Route, "POST /v1/delegated/holds/")
		if !ok || !strings.HasSuffix(id, releaseSuffix) {
			t.Fatalf("step %d: route %s", i, s.Route)
		}
		if r.GetHoldId() != strings.TrimSuffix(id, releaseSuffix) {
			want(400, "a hold_id that isn't the one in the path")
		}
		checkActor(r.GetActor())
		if hold != nil {
			checkRecorded(r.GetActor(), hold.GetReleasedBy(), hold.GetReleasedDelegate())
			checkCreatorKept()
		}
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
		checkCreated(r.GetTargetKind(), r.GetTargetId())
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
		checkCreatorKept()
	default:
		t.Errorf("step %d: unexpected request %s", i, s.RequestType)
	}
}
