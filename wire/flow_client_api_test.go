package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

func stringList(values ...string) *structpb.ListValue {
	l := &structpb.ListValue{}
	for _, v := range values {
		l.Values = append(l.Values, structpb.NewStringValue(v))
	}
	return l
}

// flowClientSamples are bodies of Flow endpoints that only its web UI and CLI
// call.
func flowClientSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"flow/v1/workflow_instance.json": &flowv1.WorkflowInstance{
			Id: "ins_1", Key: "app-sdlc", TemplateId: "tpl_1", TemplateVersion: 3, TeamId: "tm_1",
			Lead: "agt_1", ProjectId: "prj_1", Name: "App SDLC", Status: "active",
			Rules: []*flowv1.InstanceRule{{
				Key: "ask", On: "item.entered_step", When: `step.key == "review"`,
				Do: []*flowv1.RuleAction{
					{GateCard: &flowv1.RuleGateCard{
						Options:    []*flowv1.RuleGateCardOption{{Label: "Approve", Action: "approve"}},
						AllowOther: proto.Bool(false), For: []string{"sample-lead"},
					}},
					{Post: &flowv1.RulePost{Text: "{{item.title}} waits", Mentions: &structpb.ListValue{}}, Optional: true},
				},
			}},
			CreatedAt: timestamppb.New(firedAt), UpdatedAt: timestamppb.New(firedAt),
			TagCounts: []*flowv1.TagCount{{Tag: "docs", Count: 2}},
		},
		"flow/v1/update_workflow_instance_request.json": &flowv1.UpdateWorkflowInstanceRequest{
			Lead: proto.String(""), UiConfig: structpb.NewNullValue(),
			Rules: &structpb.ListValue{}, AcceptsItemsFrom: stringList("app-builds"),
			TeamId: proto.String("tm_2"), ProjectId: proto.String(""),
		},
		"flow/v1/item_worker.json": &flowv1.ItemWorker{
			WorkItemId: "wi_1", InstanceId: "ins_1", Title: "Add a type", StepId: "stp_dev", InWorkerSteps: true,
			State: "stopped", LastExitCode: proto.Int32(0), OperatorStopped: true,
			WipBranch: &flowv1.WorkerWipBranch{Repo: "app", Name: "wip/wi_1", Commit: "0123abcd"},
		},
		"flow/v1/rule_run.json": &flowv1.RuleRun{
			Id: "run_1", RuleKey: "ask", EventId: "evt_1", Trigger: "item.entered_step", Status: "succeeded",
			Attempts: 2, Depth: 1, ItemIds: []string{"wi_1"}, Warnings: []string{"optional action 2 failed"}, Retries: 1,
			CreatedAt: timestamppb.New(firedAt), UpdatedAt: timestamppb.New(firedAt),
		},
		"flow/v1/flow_policy_document.json": &flowv1.FlowPolicyDocument{
			Revision: 7, Source: "database",
			Groups: map[string]*structpb.ListValue{"admins": stringList("alice", "bob"), "empty": {}},
			Flow: []*flowv1.FlowPolicyRule{{
				Id: "rul_1", Project: "*", Principals: []string{"group:admins"}, Capabilities: []string{"*"},
			}},
			ProtectedGroups: []string{"admins"},
		},
	}
}

func TestFlowClientSamplesRoundTrip(t *testing.T) {
	for name, want := range flowClientSamples() {
		raw, err := wire.Marshal(want)
		if err != nil {
			t.Fatal(err)
		}
		got := want.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, got); err != nil || !proto.Equal(got, want) {
			t.Errorf("%s: err %v, got %v", name, err, got)
		}
	}
}

// Update bodies tell a missing list or ui_config from one that empties it.
func TestFlowUpdatePresence(t *testing.T) {
	for _, c := range []struct {
		body string
		msg  proto.Message
	}{
		{`{}`, &flowv1.UpdateWorkflowInstanceRequest{}},
		{`{"team_id":"tm_2"}`, &flowv1.UpdateWorkflowInstanceRequest{}},
		{`{"team_id":""}`, &flowv1.UpdateWorkflowInstanceRequest{}},
		{`{"project_id":"app"}`, &flowv1.UpdateWorkflowInstanceRequest{}},
		{`{"project_id":""}`, &flowv1.UpdateWorkflowInstanceRequest{}},
		{`{"rules":[]}`, &flowv1.UpdateWorkflowInstanceRequest{}},
		{`{"rules":[{"do":[{"post":{"text":"hi"}}],"key":"k","on":"schedule"}]}`, &flowv1.UpdateWorkflowInstanceRequest{}},
		{`{"ui_config":null}`, &flowv1.UpdateWorkflowInstanceRequest{}},
		{`{"ui_config":{"color":"red"}}`, &flowv1.UpdateWorkflowInstanceRequest{}},
		{`{"steps":[],"ui_config":null}`, &flowv1.UpdateWorkflowTemplateRequest{}},
		{`{"events":[]}`, &flowv1.UpdateVocabularyRequest{}},
		{`{"tags":[]}`, &flowv1.UpdateWorkItemRequest{}},
		{`{"fields_patch":{"pr":null}}`, &flowv1.UpdateWorkItemRequest{}},
		{`{"attachment_ids":[]}`, &flowv1.UpdateWorkItemCommentRequest{}},
		{`{"instances":[]}`, &flowv1.UpdateFlowPolicyRuleRequest{}},
		{`{"labels":{}}`, &flowv1.ScheduleRequest{}},
	} {
		decodeReencode(t, c.body, c.msg, c.body)
	}
}

// Bodies as Flow's hand-written structs write them.
func TestFlowClientReadsTodaysBodies(t *testing.T) {
	var w flowv1.ItemWorker
	if err := wire.Unmarshal([]byte(`{"work_item_id":"wi_1","state":"stopped","operator_stopped":true,`+
		`"work_save":{"stop_id":"stop_1","branch":"wip/wi_1","pushed":true,"at":"2026-12-24T04:00:00Z"}}`), &w); err != nil {
		t.Fatal(err)
	}
	if !w.GetWorkPush().GetPushed() || w.GetWorkPush().GetStopId() != "stop_1" {
		t.Errorf("work_save read as %v", w.GetWorkPush())
	}

	var tpl flowv1.WorkflowTemplate
	if err := wire.Unmarshal([]byte(`{"id":"tpl_1","version":2,"ui_config":null}`), &tpl); err != nil {
		t.Fatal(err)
	}
	if tpl.UiConfig != nil || tpl.GetVersion() != 2 {
		t.Errorf("template read as %v", &tpl)
	}

	var card flowv1.GateCard
	if err := wire.Unmarshal([]byte(`{"id":"gc_1","question_message_id":123,"question_seq":45,"options":[]}`), &card); err != nil {
		t.Fatal(err)
	}
	if card.GetQuestionMessageId() != 123 || card.GetQuestionSeq() != 45 {
		t.Errorf("card read as %v", &card)
	}

	var s flowv1.Schedule
	if err := wire.Unmarshal([]byte(`{"id":"sch_1","interval":"90s","created_by":"alice","created_at":"2026-12-24T04:00:00Z",`+
		`"work_item":{"title":"Daily {{date}}","fields":{"n":1},"skip_if_open":true}}`), &s); err != nil {
		t.Fatal(err)
	}
	if s.GetInterval().GetSeconds() != 90 || !s.GetWorkItem().GetSkipIfOpen() || s.GetCreatedBy() != "alice" {
		t.Errorf("schedule read as %v", &s)
	}
}
