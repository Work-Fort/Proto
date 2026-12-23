package wire_test

import (
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

// itemDecisionSamples are the bodies of Flow's POST /v1/items/{id}/approve and
// /reject, and the work item they answer.
func itemDecisionSamples() map[string]proto.Message {
	return map[string]proto.Message{
		// The digest is the one of item_gate_container_image.json.
		"flow/v1/approve_work_item_request_subject.json": &flowv1.ApproveWorkItemRequest{
			Comment:       "Checked the image and the destination.",
			SubjectDigest: sha256Hex("sample container image deploy action"),
			TransitionId:  "trn_deploy",
			FieldsPatch: &structpb.Struct{Fields: map[string]*structpb.Value{
				"window":     structpb.NewStringValue("tonight"),
				"last_error": structpb.NewNullValue(),
			}},
		},
		"flow/v1/approve_work_item_request_commit.json": &flowv1.ApproveWorkItemRequest{
			Comment: "Reviewed the new head.",
			Commit:  proto.String(bundleSHA),
		},
		"flow/v1/reject_work_item_request.json": &flowv1.RejectWorkItemRequest{
			Comment: "The destination is wrong.",
		},
		"flow/v1/work_item.json": &flowv1.WorkItem{
			Id: "wi_6450fabc", InstanceId: "ins_00112233", Title: "Deploy the sample service",
			Description: "Roll out **v1.2.3**.", CurrentStepId: "stp_approval",
			AssignedAgentId: "sample-dev", Priority: "high",
			Fields: &structpb.Struct{Fields: map[string]*structpb.Value{
				"requester": structpb.NewStringValue("sample-lead"),
				"urgent":    structpb.NewBoolValue(true),
			}},
			ApprovedCommit: bundleSHA,
			ExternalLinks: []*flowv1.WorkItemExternalLink{
				{
					Id: "lnk_1", WorkItemId: "wi_6450fabc", ServiceType: "pull_request", Adapter: "github",
					ExternalId: "work-fort/sample#42", Url: "https://github.com/work-fort/sample/pull/42",
				},
				{Id: "lnk_2", WorkItemId: "wi_6450fabc", ServiceType: "blocked_by", Adapter: "flow", ExternalId: "wi_7561abcd"},
			},
			MilestoneId: "ms_1", Bucket: "backlog", Rank: 2048,
			Sharkfin: &flowv1.WorkItemSharkfinLink{
				Channel: "flow", Seq: 1234, Url: "/chat?channel=flow&seq=1234", Source: "gate_card", GateCardId: "gcd_1",
			},
			CanWrite: proto.Bool(true), CanComment: proto.Bool(false),
			BlockedBy: []string{"wi_7561abcd"},
			CreatedAt: timestamppb.New(firedAt), UpdatedAt: timestamppb.New(firedAt.Add(time.Hour)),
		},
	}
}

// A null in fields_patch deletes the key, so it must survive; an empty commit
// is not the same as none.
func TestApproveWorkItemPresence(t *testing.T) {
	for want, msg := range map[string]proto.Message{
		`{}`:            &flowv1.ApproveWorkItemRequest{},
		`{"commit":""}`: &flowv1.ApproveWorkItemRequest{Commit: proto.String("")},
		`{"fields_patch":{"last_error":null}}`: &flowv1.ApproveWorkItemRequest{FieldsPatch: &structpb.Struct{
			Fields: map[string]*structpb.Value{"last_error": structpb.NewNullValue()},
		}},
	} {
		raw, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		if string(raw) != want {
			t.Errorf("got %s, want %s", raw, want)
		}
		var back flowv1.ApproveWorkItemRequest
		if err := wire.Unmarshal(raw, &back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(&back, msg) {
			t.Errorf("%s: read back as %v", want, &back)
		}
	}
}

// Flow's hand-written answer sends rank as a number and nanosecond times.
func TestWorkItemReadsFlowBody(t *testing.T) {
	const body = `{"id":"wi_1","instance_id":"ins_1","title":"T","description":"","current_step_id":"stp_1",` +
		`"priority":"normal","fields":{"n":1},"bucket":"backlog","rank":1024,` +
		`"created_at":"2026-12-23T19:06:25.068378226Z","updated_at":"2026-12-23T13:06:25-06:00"}`
	var w flowv1.WorkItem
	if err := wire.Unmarshal([]byte(body), &w); err != nil {
		t.Fatal(err)
	}
	if w.GetRank() != 1024 || w.GetCreatedAt().GetNanos() != 68378226 || w.GetUpdatedAt().AsTime().Hour() != 19 {
		t.Errorf("read %v", &w)
	}
	if w.CanWrite != nil || w.CanComment != nil || w.Sharkfin != nil {
		t.Errorf("GET-only fields must stay unset: %v", &w)
	}
}
