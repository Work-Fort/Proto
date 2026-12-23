package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

// itemSearchSamples are the query of GET /v1/items by gate subject, and its
// answer with include=subject.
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
