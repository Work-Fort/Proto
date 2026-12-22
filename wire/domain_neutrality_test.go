package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

// roundTrip encodes m with the wire helpers and decodes it into a fresh
// message of the same type.
func roundTrip(t *testing.T, m proto.Message) proto.Message {
	t.Helper()
	raw, err := wire.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	out := m.ProtoReflect().New().Interface()
	if err := wire.Unmarshal(raw, out); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(m, out) {
		t.Fatalf("round trip changed %T: %s", m, raw)
	}
	return out
}

// A sink that isn't for the web (a container registry) travels through the
// Nexus job contract and the Flow gate unchanged, with no legacy web bundle
// field set (README "Domain neutrality").
func TestNonWebSinkPassesNexusAndFlowContracts(t *testing.T) {
	digest := sha256Hex("sample image manifest")
	sink := roundTrip(t, &nexusv1.JobOutputSink{
		Type:        "container-registry",
		OutputNames: []string{"image"},
		Target:      "registry_main/sample",
	}).(*nexusv1.JobOutputSink)
	finished := roundTrip(t, &nexusv1.JobFinished{
		JobId: "job_42", Owner: "flow", State: "done",
		SinkReceipt: &nexusv1.OutputSinkReceipt{Type: sink.GetType(), Ref: "sha256:" + digest, Digest: digest},
	}).(*nexusv1.JobFinished)
	gate := roundTrip(t, &flowv1.ItemGate{
		CanApprove: true,
		Subject: &flowv1.ApprovalSubject{
			Kind:   "container-image-deploy",
			Ref:    finished.GetSinkReceipt().GetRef(),
			Digest: sha256Hex("deploy " + finished.GetSinkReceipt().GetRef()),
			Details: []*flowv1.ApprovalSubjectDetail{
				{Key: "destination", Label: "Destination", Value: sink.GetTarget()},
			},
		},
	}).(*flowv1.ItemGate)

	sr := sink.ProtoReflect()
	for _, legacy := range []protoreflect.Name{"project_id", "game_id"} {
		if sr.Has(sr.Descriptor().Fields().ByName(legacy)) {
			t.Errorf("JobOutputSink.%s set", legacy)
		}
	}
	fr := finished.ProtoReflect()
	if fr.Has(fr.Descriptor().Fields().ByName("bundle_receipt")) {
		t.Error("JobFinished.bundle_receipt set")
	}
	if gate.GetSubject().GetRef() != "sha256:"+digest {
		t.Errorf("gate subject ref = %q", gate.GetSubject().GetRef())
	}
}

// A plain HTTP service route needs no bundle, build, ticket or catalog.
func TestPlainHTTPServiceRoutePassesRouteContract(t *testing.T) {
	req := routeSamples()["pylon/v1/create_route_request_http_service.json"].(*pylonv1.CreateRouteRequest)
	got := roundTrip(t, req).(*pylonv1.CreateRouteRequest).GetRoute()
	if got.GetListener().GetProtocol() != pylonv1.RouteProtocol_ROUTE_PROTOCOL_HTTP {
		t.Errorf("protocol = %v", got.GetListener().GetProtocol())
	}
	if got.GetUpstream().GetStaticBundle() != nil || got.GetUpstream().GetServiceEndpoint().GetEndpointId() == "" {
		t.Errorf("upstream = %v, want a service endpoint and no bundle", got.GetUpstream())
	}
}
