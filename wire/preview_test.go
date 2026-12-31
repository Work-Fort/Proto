package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/descriptorpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

// Every body of Pylon's previews, with its exact JSON. The TypeScript cases in
// ts/src/preview.test.ts are the same.
func TestPreviewRoundTrip(t *testing.T) {
	const at = `"2026-12-17T08:30:00Z"`
	ts := timestamppb.New(firedAt)
	for _, c := range []struct {
		name string
		msg  proto.Message
		want string
	}{
		{"nexus target", &pylonv1.CreatePreviewTargetRequest{Target: &pylonv1.CreatePreviewTargetRequest_Nexus{
			Nexus: &pylonv1.NexusPreviewTarget{VmId: "vm_1", EndpointName: "dev"},
		}}, `{"nexus":{"vm_id":"vm_1","endpoint_name":"dev"}}`},
		{"local target", &pylonv1.CreatePreviewTargetRequest{Target: &pylonv1.CreatePreviewTargetRequest_Local{
			Local: &pylonv1.LocalPreviewTarget{EndpointId: "ep_1"},
		}}, `{"local":{"endpoint_id":"ep_1"}}`},
		{"target response", &pylonv1.CreatePreviewTargetResponse{PreviewRef: "pvr_1"}, `{"preview_ref":"pvr_1"}`},
		{"relay-only request", &pylonv1.CreatePreviewRequest{PreviewRef: "pvr_1"}, `{"preview_ref":"pvr_1"}`},
		{"relay-only response", &pylonv1.CreatePreviewResponse{PreviewId: "pv_1", ExpiresAt: ts},
			`{"preview_id":"pv_1","expires_at":` + at + `}`},
		{"web request", &pylonv1.CreatePreviewRequest{PreviewRef: "pvr_1", ParentOrigin: "https://fort.example.com"},
			`{"preview_ref":"pvr_1","parent_origin":"https://fort.example.com"}`},
		{"web response", &pylonv1.CreatePreviewResponse{
			PreviewId: "pv_1", Origin: "https://pv-1.apps.example.com",
			LaunchUrl: "https://pv-1.apps.example.com/.well-known/workfort/preview-launch/#example-ticket",
			ExpiresAt: ts,
		}, `{"preview_id":"pv_1","origin":"https://pv-1.apps.example.com","launch_url":"https://pv-1.apps.example.com/.well-known/workfort/preview-launch/#example-ticket","expires_at":` + at + `}`},
		{"redeem request", &pylonv1.RedeemPreviewTicketRequest{Ticket: "example-ticket"}, `{"ticket":"example-ticket"}`},
		{"redeem response", &pylonv1.RedeemPreviewTicketResponse{PreviewId: "pv_1", ExpiresAt: ts},
			`{"preview_id":"pv_1","expires_at":` + at + `}`},
		{"origin pattern under app_domain", &pylonv1.ServiceList{PreviewOriginPattern: "https://*.apps.example.com"},
			`{"preview_origin_pattern":"https://*.apps.example.com"}`},
		{"origin pattern on localhost", &pylonv1.ServiceList{PreviewOriginPattern: "http://*.localhost:8080"},
			`{"preview_origin_pattern":"http://*.localhost:8080"}`},
		{"no origin pattern", &pylonv1.ServiceList{}, `{}`},
	} {
		t.Run(c.name, func(t *testing.T) {
			raw, err := wire.Marshal(c.msg)
			if err != nil {
				t.Fatal(err)
			}
			if string(raw) != c.want {
				t.Errorf("got %s\nwant %s", raw, c.want)
			}
			got := c.msg.ProtoReflect().New().Interface()
			if err := wire.Unmarshal([]byte(c.want), got); err != nil || !proto.Equal(got, c.msg) {
				t.Errorf("err %v, got %v, want %v", err, got, c.msg)
			}
		})
	}
}

// Only launch_url and ticket are secrets, and both are marked as one.
func TestPreviewSecretsAreRedacted(t *testing.T) {
	want := map[string]bool{
		"workfort.pylon.v1.CreatePreviewResponse.launch_url":  true,
		"workfort.pylon.v1.RedeemPreviewTicketRequest.ticket": true,
	}
	found := 0
	msgs := pylonv1.File_workfort_pylon_v1_preview_proto.Messages()
	for i := range msgs.Len() {
		fields := msgs.Get(i).Fields()
		for j := range fields.Len() {
			f := fields.Get(j)
			opts, _ := f.Options().(*descriptorpb.FieldOptions)
			if got := opts.GetDebugRedact(); got != want[string(f.FullName())] {
				t.Errorf("%s: debug_redact is %v, want %v", f.FullName(), got, !got)
			}
			if want[string(f.FullName())] {
				found++
			}
		}
	}
	if found != len(want) {
		t.Errorf("found %d secret fields, want %d", found, len(want))
	}
}

// A viewer names only the preview_ref, never what it points at.
func TestCreatePreviewRequestHasNoTarget(t *testing.T) {
	fields := (&pylonv1.CreatePreviewRequest{}).ProtoReflect().Descriptor().Fields()
	if fields.Len() != 2 || fields.ByName("preview_ref") == nil || fields.ByName("parent_origin") == nil {
		t.Errorf("fields are %v, want only preview_ref and parent_origin", fields)
	}
}
