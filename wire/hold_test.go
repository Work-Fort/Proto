package wire_test

import (
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	adjutantv1 "github.com/Work-Fort/Proto/gen/go/workfort/adjutant/v1"
	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

// Redacted sample IDs: no real agents, VMs or people.
const (
	sampleHoldID = "hld_0a1b2c3d"
	sampleVMID   = "vm_5e6f7a8b"
)

var (
	sampleKaz       = &commonv1.ActorRef{Id: "usr_1", Username: "kaz", Kind: "user"}
	sampleSharkfin  = &commonv1.ActorRef{Id: "svc_sharkfin", Username: "sharkfin", Kind: "service"}
	sampleHoldActor = &flowv1.DelegatedHoldActor{ActorIssuer: "https://id.example.com", ActorSubject: "248289761001"}
	sampleWorker    = &commonv1.AgentAttempt{Attempt: &commonv1.AgentAttempt_Worker{
		Worker: &commonv1.WorkerAttempt{SpawnAttemptId: "spa_9c8d7e6f", VmId: sampleVMID}}}
	sampleAgent = &commonv1.AgentAttempt{Attempt: &commonv1.AgentAttempt_Agent{
		Agent: &commonv1.RunnerIncarnation{IncarnationId: "inc_4d3c2b1a"}}}
)

func vmGen(n uint32) *uint32 { return &n }
func boolp(b bool) *bool     { return &b }

// holdSamples are the agent hold, runner control and Nexus VM hold bodies
// (Flow wi_76cd05f9, Adjutant wi_7e8b88ac, Nexus wi_342aa03d).
func holdSamples() map[string]proto.Message {
	at := timestamppb.New(firedAt)
	later := timestamppb.New(firedAt.Add(2 * time.Second))
	holding := &flowv1.Hold{
		HoldId: sampleHoldID, Generation: 3,
		Target:    &flowv1.HoldTarget{Kind: "worker", Id: "wkr_wi_1234abcd"},
		State:     "paused_unconfirmed",
		Actor:     sampleKaz,
		Delegate:  sampleSharkfin,
		Reason:    "deleting files outside its repository",
		Attempt:   sampleWorker,
		CreatedAt: at, UpdatedAt: later,
		Runner: &flowv1.HoldDelivery{Status: "unreachable", Detail: "no answer within 5s", UpdatedAt: later},
		Vm:     &flowv1.HoldDelivery{Status: "paused", UpdatedAt: at, VmHoldGeneration: vmGen(7)},
		Origin: "flow",
	}
	released := &flowv1.Hold{
		HoldId: "hld_1b2c3d4e", Generation: 1,
		Target:    &flowv1.HoldTarget{Kind: "agent", Id: "agt_flow_lead"},
		State:     "released",
		Actor:     sampleKaz,
		Reason:    "looping on the same command",
		Attempt:   sampleAgent,
		CreatedAt: at, UpdatedAt: later, ReleasedAt: later,
		ReleasedBy: sampleKaz,
		Runner:     &flowv1.HoldDelivery{Status: "released", UpdatedAt: later},
		Origin:     "flow",
	}
	// A VM hold Flow first learned about from a Nexus event: Flow mints its
	// own hold_id and generation, actor is Nexus's principal, and the record
	// stays open until Nexus reports "released".
	fromNexus := &flowv1.Hold{
		HoldId: "hld_2c3d4e5f", Generation: 4,
		Target:    &flowv1.HoldTarget{Kind: "worker", Id: "wkr_wi_1234abcd"},
		State:     "paused_unconfirmed",
		Actor:     sampleKaz,
		Reason:    "deleting files outside its repository",
		Attempt:   sampleWorker,
		CreatedAt: at, UpdatedAt: later,
		Runner: &flowv1.HoldDelivery{Status: "pending", UpdatedAt: at},
		Vm:     &flowv1.HoldDelivery{Status: "paused", UpdatedAt: at, VmHoldGeneration: vmGen(8)},
		Origin: "nexus",
	}
	// Held and released through a delegate, by two people who have the same
	// subject at different issuers.
	delegated := proto.Clone(released).(*flowv1.Hold)
	delegated.HoldId, delegated.Generation = "hld_3d4e5f60", 2
	delegated.Actor = &commonv1.ActorRef{Id: "usr_1", Username: "kaz", Kind: "user",
		Subject: sampleHoldActor.GetActorSubject(), Issuer: &sampleHoldActor.ActorIssuer}
	delegated.Delegate = sampleSharkfin
	delegated.ReleasedBy = &commonv1.ActorRef{Id: "usr_2", Username: "robin", Kind: "user",
		Subject: sampleHoldActor.GetActorSubject(), Issuer: proto.String("https://login.example.org/")}
	delegated.ReleasedDelegate = sampleSharkfin
	vmHold := &nexusv1.VmHold{Held: true, Generation: 7, HoldId: sampleHoldID,
		Reason: "deleting files outside its repository", Principal: "flow"}
	legacy, _ := structpb.NewStruct(map[string]any{"hold_generation": 7, "hold_id": sampleHoldID,
		"principal": "flow", "held": true, "paused": true})
	return map[string]proto.Message{
		"flow/v1/create_hold_request_delegated.json": &flowv1.CreateHoldRequest{
			TargetKind: "worker", TargetId: "wkr_wi_1234abcd",
			Reason: "deleting files outside its repository", Actor: sampleKaz,
		},
		"flow/v1/create_delegated_hold_request.json": &flowv1.CreateDelegatedHoldRequest{
			TargetKind: "worker", TargetId: "wkr_wi_1234abcd",
			Reason: "deleting files outside its repository", Actor: sampleHoldActor,
		},
		"flow/v1/release_delegated_hold_request.json": &flowv1.ReleaseDelegatedHoldRequest{
			HoldId: sampleHoldID, Generation: 3, Actor: sampleHoldActor,
		},
		"flow/v1/hold_released_delegated.json":   delegated,
		"flow/v1/hold_paused_unconfirmed.json":   holding,
		"flow/v1/hold_released.json":             released,
		"flow/v1/hold_nexus_origin.json":         fromNexus,
		"flow/v1/release_hold_request.json":      &flowv1.ReleaseHoldRequest{Generation: 3},
		"flow/v1/active_hold_response.json":      &flowv1.ActiveHoldResponse{Active: boolp(true), Hold: holding},
		"flow/v1/active_hold_response_none.json": &flowv1.ActiveHoldResponse{Active: boolp(false)},
		"flow/v1/hold_conflict.json":             &flowv1.HoldConflict{Code: "stale_generation", Hold: holding},
		"flow/v1/hold_event_released.json": &flowv1.HoldEvent{
			Meta: &commonv1.EventMeta{Source: "flow", Subject: "hld_1b2c3d4e"},
			Hold: released, PreviousState: "quiesced", Timestamp: later,
		},
		"adjutant/v1/runner_interrupt.json": &adjutantv1.RunnerInterrupt{
			HoldId: sampleHoldID, Generation: 3, Attempt: sampleWorker,
			Reason: "deleting files outside its repository",
		},
		"adjutant/v1/runner_release.json": &adjutantv1.RunnerRelease{
			HoldId: "hld_1b2c3d4e", Generation: 1, Attempt: sampleAgent,
		},
		"adjutant/v1/runner_control_status_quiesced.json": &adjutantv1.RunnerControlStatus{
			HoldId: "hld_1b2c3d4e", Generation: 1, Attempt: sampleAgent,
			Status: "quiesced", UpdatedAt: later,
		},
		"adjutant/v1/runner_control_status_refused.json": &adjutantv1.RunnerControlStatus{
			HoldId: sampleHoldID, Generation: 2, Attempt: sampleWorker,
			Status: "refused", Reason: "stale_generation", UpdatedAt: at,
		},
		"nexus/v1/hold_vm_request.json": &nexusv1.HoldVmRequest{HoldId: sampleHoldID,
			Reason: "deleting files outside its repository"},
		"nexus/v1/release_vm_request.json": &nexusv1.ReleaseVmRequest{Generation: 7},
		"nexus/v1/vm_event_held.json": &nexusv1.VmEvent{
			Meta: &commonv1.EventMeta{Source: "nexus", Subject: sampleVMID},
			Type: "held", VmId: sampleVMID, VmName: "flow-worker-1234", NodeId: "node_a",
			RunsAs: "flow-dev", State: "paused", Reason: "deleting files outside its repository",
			Timestamp: at, Metadata: legacy, Hold: vmHold,
		},
		"nexus/v1/vm_event_released_stopped.json": &nexusv1.VmEvent{
			Meta: &commonv1.EventMeta{Source: "nexus", Subject: sampleVMID},
			Type: "released", VmId: sampleVMID, VmName: "flow-worker-1234", NodeId: "node_a",
			RunsAs: "flow-dev", State: "stopped", Timestamp: later,
			Hold:           &nexusv1.VmHold{Generation: 7, HoldId: sampleHoldID, Principal: "kaz"},
			ReleaseOutcome: "stopped",
		},
		"nexus/v1/vm_ref_held.json": &nexusv1.VmRef{
			Id: sampleVMID, Name: "flow-worker-1234", NodeId: "node_a", RunsAs: "flow-dev",
			State: "paused", Hold: vmHold, Paused: true,
		},
	}
}

func TestHoldWire(t *testing.T) {
	// Explicit active:false, never an empty body.
	raw, err := wire.Marshal(&flowv1.ActiveHoldResponse{Active: boolp(false)})
	if err != nil {
		t.Fatal(err)
	}
	if string(raw) != `{"active":false}` {
		t.Errorf("no hold = %s, want {\"active\":false}", raw)
	}
	// Generations are JSON numbers on every side, like Nexus's REST.
	raw, _ = wire.Marshal(&flowv1.ReleaseHoldRequest{Generation: 3})
	if string(raw) != `{"generation":3}` {
		t.Errorf("release = %s", raw)
	}
	raw, _ = wire.Marshal(&nexusv1.VmHold{Generation: 7})
	if string(raw) != `{"generation":7}` {
		t.Errorf("vm hold = %s", raw)
	}
	// Flow's create body reads as written by Sharkfin.
	var req flowv1.CreateHoldRequest
	if err := wire.Unmarshal([]byte(`{"target_kind":"agent","target_id":"agt_1","reason":"r","actor":{"username":"kaz","kind":"user"},"extra":1}`), &req); err != nil {
		t.Fatal(err)
	}
	if req.GetTargetKind() != "agent" || req.GetActor().GetUsername() != "kaz" {
		t.Errorf("create = %v", &req)
	}
	// Nexus's typed hold reads from what Nexus sends today (metadata only),
	// and the typed fields are additive.
	var ev nexusv1.VmEvent
	if err := wire.Unmarshal([]byte(`{"type":"held","vm_id":"vm_1","metadata":{"hold_generation":4},"hold":{"held":true,"generation":4,"hold_id":"hld_1"},"release_outcome":""}`), &ev); err != nil {
		t.Fatal(err)
	}
	if ev.GetHold().GetGeneration() != 4 || ev.GetHold().GetHoldId() != "hld_1" {
		t.Errorf("vm event hold = %v", ev.GetHold())
	}
}

// Every event travels as a Standard Webhook named by its type.
func TestHoldWebhooks(t *testing.T) {
	samples := holdSamples()
	for typ, name := range map[string]string{
		"hold.released": "flow/v1/hold_event_released.json",
		"vm.held":       "nexus/v1/vm_event_held.json",
		"vm.released":   "nexus/v1/vm_event_released_stopped.json",
	} {
		body, err := wire.MarshalStandardWebhook(typ, firedAt, samples[name])
		if err != nil {
			t.Fatal(err)
		}
		got := samples[name].ProtoReflect().New().Interface()
		gotType, _, err := wire.UnmarshalStandardWebhook(body, got)
		if err != nil || gotType != typ || !proto.Equal(got, samples[name]) {
			t.Errorf("%s: type %q err %v", typ, gotType, err)
		}
	}
}

// Attempts name exactly one run; samples never use wildcards or empty IDs.
func TestHoldAttemptsConcrete(t *testing.T) {
	for _, a := range []*commonv1.AgentAttempt{sampleWorker, sampleAgent} {
		var ids []string
		switch v := a.GetAttempt().(type) {
		case *commonv1.AgentAttempt_Worker:
			ids = []string{v.Worker.GetSpawnAttemptId(), v.Worker.GetVmId()}
		case *commonv1.AgentAttempt_Agent:
			ids = []string{v.Agent.GetIncarnationId()}
		default:
			t.Fatalf("attempt without a variant: %v", a)
		}
		for _, id := range ids {
			if id == "" || strings.ContainsAny(id, "*?") {
				t.Errorf("attempt id %q is not concrete", id)
			}
		}
	}
}
