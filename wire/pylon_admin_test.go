package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

// pylonAdminSamples are the bodies of Pylon's admin API, its health and the
// fort theme.
func pylonAdminSamples() map[string]proto.Message {
	at := timestamppb.New(firedAt)
	record := &pylonv1.ServiceRecord{
		Id: "svc_4c1d", Name: "wiki", Url: "https://wiki.example.com", ProbeUrl: "http://10.0.0.5:8080",
		HealthPath: "/healthz", Label: "Wiki", Route: "/wiki", Display: "nav", CommandsPath: "/v1/commands",
		CreatedAt: at, UpdatedAt: at,
	}
	grant := &pylonv1.PolicyGrant{
		Id: "grt_4c1d", PrincipalType: "group", Principal: "operators", Role: "operator", CreatedAt: at,
	}
	member := &pylonv1.PolicyGroupMember{
		Group: "operators", PrincipalType: "mtls", Principal: "ci", CreatedAt: at,
	}
	endpoint := &pylonv1.AdminEndpoint{
		Id: "ep_db", ProjectId: "prj_1", Url: "tcp://10.0.0.5:5432", CreatedAt: at,
	}
	return map[string]proto.Message{
		"pylon/v1/service_spec.json": &pylonv1.ServiceSpec{
			Name: "wiki", Url: "https://wiki.example.com", ProbeUrl: "http://10.0.0.5:8080",
			HealthPath: "/healthz", Label: "Wiki", Route: "/wiki", Display: "nav", CommandsPath: "/v1/commands",
		},
		"pylon/v1/service_spec_minimal.json": &pylonv1.ServiceSpec{Url: "https://wiki.example.com"},
		"pylon/v1/service_record.json":       record,
		"pylon/v1/list_service_records_response.json": &pylonv1.ListServiceRecordsResponse{
			Services: []*pylonv1.ServiceRecord{
				record,
				{Id: "svc_5e2f", Url: "https://chat.example.com", CreatedAt: at, UpdatedAt: at},
			},
		},
		"pylon/v1/probe_service_request.json": &pylonv1.ProbeServiceRequest{
			Url: "https://wiki.example.com", ProbeUrl: "http://10.0.0.5:8080", HealthPath: "/healthz",
		},
		"pylon/v1/probe_service_response.json": &pylonv1.ProbeServiceResponse{
			ProbeUrl: "https://wiki.example.com/ui/health", Connected: true, Ui: true, StatusCode: proto.Uint32(200),
			Manifest: &commonv1.ServiceManifest{
				Name: "wiki", Label: "Wiki", Route: "/wiki", Display: "nav", WsPaths: []string{"/ws"},
				Version: proto.String("v1.2.3"),
			},
		},
		"pylon/v1/probe_service_response_failed.json": &pylonv1.ProbeServiceResponse{
			ProbeUrl: "https://wiki.example.com/ui/health", Error: proto.String("connection refused"),
		},
		"pylon/v1/list_policy_grants_response.json": &pylonv1.ListPolicyGrantsResponse{
			Grants:          []*pylonv1.PolicyGrant{grant},
			BootstrapAdmins: []*pylonv1.PolicyPrincipal{{PrincipalType: "user", Principal: "alice"}},
		},
		"pylon/v1/create_policy_grant_request.json": &pylonv1.CreatePolicyGrantRequest{
			PrincipalType: "group", Principal: "operators", Role: "operator",
		},
		"pylon/v1/policy_grant.json": grant,
		"pylon/v1/list_policy_group_members_response.json": &pylonv1.ListPolicyGroupMembersResponse{
			Members: []*pylonv1.PolicyGroupMember{member},
		},
		"pylon/v1/add_policy_group_member_request.json": &pylonv1.AddPolicyGroupMemberRequest{
			PrincipalType: "mtls", Principal: "ci",
		},
		"pylon/v1/policy_group_member.json": member,
		"pylon/v1/create_admin_endpoint_request.json": &pylonv1.AdminEndpoint{
			Id: "ep_db", ProjectId: "prj_1", Url: "tcp://10.0.0.5:5432",
		},
		"pylon/v1/admin_endpoint.json": endpoint,
		"pylon/v1/list_admin_endpoints_response.json": &pylonv1.ListAdminEndpointsResponse{
			Endpoints: []*pylonv1.AdminEndpoint{endpoint},
		},
		"pylon/v1/admin_error.json": &pylonv1.AdminError{Error: "forbidden"},
		"pylon/v1/admin_error_sign_in.json": &pylonv1.AdminError{
			Error: "authentication required", DiscoveryUrl: "/api/discovery",
		},
		"pylon/v1/pylon_health.json": &pylonv1.PylonHealth{
			Status: "degraded", Version: proto.String("v1.2.3"),
			Checks: []*pylonv1.PylonHealthCheck{
				{Name: "database", Severity: "ok"},
				{Name: "prober", Severity: "warning", Message: proto.String("no poll completed for 2m0s (interval 10s)")},
			},
			Services: &pylonv1.PylonServiceCounts{Total: 5, Connected: 4},
		},
		"pylon/v1/pylon_health_minimal.json": &pylonv1.PylonHealth{
			Status: "healthy", Checks: []*pylonv1.PylonHealthCheck{{Name: "database", Severity: "ok"}},
		},
		"common/v1/theme_payload.json": &commonv1.ThemePayload{
			Theme: proto.String("void"), Skin: proto.String("dusk"),
			Knobs: &structpb.Struct{Fields: map[string]*structpb.Value{"accent-hue": structpb.NewNumberValue(250)}},
		},
	}
}

