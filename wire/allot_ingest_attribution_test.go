package wire_test

import (
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	allotv1 "github.com/Work-Fort/Proto/gen/go/workfort/allot/v1"
	"github.com/Work-Fort/Proto/wire"
)

// A body from before attribution existed decodes to the same message as ever,
// with attribution absent, and does not gain the key when written again.
func TestIngestWithoutAttribution(t *testing.T) {
	const body = `{"machine":"node-8","messages":[{"provider":"p","account":"a","id":"r1","ts":1797809994014,"project":"flow","session":"s","model":"m","family":"f","input":120,"output":30,"cw5m":1,"cw1h":2,"cr":3}],"limits":[{"provider":"p","account":"a","ts":1797809994014,"retryAt":1797810000000,"resetsAt":1797998400000,"session":"s","model":"m","code":"429"}]}`
	want := &allotv1.IngestRequest{
		Machine: "node-8",
		Messages: []*allotv1.IngestMessage{{
			Provider: "p", Account: "a", Id: "r1", Ts: 1797809994014, Project: "flow", Session: "s", Model: "m", Family: "f",
			Input: 120, Output: 30, Cw5M: 1, Cw1H: 2, Cr: 3,
		}},
		Limits: []*allotv1.IngestLimit{{
			Provider: "p", Account: "a", Ts: 1797809994014, RetryAt: 1797810000000, ResetsAt: 1797998400000, Session: "s", Model: "m", Code: "429",
		}},
	}
	got := &allotv1.IngestRequest{}
	if err := protojson.Unmarshal([]byte(body), got); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(got, want) {
		t.Errorf("decoded:\n got %v\nwant %v", got, want)
	}
	decodeReencode(t, body, &allotv1.IngestRequest{},
		`{"machine":"node-8","messages":[{"provider":"p","account":"a","id":"r1","ts":"1797809994014","project":"flow","session":"s","model":"m","family":"f","input":"120","output":"30","cw5m":"1","cw1h":"2","cr":"3"}],"limits":[{"provider":"p","account":"a","ts":"1797809994014","retry_at":"1797810000000","resets_at":"1797998400000","session":"s","model":"m","code":"429"}]}`)
}

// One batch mixes runs: full, partial and absent attribution stay with their
// own record, in both key styles.
func TestIngestMixedAttribution(t *testing.T) {
	full := &allotv1.UsageAttribution{
		AgentId: "agt_1", Runtime: "adjutant-native", FlowTeamId: "team_1", FlowProjectId: "prj_1",
		FlowInstanceId: "ins_1", FlowWorkItemId: "wi_1", FlowWorkerRunId: "run_1", TurnId: "turn_1",
	}
	batch := &allotv1.IngestRequest{
		Machine: "node-8",
		Messages: []*allotv1.IngestMessage{
			{Id: "r1", Attribution: full},
			{Id: "r2", Attribution: &allotv1.UsageAttribution{AgentId: "agt_2", Runtime: "adjutant-acp"}},
			{Id: "r3"},
		},
		Limits: []*allotv1.IngestLimit{
			{Code: "429", Attribution: &allotv1.UsageAttribution{FlowWorkerRunId: "run_2"}},
			{Code: "429"},
			{Code: "529", Attribution: full},
		},
	}
	const fullSnake = `{"agent_id":"agt_1","runtime":"adjutant-native","flow_team_id":"team_1","flow_project_id":"prj_1","flow_instance_id":"ins_1","flow_work_item_id":"wi_1","flow_worker_run_id":"run_1","turn_id":"turn_1"}`
	const fullCamel = `{"agentId":"agt_1","runtime":"adjutant-native","flowTeamId":"team_1","flowProjectId":"prj_1","flowInstanceId":"ins_1","flowWorkItemId":"wi_1","flowWorkerRunId":"run_1","turnId":"turn_1"}`
	const snake = `{"machine":"node-8","messages":[{"id":"r1","attribution":` + fullSnake + `},{"id":"r2","attribution":{"agent_id":"agt_2","runtime":"adjutant-acp"}},{"id":"r3"}],"limits":[{"code":"429","attribution":{"flow_worker_run_id":"run_2"}},{"code":"429"},{"code":"529","attribution":` + fullSnake + `}]}`
	const camel = `{"machine":"node-8","messages":[{"id":"r1","attribution":` + fullCamel + `},{"id":"r2","attribution":{"agentId":"agt_2","runtime":"adjutant-acp"}},{"id":"r3"}],"limits":[{"code":"429","attribution":{"flowWorkerRunId":"run_2"}},{"code":"429"},{"code":"529","attribution":` + fullCamel + `}]}`

	got, err := wire.Marshal(batch)
	if err != nil {
		t.Fatal(err)
	}
	if string(got) != snake {
		t.Errorf("Marshal:\n got %s\nwant %s", got, snake)
	}
	for name, body := range map[string]string{"snake_case": snake, "camelCase": camel} {
		back := &allotv1.IngestRequest{}
		if err := protojson.Unmarshal([]byte(body), back); err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if !proto.Equal(back, batch) {
			t.Errorf("%s:\n got %v\nwant %v", name, back, batch)
		}
	}
}

// Attribution belongs to a record: the batch itself has no such key.
func TestIngestAttributionIsPerRecord(t *testing.T) {
	if err := protojson.Unmarshal([]byte(`{"attribution":{"agent_id":"agt_1"}}`), &allotv1.IngestRequest{}); err == nil {
		t.Error("IngestRequest accepted a batch-level attribution")
	}
}
