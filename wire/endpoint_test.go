package wire_test

import (
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

// endpointSamples are Pylon endpoint registry bodies for two independent
// sources (a VM reported by Nexus and a service an operator registered), a
// route only admins may use and a service list with a project's service.
func endpointSamples() map[string]proto.Message {
	created := timestamppb.New(firedAt)
	updated := timestamppb.New(firedAt.Add(time.Minute))

	nexusNew := &pylonv1.EndpointEntry{
		Source:    "nexus",
		SourceRef: "vm_7f3a",
		Name:      "admin",
		ProjectId: "prj_wiki",
		Protocol:  pylonv1.RouteProtocol_ROUTE_PROTOCOL_HTTP,
		Address:   &pylonv1.EndpointAddress{Host: "10.0.0.21", Port: 30080},
		Roles:     []string{"ui", "admin"},
		State:     pylonv1.EndpointState_ENDPOINT_STATE_AVAILABLE,
	}
	nexusStored := proto.Clone(nexusNew).(*pylonv1.EndpointEntry)
	nexusStored.EndpointId = "ep_wiki_admin"
	nexusStored.Revision = 1
	nexusStored.CreatedAt = created
	nexusStored.UpdatedAt = created

	// Same VM stopped: the ID stays and the address goes.
	nexusStopped := proto.Clone(nexusStored).(*pylonv1.EndpointEntry)
	nexusStopped.Address = nil
	nexusStopped.State = pylonv1.EndpointState_ENDPOINT_STATE_STOPPED

	nexusDisabled := proto.Clone(nexusStored).(*pylonv1.EndpointEntry)
	nexusDisabled.Disabled = true
	nexusDisabled.Revision = 2
	nexusDisabled.UpdatedAt = updated

	operator := &pylonv1.EndpointEntry{
		EndpointId: "ep_dns",
		Source:     "operator",
		SourceRef:  "lab-rack-1",
		Name:       "dns",
		ProjectId:  "prj_net",
		Protocol:   pylonv1.RouteProtocol_ROUTE_PROTOCOL_UDP,
		Address:    &pylonv1.EndpointAddress{Host: "fd00::53", Port: 53},
		State:      pylonv1.EndpointState_ENDPOINT_STATE_AVAILABLE,
		Revision:   4,
		CreatedAt:  created,
		UpdatedAt:  updated,
	}

	adminRoute := &pylonv1.Route{
		ProjectId:   "prj_wiki",
		DisplayName: "Wiki admin",
		Listener: &pylonv1.Listener{
			Bind:     &pylonv1.ListenerBind{Scope: pylonv1.BindScope_BIND_SCOPE_PRIVATE},
			Protocol: pylonv1.RouteProtocol_ROUTE_PROTOCOL_HTTPS,
			Match:    &pylonv1.ListenerMatch{Host: "admin.wiki.hosted.example"},

			Certificate: &pylonv1.ListenerCertificate{Source: "internal"},
		},
		Upstream: &pylonv1.Upstream{Kind: &pylonv1.Upstream_ServiceEndpoint{ServiceEndpoint: &pylonv1.ServiceEndpoint{
			EndpointId: "ep_wiki_admin", Protocol: pylonv1.RouteProtocol_ROUTE_PROTOCOL_HTTP,
		}}},
		Access: &pylonv1.Access{
			Mode:           pylonv1.RouteAccessMode_ROUTE_ACCESS_MODE_AUTHENTICATED,
			RequiredRoleId: proto.String("role_wiki_admins"),
		},
	}

	return map[string]proto.Message{
		"pylon/v1/create_endpoint_request_nexus.json":  &pylonv1.CreateEndpointRequest{Endpoint: nexusNew},
		"pylon/v1/create_endpoint_response_nexus.json": &pylonv1.CreateEndpointResponse{Endpoint: nexusStored},
		"pylon/v1/get_endpoint_response_operator.json": &pylonv1.GetEndpointResponse{Endpoint: operator},
		"pylon/v1/list_endpoints_response.json": &pylonv1.ListEndpointsResponse{
			Endpoints: []*pylonv1.EndpointEntry{nexusStored, operator}, NextPageToken: "p2",
		},
		"pylon/v1/update_endpoint_request_stopped.json": &pylonv1.UpdateEndpointRequest{
			EndpointId: "ep_wiki_admin", Endpoint: nexusStopped, BaseRevision: 1,
		},
		"pylon/v1/set_endpoint_disabled_request.json": &pylonv1.SetEndpointDisabledRequest{
			EndpointId: "ep_wiki_admin", Disabled: proto.Bool(true),
		},
		"pylon/v1/set_endpoint_disabled_response.json": &pylonv1.SetEndpointDisabledResponse{Endpoint: nexusDisabled},
		"pylon/v1/endpoint_error_forbidden.json": &pylonv1.EndpointError{
			Code: "forbidden", Message: "Only the source nexus may change this endpoint; operators may only disable it.",
		},
		"pylon/v1/create_route_request_role.json": &pylonv1.CreateRouteRequest{Route: adminRoute},
		"pylon/v1/service_list_project.json": &pylonv1.ServiceList{Services: []*pylonv1.ServiceEntry{
			{Name: "flow", Label: "Flow", Route: "/flow", BaseUrl: "http://flow:8080", Ui: true, Connected: true},
			{Name: "wiki", Label: "Team wiki", Route: "/wiki", BaseUrl: "http://wiki:8080", Ui: true, Connected: true,
				ProjectId: proto.String("prj_wiki")},
		}},
		"pylon/v1/service_list_route.json": &pylonv1.ServiceList{Services: []*pylonv1.ServiceEntry{
			{Name: "wiki", Label: "Team wiki", Route: "/wiki", BaseUrl: "http://wiki:8080", Ui: true, Connected: true,
				ProjectId: proto.String("prj_wiki"), RouteId: proto.String("rte_7f3a")},
			{Name: "board", Label: "Team board", Route: "/board", BaseUrl: "http://board:8080", Ui: true, Connected: true,
				ProjectId: proto.String("prj_wiki")},
		}},
	}
}

// Two unrelated sources use the same entry type, and a source this package has
// never heard of passes too.
func TestEndpointRegistryIsSourceNeutral(t *testing.T) {
	list := roundTrip(t, endpointSamples()["pylon/v1/list_endpoints_response.json"]).(*pylonv1.ListEndpointsResponse)
	var sources []string
	for _, e := range list.GetEndpoints() {
		sources = append(sources, e.GetSource())
	}
	if got := strings.Join(sources, ","); got != "nexus,operator" {
		t.Errorf("sources = %s", got)
	}
	other := roundTrip(t, &pylonv1.EndpointEntry{
		Source: "some-scheduler", SourceRef: "unit/42", Name: "api", Roles: []string{"anything-goes"},
	}).(*pylonv1.EndpointEntry)
	if other.GetSource() != "some-scheduler" || other.GetRoles()[0] != "anything-goes" {
		t.Errorf("entry = %v", other)
	}
}

// Unset and false (or empty) must stay distinct where the contract refuses
// one of them.
func TestEndpointAndAccessPresence(t *testing.T) {
	raw, err := wire.Marshal(&pylonv1.SetEndpointDisabledRequest{EndpointId: "ep_1", Disabled: proto.Bool(false)})
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"endpoint_id":"ep_1","disabled":false}`; string(raw) != want {
		t.Errorf("got %s, want %s", raw, want)
	}
	var missing pylonv1.SetEndpointDisabledRequest
	if err := wire.Unmarshal([]byte(`{"endpoint_id":"ep_1"}`), &missing); err != nil {
		t.Fatal(err)
	}
	if missing.Disabled != nil {
		t.Error("missing disabled read as set")
	}
	var access pylonv1.Access
	if err := wire.Unmarshal([]byte(`{"mode":"ROUTE_ACCESS_MODE_AUTHENTICATED","required_role_id":""}`), &access); err != nil {
		t.Fatal(err)
	}
	if access.RequiredRoleId == nil {
		t.Error("empty required_role_id read as no condition")
	}
	var entry pylonv1.ServiceEntry
	if err := wire.Unmarshal([]byte(`{"name":"flow"}`), &entry); err != nil {
		t.Fatal(err)
	}
	if entry.ProjectId != nil {
		t.Error("fort-wide service has a project_id")
	}
	if entry.RouteId != nil {
		t.Error("missing route_id read as set")
	}
}
