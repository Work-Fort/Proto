package wire_test

import (
	"bytes"
	"encoding/json"
	"os"
	"reflect"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/known/structpb"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

// nexusSchedulerSamples are bodies of Nexus's job, queue, state and usage
// endpoints.
func nexusSchedulerSamples() map[string]proto.Message {
	const at = "2026-12-24T04:00:00Z"
	engine, err := structpb.NewValue(map[string]any{"engine": "sample-engine", "image_tag": "v1", "memory_gib": 24})
	if err != nil {
		panic(err)
	}
	baseline := structpb.NewStringValue("baseline")
	return map[string]proto.Message{
		"nexus/v1/list_jobs_response.json": &nexusv1.ListJobsResponse{
			Jobs: []*nexusv1.JobSummary{
				{
					Id: "bench-1", Owner: "sample-dev", Priority: 10, Attempt: 1, State: "running", Server: "engine",
					ServerSpec: engine, ServerKey: "k1", Steps: 2, StepsDone: 1, Exits: []int32{0}, Seconds: 61.5,
					SubmittedAt: at, StartedAt: at, ServedModels: []string{"sample-model"}, EngineState: "sample",
				},
				{
					Id: "bench-2", Owner: "sample-dev", Attempt: 1, State: "pending", Server: "baseline",
					ServerSpec: baseline, ServerKey: "baseline", Steps: 1, SubmittedAt: at,
					StartAfter:     []string{"bench-1"},
					Dependencies:   []*nexusv1.JobDependency{{Id: "bench-1", State: "running"}},
					DependencyWait: "waits for bench-1 (running)",
				},
			},
			Total: 2, Limit: 100,
		},
		"nexus/v1/queue_state.json": &nexusv1.QueueState{
			Machine: "node-1", Seq: 42, StepsDetached: true, InstalledServer: engine, Installed: "variant",
			InstalledJob: "bench-1", CurrentJob: "bench-1", CurrentState: "running", CurrentStep: "01-run", CurrentSince: at,
			ElapsedSeconds: 61.5, BackgroundSlots: 1, BuildSlots: 2,
			Builds:          []*nexusv1.LaneJob{{Id: "build-1", Owner: "sample-ci", State: "running", Since: at}},
			Memory:          &nexusv1.NodeMemoryClaims{CapacityGib: 128, ReservedGib: 8, UsableGib: 120, Main: "bench-1", MainGib: 24, Builds: 1, BuildsGib: 16, FreeGib: 80, BuildsPoolGib: 64},
			MemAvailableGib: proto.Float64(77.5), Counts: map[string]int32{"pending": 1, "running": 2},
			Progress:    &nexusv1.JobProgress{Step: 1, StepName: "01-run", Steps: 2, Fraction: proto.Float64(0)},
			Reservation: &nexusv1.QueueReservation{Owner: "sample-dev", Created: at, EndsAt: at, GraceMinutes: 5},
		},
		"nexus/v1/set_job_priority_request.json": &nexusv1.SetJobPriorityRequest{Priority: proto.Int32(0)},
		"nexus/v1/reserve_queue_request.json": &nexusv1.ReserveQueueRequest{
			Owner: "sample-dev", Minutes: 90, GraceMinutes: proto.Int32(0), HoldBackground: true, Note: "benchmarks",
		},
		"nexus/v1/import_server_states_request.json": &nexusv1.ImportServerStatesRequest{
			States:  []*nexusv1.SetServerStateRequest{{Name: "idle", Description: "Between jobs", Server: baseline}},
			Default: proto.String(""),
		},
		"nexus/v1/machine_usage_report.json": &nexusv1.MachineUsageReport{
			Timezone: "UTC", From: at, To: at, Now: at, Machines: []string{"node-1"},
			Total: []*nexusv1.UsageLaneTotals{{
				Machine: "node-1", Lane: "main", Slots: 1, WallS: 86400, BusyS: 21600, IdleS: 64800,
				IdleByReason: map[string]float64{"idle_empty": 64800},
				Utilization:  proto.Float64(0.25), UtilizationActive: proto.Float64(0.25),
			}},
			Energy:  []*nexusv1.UsageEnergy{{Machine: "node-1", Partial: true}},
			ByOwner: []*nexusv1.UsageGroup{{Name: "sample-dev", BusyS: 21600, MainS: 21600}},
		},
	}
}

// jsonValue decodes JSON with numbers as text, because int64 is written as a
// JSON string.
func jsonValue(t *testing.T, raw []byte) any {
	t.Helper()
	dec := json.NewDecoder(bytes.NewReader(raw))
	dec.UseNumber()
	var v any
	if err := dec.Decode(&v); err != nil {
		t.Fatal(err)
	}
	var text func(any) any
	text = func(v any) any {
		switch v := v.(type) {
		case json.Number:
			return v.String()
		case map[string]any:
			for k := range v {
				v[k] = text(v[k])
			}
		case []any:
			for i := range v {
				v[i] = text(v[i])
			}
		}
		return v
	}
	return text(v)
}

// testdata/nexus_scheduler_bodies.json has the bodies that Nexus d52bdc8 writes
// (or, for requests, reads), by message name. They were made by filling every
// field of Nexus's own Go structs and encoding them with its own JSON code.
// Unknown keys fail, nothing may be lost, and every field must be used.
func TestNexusSchedulerBodies(t *testing.T) {
	raw, err := os.ReadFile("testdata/nexus_scheduler_bodies.json")
	if err != nil {
		t.Fatal(err)
	}
	var bodies map[string]json.RawMessage
	if err := json.Unmarshal(raw, &bodies); err != nil {
		t.Fatal(err)
	}
	if len(bodies) < 32 {
		t.Fatalf("only %d bodies", len(bodies))
	}
	for name, today := range bodies {
		t.Run(name, func(t *testing.T) {
			typ, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName("workfort.nexus.v1." + name))
			if err != nil {
				t.Fatal(err)
			}
			msg := typ.New()
			if err := protojson.Unmarshal(today, msg.Interface()); err != nil {
				t.Fatalf("a key without a field: %v", err)
			}
			got, err := wire.Marshal(msg.Interface())
			if err != nil {
				t.Fatal(err)
			}
			if g, w := jsonValue(t, got), jsonValue(t, today); !reflect.DeepEqual(g, w) {
				t.Errorf("changed:\n got %v\nwant %v", g, w)
			}
			fields := msg.Descriptor().Fields()
			for i := range fields.Len() {
				if !msg.Has(fields.Get(i)) {
					t.Errorf("Nexus has no key for field %s", fields.Get(i).Name())
				}
			}
		})
	}
}

