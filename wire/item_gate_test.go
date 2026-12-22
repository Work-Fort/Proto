package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

// itemGateSamples are workfort.flow.v1.ItemGate bodies. Two subjects of
// different kinds show that ApprovalSubject is generic: a web bundle release
// and a container image deploy.
func itemGateSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"flow/v1/item_gate_web_bundle.json": &flowv1.ItemGate{
			CanApprove: true, CanReject: true,
			Subject: &flowv1.ApprovalSubject{
				Kind:   "web-bundle-release",
				Ref:    bundleSHA,
				Digest: sha256Hex("sample web bundle release action"),
				Details: []*flowv1.ApprovalSubjectDetail{
					{Key: "destination", Label: "Destination", Value: bundleProject + " / app_antler"},
					{Key: "channel", Label: "Channel", Value: "live"},
					{Key: "artifact_digest", Label: "Bundle digest", Value: webBundleDigest},
					{Key: "expected_prior_revision", Label: "Replaces revision", Value: "0"},
				},
			},
		},
		"flow/v1/item_gate_container_image.json": &flowv1.ItemGate{
			CanReject: true,
			Subject: &flowv1.ApprovalSubject{
				Kind:   "container-image-deploy",
				Ref:    "sha256:" + sha256Hex("sample image manifest"),
				Digest: sha256Hex("sample container image deploy action"),
				Details: []*flowv1.ApprovalSubjectDetail{
					{Key: "image", Label: "Image", Value: "ghcr.io/work-fort/sample:v1.2.3"},
					{Key: "destination", Label: "Destination", Value: "cluster-a / sample"},
					{Key: "expected_prior_revision", Label: "Replaces revision", Value: "7"},
				},
			},
		},
		"flow/v1/item_gate_no_subject.json": &flowv1.ItemGate{},
	}
}

func TestItemGateGeneric(t *testing.T) {
	kinds := map[string]bool{}
	for name, msg := range itemGateSamples() {
		gate := msg.(*flowv1.ItemGate)
		s := gate.GetSubject()
		if s == nil {
			continue
		}
		kinds[s.GetKind()] = true
		if s.GetKind() == "" || s.GetRef() == "" || len(s.GetDigest()) != 64 || len(s.GetDetails()) == 0 {
			t.Errorf("%s: incomplete subject %v", name, s)
		}
	}
	if len(kinds) < 2 {
		t.Errorf("samples need subjects of at least two kinds, got %v", kinds)
	}
	raw, err := wire.Marshal(&flowv1.ItemGate{})
	if err != nil {
		t.Fatal(err)
	}
	if string(raw) != "{}" {
		t.Errorf("empty gate = %s, want {}", raw)
	}
}