func TestPylonAdminRoundTrip(t *testing.T) {
	for name, want := range pylonAdminSamples() {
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

// Bodies as Pylon's hand-written structs write them: empty fields are there,
// and a list that was never set is null.
func TestPylonAdminReadsTodaysBodies(t *testing.T) {
	const at = `"2026-12-24T04:00:00.123456789Z"`
	for _, c := range []struct {
		today string
		msg   proto.Message
		want  string
	}{
		{`{"services":[]}`, &pylonv1.ListServiceRecordsResponse{}, `{}`},
		{`{"id":"svc_1","name":"","url":"http://a","probe_url":"","health_path":"","label":"","route":"","display":"","created_at":` + at + `,"updated_at":` + at + `}`,
			&pylonv1.ServiceRecord{}, `{"id":"svc_1","url":"http://a","created_at":` + at + `,"updated_at":` + at + `}`},
		{`{"probe_url":"http://a/ui/health","connected":false,"ui":false,"status_code":404,"error":"unexpected"}`,
			&pylonv1.ProbeServiceResponse{}, `{"probe_url":"http://a/ui/health","status_code":404,"error":"unexpected"}`},
		{`{"probe_url":"http://a/ui/health","connected":true,"ui":true,"status_code":200,"manifest":{"name":"a","label":"A","route":"/a","setup_mode":false,"admin_only":false,"display":"","ws_paths":null}}`,
			&pylonv1.ProbeServiceResponse{}, `{"probe_url":"http://a/ui/health","connected":true,"ui":true,"status_code":200,"manifest":{"name":"a","label":"A","route":"/a"}}`},
		{`{"grants":[],"bootstrap_admins":[]}`, &pylonv1.ListPolicyGrantsResponse{}, `{}`},
		{`{"members":[]}`, &pylonv1.ListPolicyGroupMembersResponse{}, `{}`},
		{`{"endpoints":[]}`, &pylonv1.ListAdminEndpointsResponse{}, `{}`},
		{`{"error":"forbidden"}`, &pylonv1.AdminError{}, `{"error":"forbidden"}`},
		{`{"discovery_url":"/api/discovery","error":"authentication required"}`,
			&pylonv1.AdminError{}, `{"error":"authentication required","discovery_url":"/api/discovery"}`},
		{`{"status":"healthy","checks":[],"services":{"total":0,"connected":0}}`,
			&pylonv1.PylonHealth{}, `{"status":"healthy","services":{}}`},
	} {
		decodeReencode(t, c.today, c.msg, c.want)
	}
}

// The differences between ThemePayload and the themes Pylon accepts, as the
// comment on ThemePayload lists them.
func TestThemePayloadDiffersFromStoredThemes(t *testing.T) {
	for _, refused := range []string{
		`{"theme":1}`, `{"skin":{}}`, `{"knobs":[]}`, `{"knobs":"x"}`,
		`{"knobs":{"n":1e999}}`, `{"theme":"a","theme":"b"}`, "{\"theme\":\"\xff\"}",
	} {
		if err := wire.Unmarshal([]byte(refused), &commonv1.ThemePayload{}); err == nil {
			t.Errorf("%q was accepted", refused)
		}
	}
	decodeReencode(t, `{"theme":"void","skin":null,"palette":"x","knobs":{"a":null}}`,
		&commonv1.ThemePayload{}, `{"theme":"void","knobs":{"a":null}}`)
	decodeReencode(t, `{"knobs":{"n":9007199254740993}}`,
		&commonv1.ThemePayload{}, `{"knobs":{"n":9007199254740992}}`)
}