// Requests whose body is not a Go struct in Nexus, and answers with null or a
// zero that means something.
func TestNexusSchedulerSpecialBodies(t *testing.T) {
	for _, c := range []struct {
		name, today string
		msg         proto.Message
		want        string
	}{
		{"priority 0", `{"priority":0}`, &nexusv1.SetJobPriorityRequest{}, `{"priority":0}`},
		{"move", `{"to":"before","ref":"job-2"}`, &nexusv1.MoveJobRequest{}, `{"to":"before","ref":"job-2"}`},
		{"no reservation", `{"reservation":null}`, &nexusv1.QueueReservationResponse{}, `{}`},
		{"no artifacts", `{"job":"b","state":"done","artifacts":null,"bytes":0}`, &nexusv1.ListJobArtifactsResponse{}, `{"job":"b","state":"done"}`},
		{"utilization not known", `{"machine":"m","utilization":null,"utilization_active":0}`, &nexusv1.UsageLaneTotals{}, `{"machine":"m","utilization_active":0}`},
		{"last page", `{"timezone":"UTC","intervals":[]}`, &nexusv1.ListUsageIntervalsResponse{}, `{"timezone":"UTC"}`},
		{"sync to every peer", `{}`, &nexusv1.SyncStagedBundleRequest{}, `{}`},
		{"removed state", `{"removed":"idle"}`, &nexusv1.RemoveServerStateResponse{}, `{"removed":"idle"}`},
		{"removed engine state", `{"removed":"small"}`, &nexusv1.RemoveEngineStateResponse{}, `{"removed":"small"}`},
		{"set state", `{"description":"D","server":"baseline"}`, &nexusv1.SetServerStateRequest{}, `{"description":"D","server":"baseline"}`},
		{"set engine state", `{"description":"D","server":{"engine":"e"}}`, &nexusv1.SetEngineStateRequest{}, `{"description":"D","server":{"engine":"e"}}`},
		{"import, default kept", `{"states":[{"name":"s","server":"baseline"}]}`, &nexusv1.ImportServerStatesRequest{}, `{"states":[{"server":"baseline","name":"s"}]}`},
		{"resolve, a flag removed", `{"image_tag":"v2","flags":{"--ctx":null},"env":{"A":"1"},"config":{"a":{"b":null}},"models_dir":"d","memory_gib":8,"worker":{"image_tag":"v2"}}`,
			&nexusv1.ResolveEngineStateRequest{},
			`{"image_tag":"v2","flags":{"--ctx":null},"env":{"A":"1"},"config":{"a":{"b":null}},"models_dir":"d","memory_gib":8,"worker":{"image_tag":"v2"}}`},
	} {
		t.Run(c.name, func(t *testing.T) {
			if err := protojson.Unmarshal([]byte(c.today), c.msg.ProtoReflect().New().Interface()); err != nil {
				t.Fatalf("a key without a field: %v", err)
			}
			decodeReencode(t, c.today, c.msg, c.want)
		})
	}
}
