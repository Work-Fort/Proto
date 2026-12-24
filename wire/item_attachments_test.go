package wire_test

import (
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

func itemAttachmentSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"flow/v1/list_work_item_attachments_response.json": &flowv1.ListWorkItemAttachmentsResponse{
			Attachments: []*flowv1.WorkItemAttachment{
				{
					Id: "att_1", WorkItemId: "wi_6450fabc", Filename: "render.mp4", ContentType: "video/mp4",
					SizeBytes: 5368709120, Source: "upload", CreatedBy: "sample-dev", CreatedAt: timestamppb.New(firedAt),
					Url:          "/media/att_1?exp=1797500000&sig=sample",
					DownloadUrl:  "/media/att_1?disposition=attachment&exp=1797500000&sig=sample",
					UrlExpiresAt: timestamppb.New(firedAt.Add(time.Hour)),
				},
				{
					Id: "att_2", WorkItemId: "wi_6450fabc", Filename: "notes.txt", ContentType: "text/plain",
					SizeBytes: 12, Source: "sharkfin", SharkfinAttachmentId: "att_sf", CreatedAt: timestamppb.New(firedAt),
				},
			},
		},
	}
}

// Flow's hand-written body sends size_bytes as a number.
func TestWorkItemAttachmentReadsFlowBody(t *testing.T) {
	const body = `{"id":"att_1","work_item_id":"wi_1","filename":"a.png","content_type":"image/png","size_bytes":3,` +
		`"source":"upload","created_at":"2026-12-23T19:06:25.068378226Z"}`
	var a flowv1.WorkItemAttachment
	if err := wire.Unmarshal([]byte(body), &a); err != nil {
		t.Fatal(err)
	}
	if a.GetSizeBytes() != 3 || a.GetCreatedAt().GetNanos() != 68378226 || a.GetUrl() != "" || a.UrlExpiresAt != nil {
		t.Errorf("read %v", &a)
	}
}

func TestListWorkItemAttachmentsEmpty(t *testing.T) {
	for _, in := range []string{`{}`, `{"attachments":[]}`} {
		decodeReencode(t, in, &flowv1.ListWorkItemAttachmentsResponse{}, `{}`)
	}
}
