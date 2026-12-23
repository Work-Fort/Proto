package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

// itemSearchSamples are the query of GET /v1/items by gate subject, and its
// answer with include=subject; and an answer with a tagged and an untagged row.
func itemSearchSamples() map[string]proto.Message {
	gate := itemGateSamples()["flow/v1/item_gate_container_image.json"].(*flowv1.ItemGate)
	return map[string]proto.Message{
		"flow/v1/search_work_items_request_subject.json": &flowv1.SearchWorkItemsRequest{
			Limit:         50,
			NeedsMyAction: true,
			SubjectKind:   "container-image-deploy",
			// The second value contains a colon: only the first one splits.
			SubjectAction: []string{"destination:cluster-a", "image:ghcr.io/work-fort/sample:v1.2.3"},
			Include:       []string{"subject"},
		},
		"flow/v1/search_work_items_response_subject.json": &flowv1.SearchWorkItemsResponse{
			Items: []*flowv1.WorkItemRow{{
				Id: "wi_6450fabc", Title: "Deploy the sample service",
				InstanceId: "ins_00112233", InstanceName: "sample-deploys",
				CurrentStepId: "stp_approval", Status: "Approval", Tone: "warning", StepType: "gate",
				IsTerminal: proto.Bool(false), ActionKind: "approval", Priority: "high",
				Url:       "/flow/items/wi_6450fabc",
				UpdatedAt: timestamppb.New(firedAt),
				Subject:   gate.GetSubject(),
			}},
			Total: proto.Int32(1),
		},
		"flow/v1/search_work_items_response_tags.json": &flowv1.SearchWorkItemsResponse{
			Items: []*flowv1.WorkItemRow{
				{
					Id: "wi_00000001", Title: "Show tags in the item list",
					InstanceId: "ins_00112233", InstanceName: "sample-work",
					CurrentStepId: "stp_in_progress", Status: "In progress", Tone: "info", StepType: "task",
					IsTerminal: proto.Bool(false), Priority: "normal",
					Url:       "/flow/items/wi_00000001",
					UpdatedAt: timestamppb.New(firedAt),
					Tags:      []string{"docs", "ga", "web-ui"},
				},
				{
					Id: "wi_00000002", Title: "An item without tags",
					InstanceId: "ins_00112233", InstanceName: "sample-work",
					CurrentStepId: "stp_done", Status: "Done", Tone: "success", StepType: "task",
					IsTerminal: proto.Bool(true), Priority: "low",
					Url:       "/flow/items/wi_00000002",
					UpdatedAt: timestamppb.New(firedAt),
				},
			},
			Total: proto.Int32(2),
		},
	}
}

func TestItemSearchSubject(t *testing.T) {
	// Flow's answer without include=subject has no subject key.
	raw, err := wire.Marshal(&flowv1.WorkItemRow{Id: "wi_1"})
	if err != nil {
		t.Fatal(err)
	}
	if string(raw) != `{"id":"wi_1"}` {
		t.Errorf("row without subject = %s", raw)
	}
	var req flowv1.SearchWorkItemsRequest
	decodeReencode(t, `{"subject_action":["a:1","b:x:y"],"include":["subject"]}`, &req,
		`{"subject_action":["a:1","b:x:y"],"include":["subject"]}`)
}

func TestWorkItemTags(t *testing.T) {
	const tagged = `{"id":"wi_1","tags":["docs","ga","web-ui"]}`
	decodeReencode(t, tagged, &flowv1.WorkItemRow{}, tagged)
	decodeReencode(t, tagged, &flowv1.WorkItemRef{}, tagged)
	// No tags: a missing and an empty list read the same, and are left out.
	for _, in := range []string{`{"id":"wi_1"}`, `{"id":"wi_1","tags":[]}`} {
		decodeReencode(t, in, &flowv1.WorkItemRow{}, `{"id":"wi_1"}`)
		decodeReencode(t, in, &flowv1.WorkItemRef{}, `{"id":"wi_1"}`)
	}
}
