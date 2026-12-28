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

// routeSamples are Pylon route bodies for seven kinds of route: a plain HTTP
// service, a static site with a public certificate, a TCP service, a UDP
// service, a TLS service whose certificate was denied, an HTTPS app that
// signs its callers in itself and a service whose own certificate Pylon checks
// against its internal CA. The service routes
// need no bundle, build, ticket or catalog, and name a registered endpoint
// instead of an address.
func routeSamples() map[string]proto.Message {
	created := timestamppb.New(firedAt)
	updated := timestamppb.New(firedAt.Add(time.Minute))
	authenticated := &pylonv1.Access{Mode: pylonv1.RouteAccessMode_ROUTE_ACCESS_MODE_AUTHENTICATED}
	active := &pylonv1.RouteStatus{State: pylonv1.RouteState_ROUTE_STATE_ACTIVE}
	privateBind := &pylonv1.ListenerBind{Scope: pylonv1.BindScope_BIND_SCOPE_PRIVATE, Address: "10.0.0.5"}

	httpService := &pylonv1.Route{
		ProjectId:   "prj_wiki",
		DisplayName: "Team wiki",
		Listener: &pylonv1.Listener{
			Bind:     &pylonv1.ListenerBind{Scope: pylonv1.BindScope_BIND_SCOPE_PRIVATE},
			Protocol: pylonv1.RouteProtocol_ROUTE_PROTOCOL_HTTP,
			Match:    &pylonv1.ListenerMatch{Host: "wiki.apps.example", PathPrefix: "/"},
		},
		Upstream: &pylonv1.Upstream{Kind: &pylonv1.Upstream_ServiceEndpoint{ServiceEndpoint: &pylonv1.ServiceEndpoint{
			EndpointId: "ep_wiki", Protocol: pylonv1.RouteProtocol_ROUTE_PROTOCOL_HTTP,
		}}},
		Access: authenticated,
	}
	staticSite := &pylonv1.Route{
		Id:          "rte_docs",
		ProjectId:   "prj_docs",
		DisplayName: "Handbook",
		Listener: &pylonv1.Listener{
			Bind:     &pylonv1.ListenerBind{Scope: pylonv1.BindScope_BIND_SCOPE_PRIVATE},
			Protocol: pylonv1.RouteProtocol_ROUTE_PROTOCOL_HTTPS,
			Match:    &pylonv1.ListenerMatch{Host: "docs.apps.example", PathPrefix: "/handbook/"},
			TlsMode:  pylonv1.TlsMode_TLS_MODE_TERMINATE,

			Certificate: &pylonv1.ListenerCertificate{Source: "public"},
		},
		Upstream: &pylonv1.Upstream{Kind: &pylonv1.Upstream_StaticBundle{StaticBundle: &pylonv1.StaticBundle{
			AppId: "app_handbook", Digest: webBundleDigest, IndexPath: "index.html",
		}}},
		Access: &pylonv1.Access{
			Mode: pylonv1.RouteAccessMode_ROUTE_ACCESS_MODE_OPEN, PolicyRef: "pol_docs_public_read",
		},
		Status: &pylonv1.RouteStatus{
			State: pylonv1.RouteState_ROUTE_STATE_ACTIVE,
			Certificate: &pylonv1.CertificateStatus{
				NotAfter: timestamppb.New(firedAt.Add(90 * 24 * time.Hour)), Source: "public",
			},
		},
		Revision:  3,
		CreatedAt: created,
		UpdatedAt: updated,
	}
	tcpService := &pylonv1.Route{
		Id:          "rte_pg",
		ProjectId:   "prj_data",
		DisplayName: "Postgres",
		Listener: &pylonv1.Listener{
			Bind: privateBind, Protocol: pylonv1.RouteProtocol_ROUTE_PROTOCOL_TCP, Port: 15432,
		},
		Upstream: &pylonv1.Upstream{Kind: &pylonv1.Upstream_ServiceEndpoint{ServiceEndpoint: &pylonv1.ServiceEndpoint{
			EndpointId: "ep_pg", Protocol: pylonv1.RouteProtocol_ROUTE_PROTOCOL_TCP,
		}}},
		Access: &pylonv1.Access{
			Mode: pylonv1.RouteAccessMode_ROUTE_ACCESS_MODE_NETWORK_POLICY, PolicyRef: "pol_data_clients",
		},
		Status:    active,
		Revision:  1,
		CreatedAt: created,
		UpdatedAt: created,
	}
	udpService := &pylonv1.Route{
		Id:          "rte_dns",
		ProjectId:   "prj_net",
		DisplayName: "Lab DNS",
		Listener: &pylonv1.Listener{
			Bind: privateBind, Protocol: pylonv1.RouteProtocol_ROUTE_PROTOCOL_UDP, Port: 5353,
		},
		Upstream: &pylonv1.Upstream{Kind: &pylonv1.Upstream_ServiceEndpoint{ServiceEndpoint: &pylonv1.ServiceEndpoint{
			EndpointId: "ep_dns",
		}}},
		Access: &pylonv1.Access{
			Mode: pylonv1.RouteAccessMode_ROUTE_ACCESS_MODE_NETWORK_POLICY, PolicyRef: "pol_lab_networks",
		},
		Status:    &pylonv1.RouteStatus{State: pylonv1.RouteState_ROUTE_STATE_PENDING, Message: "Waiting for a free UDP port."},
		Revision:  1,
		CreatedAt: created,
		UpdatedAt: created,
	}
	tlsDenied := &pylonv1.Route{
		Id:          "rte_mq",
		ProjectId:   "prj_data",
		DisplayName: "Message queue",
		Listener: &pylonv1.Listener{
			Bind: privateBind, Protocol: pylonv1.RouteProtocol_ROUTE_PROTOCOL_TLS, Port: 7443,
			Match:       &pylonv1.ListenerMatch{Host: "mq.data.hosted.example"},
			TlsMode:     pylonv1.TlsMode_TLS_MODE_TERMINATE,
			Certificate: &pylonv1.ListenerCertificate{Source: "internal"},
		},
		Upstream: &pylonv1.Upstream{Kind: &pylonv1.Upstream_ServiceEndpoint{ServiceEndpoint: &pylonv1.ServiceEndpoint{
			EndpointId: "ep_mq", Protocol: pylonv1.RouteProtocol_ROUTE_PROTOCOL_TCP,
		}}},
		Access: &pylonv1.Access{
			Mode: pylonv1.RouteAccessMode_ROUTE_ACCESS_MODE_NETWORK_POLICY, PolicyRef: "pol_data_clients",
		},
		Status: &pylonv1.RouteStatus{
			State:   pylonv1.RouteState_ROUTE_STATE_FAILED,
			Message: "The internal CA refused a certificate for mq.data.hosted.example.",
			Certificate: &pylonv1.CertificateStatus{
				Source: "internal", LastError: "The CA's policy doesn't allow this name.",
			},
		},
		Revision:  1,
		CreatedAt: created,
		UpdatedAt: updated,
	}
	httpStored := proto.Clone(httpService).(*pylonv1.Route)
	httpStored.Id = "rte_wiki"
	httpStored.Status = active
	httpStored.Revision = 1
	httpStored.CreatedAt = created
	httpStored.UpdatedAt = created

	appAuth := &pylonv1.Route{
		ProjectId:   "prj_notes",
		DisplayName: "Notes",
		Listener: &pylonv1.Listener{
			Bind:        &pylonv1.ListenerBind{Scope: pylonv1.BindScope_BIND_SCOPE_PRIVATE},
			Protocol:    pylonv1.RouteProtocol_ROUTE_PROTOCOL_HTTPS,
			Match:       &pylonv1.ListenerMatch{Host: "notes.hosted.example", PathPrefix: "/"},
			TlsMode:     pylonv1.TlsMode_TLS_MODE_TERMINATE,
			Certificate: &pylonv1.ListenerCertificate{Source: "internal"},
		},
		Upstream: &pylonv1.Upstream{Kind: &pylonv1.Upstream_ServiceEndpoint{ServiceEndpoint: &pylonv1.ServiceEndpoint{
			EndpointId: "ep_notes", Protocol: pylonv1.RouteProtocol_ROUTE_PROTOCOL_HTTPS, PreserveHost: true,
		}}},
		Access: &pylonv1.Access{
			Mode: pylonv1.RouteAccessMode_ROUTE_ACCESS_MODE_OPEN, PolicyRef: "pol_notes_app_sign_in",
			ForwardAuthorization: true,
		},
	}
	appAuthStored := proto.Clone(appAuth).(*pylonv1.Route)
	appAuthStored.Id = "rte_notes"
	appAuthStored.Status = &pylonv1.RouteStatus{
		State: pylonv1.RouteState_ROUTE_STATE_ACTIVE,
		Certificate: &pylonv1.CertificateStatus{
			NotAfter: timestamppb.New(firedAt.Add(30 * 24 * time.Hour)), Source: "internal",
		},
	}
	appAuthStored.Revision = 1
	appAuthStored.CreatedAt = created
	appAuthStored.UpdatedAt = created

	internalTLS := &pylonv1.Route{
		ProjectId:   "prj_ledger",
		DisplayName: "Ledger",
		Listener: &pylonv1.Listener{
			Bind:        &pylonv1.ListenerBind{Scope: pylonv1.BindScope_BIND_SCOPE_PRIVATE},
			Protocol:    pylonv1.RouteProtocol_ROUTE_PROTOCOL_HTTPS,
			Match:       &pylonv1.ListenerMatch{Host: "ledger.hosted.example", PathPrefix: "/"},
			TlsMode:     pylonv1.TlsMode_TLS_MODE_TERMINATE,
			Certificate: &pylonv1.ListenerCertificate{Source: "internal"},
		},
		Upstream: &pylonv1.Upstream{Kind: &pylonv1.Upstream_ServiceEndpoint{ServiceEndpoint: &pylonv1.ServiceEndpoint{
			EndpointId: "ep_ledger", Protocol: pylonv1.RouteProtocol_ROUTE_PROTOCOL_HTTPS,
			TlsServerName: "ledger-7f3a.upstream.example",
			TlsCaSource:   pylonv1.UpstreamCASource_UPSTREAM_CA_SOURCE_INTERNAL,
		}}},
		Access: &pylonv1.Access{Mode: pylonv1.RouteAccessMode_ROUTE_ACCESS_MODE_AUTHENTICATED},
	}
	internalTLSStored := proto.Clone(internalTLS).(*pylonv1.Route)
	internalTLSStored.Id = "rte_ledger"
	internalTLSStored.Status = &pylonv1.RouteStatus{
		State: pylonv1.RouteState_ROUTE_STATE_ACTIVE,
		Certificate: &pylonv1.CertificateStatus{
			NotAfter: timestamppb.New(firedAt.Add(30 * 24 * time.Hour)), Source: "internal",
		},
	}
	internalTLSStored.Revision = 1
	internalTLSStored.CreatedAt = created
	internalTLSStored.UpdatedAt = created

	return map[string]proto.Message{
		"pylon/v1/create_route_request_internal_tls.json": &pylonv1.CreateRouteRequest{Route: internalTLS},
		"pylon/v1/get_route_response_internal_tls.json":   &pylonv1.GetRouteResponse{Route: internalTLSStored},
		"pylon/v1/route_error_tls_server_name_required.json": &pylonv1.RouteError{
			Code: "invalid_route", Message: "The internal CA source needs a tls_server_name.",
			Field: "route.upstream.service_endpoint.tls_server_name",
		},
		"pylon/v1/route_error_tls_server_name_plaintext.json": &pylonv1.RouteError{
			Code: "invalid_route", Message: "Pylon speaks plain http to this service, so there is no TLS name to check.",
			Field: "route.upstream.service_endpoint.tls_server_name",
		},
		"pylon/v1/route_error_tls_ca_source_forbidden.json": &pylonv1.RouteError{
			Code: "forbidden", Message: "Only an operator may set the internal CA source.",
		},
		"pylon/v1/create_route_request_app_auth.json": &pylonv1.CreateRouteRequest{Route: appAuth},
		"pylon/v1/get_route_response_app_auth.json":   &pylonv1.GetRouteResponse{Route: appAuthStored},
		"pylon/v1/route_error_forward_authorization.json": &pylonv1.RouteError{
			Code: "invalid_route", Message: "Only an open https route to a service endpoint can forward Authorization.",
			Field: "route.access.forward_authorization",
		},
		"pylon/v1/create_route_request_http_service.json":     &pylonv1.CreateRouteRequest{Route: httpService},
		"pylon/v1/create_route_response_http_service.json":    &pylonv1.CreateRouteResponse{Route: httpStored},
		"pylon/v1/get_route_response_static_site.json":        &pylonv1.GetRouteResponse{Route: staticSite},
		"pylon/v1/get_route_response_tcp_service.json":        &pylonv1.GetRouteResponse{Route: tcpService},
		"pylon/v1/get_route_response_udp_service.json":        &pylonv1.GetRouteResponse{Route: udpService},
		"pylon/v1/get_route_response_certificate_denied.json": &pylonv1.GetRouteResponse{Route: tlsDenied},
		"pylon/v1/list_routes_response.json": &pylonv1.ListRoutesResponse{
			Routes:        []*pylonv1.Route{httpStored, staticSite, tcpService, udpService},
			NextPageToken: "p2",
		},
		"pylon/v1/update_route_request_disable.json": &pylonv1.UpdateRouteRequest{
			Id: "rte_pg", Route: tcpService, BaseRevision: 1, Disabled: proto.Bool(true),
		},
		"pylon/v1/route_error_invalid_route.json": &pylonv1.RouteError{
			Code: "invalid_route", Message: "A udp listener only takes network_policy access.",
			Field: "route.access.mode",
		},
		"pylon/v1/route_error_listener_conflict.json": &pylonv1.RouteError{
			Code:    "listener_conflict",
			Message: "Route rte_pg already takes TCP port 15432 on 10.0.0.5; an https route can't share it.",
			Field:   "route.listener",
		},
		"pylon/v1/route_error_name_not_allowed.json": &pylonv1.RouteError{
			Code:    "name_not_allowed",
			Message: "Project prj_wiki may not use host names under data.hosted.example.",
			Field:   "route.listener.match.host",
		},
		"pylon/v1/route_error_name_quota_exceeded.json": &pylonv1.RouteError{
			Code:    "name_quota_exceeded",
			Message: "Project prj_wiki has used up its new public certificate names for now. Try again after 2026-12-28T09:00:00Z.",
		},
	}
}

// Every sample route has a certificate exactly where the contract requires
// one, both sources are covered, and the status never claims an expiry for a
// certificate that was denied.
func TestRouteCertificates(t *testing.T) {
	routes := map[string]*pylonv1.Route{}
	samples := routeSamples()
	for name, msg := range endpointSamples() {
		samples[name] = msg
	}
	for name, msg := range samples {
		if m, ok := msg.(interface{ GetRoute() *pylonv1.Route }); ok && m.GetRoute() != nil {
			routes[name] = m.GetRoute()
		}
	}
	sources := map[string]bool{}
	for name, route := range routes {
		l := route.GetListener()
		want := l.GetProtocol() == pylonv1.RouteProtocol_ROUTE_PROTOCOL_HTTPS ||
			l.GetProtocol() == pylonv1.RouteProtocol_ROUTE_PROTOCOL_TLS && l.GetTlsMode() != pylonv1.TlsMode_TLS_MODE_PASSTHROUGH
		if got := l.GetCertificate() != nil; got != want {
			t.Errorf("%s: certificate set = %v, want %v", name, got, want)
		}
		if want {
			sources[l.GetCertificate().GetSource()] = true
		}
	}
	if !sources["public"] || !sources["internal"] {
		t.Errorf("sources covered = %v, want public and internal", sources)
	}

	issued := roundTrip(t, routes["pylon/v1/get_route_response_static_site.json"]).(*pylonv1.Route).GetStatus().GetCertificate()
	if issued.GetSource() != "public" || issued.GetNotAfter() == nil || issued.GetLastError() != "" {
		t.Errorf("issued = %v", issued)
	}
	denied := roundTrip(t, routes["pylon/v1/get_route_response_certificate_denied.json"]).(*pylonv1.Route).GetStatus()
	if c := denied.GetCertificate(); denied.GetState() != pylonv1.RouteState_ROUTE_STATE_FAILED ||
		c.GetNotAfter() != nil || c.GetLastError() == "" {
		t.Errorf("denied = %v", denied)
	}
	// source is an open string: a value this package doesn't know survives.
	other := roundTrip(t, &pylonv1.ListenerCertificate{Source: "partner"}).(*pylonv1.ListenerCertificate)
	if other.GetSource() != "partner" {
		t.Errorf("source = %q", other.GetSource())
	}
}

// forward_authorization and preserve_host are off unless a route sets them:
// false is left out of the JSON and the binary form, and a body without them
// reads as false.
func TestRouteForwardingDefaultsOff(t *testing.T) {
	for name, msg := range routeSamples() {
		raw, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		want := strings.HasSuffix(name, "_app_auth.json")
		for _, key := range []string{`"forward_authorization":true`, `"preserve_host":true`} {
			if got := strings.Contains(string(raw), key); got != want {
				t.Errorf("%s: has %s = %v, want %v", name, key, got, want)
			}
		}
		if strings.Contains(string(raw), `"forward_authorization":false`) || strings.Contains(string(raw), `"preserve_host":false`) {
			t.Errorf("%s: writes a false field: %s", name, raw)
		}
	}

	for _, m := range []proto.Message{&pylonv1.Access{ForwardAuthorization: false}, &pylonv1.ServiceEndpoint{PreserveHost: false}} {
		if raw, err := proto.Marshal(m); err != nil || len(raw) != 0 {
			t.Errorf("%T: binary = %x, %v; want empty", m, raw, err)
		}
	}

	var access pylonv1.Access
	if err := wire.Unmarshal([]byte(`{"mode":"ROUTE_ACCESS_MODE_OPEN","policy_ref":"pol_a","forward_authorization":false}`), &access); err != nil {
		t.Fatal(err)
	}
	if access.GetForwardAuthorization() {
		t.Error("explicit false reads as true")
	}
}

// Both fields survive JSON and the binary form, each on its own, and keep the
// field numbers that readers of other versions rely on.
func TestRouteForwardingRoundTrip(t *testing.T) {
	route := routeSamples()["pylon/v1/get_route_response_app_auth.json"].(*pylonv1.GetRouteResponse).GetRoute()
	got := roundTrip(t, route).(*pylonv1.Route)
	if !got.GetAccess().GetForwardAuthorization() || !got.GetUpstream().GetServiceEndpoint().GetPreserveHost() {
		t.Errorf("JSON round trip lost a field: %v", got)
	}

	for _, tc := range []struct {
		msg  proto.Message
		want string
	}{
		{&pylonv1.Access{ForwardAuthorization: true}, "\x20\x01"},  // field 4, varint 1
		{&pylonv1.ServiceEndpoint{PreserveHost: true}, "\x18\x01"}, // field 3, varint 1
	} {
		raw, err := proto.Marshal(tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		if string(raw) != tc.want {
			t.Errorf("%T: binary = %x, want %x", tc.msg, raw, tc.want)
		}
		back := tc.msg.ProtoReflect().New().Interface()
		if err := proto.Unmarshal(raw, back); err != nil || !proto.Equal(back, tc.msg) {
			t.Errorf("%T: binary round trip = %v, %v", tc.msg, back, err)
		}
	}
}

// tls_server_name and tls_ca_source are left out of the JSON and the binary
// form unless a route sets them, and a body without them reads as unset.
func TestRouteUpstreamTLSDefaults(t *testing.T) {
	for name, msg := range routeSamples() {
		raw, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		want := strings.HasSuffix(name, "_internal_tls.json")
		for _, key := range []string{`"tls_server_name":`, `"tls_ca_source":`} {
			if got := strings.Contains(string(raw), key); got != want {
				t.Errorf("%s: has %s = %v, want %v", name, key, got, want)
			}
		}
	}

	unset := &pylonv1.ServiceEndpoint{TlsCaSource: pylonv1.UpstreamCASource_UPSTREAM_CA_SOURCE_UNSPECIFIED}
	if raw, err := proto.Marshal(unset); err != nil || len(raw) != 0 {
		t.Errorf("binary = %x, %v; want empty", raw, err)
	}

	var got pylonv1.ServiceEndpoint
	if err := wire.Unmarshal([]byte(`{"endpoint_id":"ep_a","protocol":"ROUTE_PROTOCOL_HTTPS"}`), &got); err != nil {
		t.Fatal(err)
	}
	if got.GetTlsServerName() != "" || got.GetTlsCaSource() != pylonv1.UpstreamCASource_UPSTREAM_CA_SOURCE_UNSPECIFIED {
		t.Errorf("absent fields read as %v", &got)
	}
}

// Both fields survive JSON and the binary form, each on its own, and keep the
// field and enum numbers that readers of other versions rely on.
func TestRouteUpstreamTLSRoundTrip(t *testing.T) {
	samples := routeSamples()
	asked := samples["pylon/v1/create_route_request_internal_tls.json"].(*pylonv1.CreateRouteRequest).GetRoute()
	stored := samples["pylon/v1/get_route_response_internal_tls.json"].(*pylonv1.GetRouteResponse).GetRoute()
	got := roundTrip(t, stored).(*pylonv1.Route)
	if !proto.Equal(got.GetUpstream(), asked.GetUpstream()) {
		t.Errorf("read back %v, want %v", got.GetUpstream(), asked.GetUpstream())
	}

	for _, tc := range []struct {
		msg  *pylonv1.ServiceEndpoint
		want string
	}{
		{&pylonv1.ServiceEndpoint{TlsServerName: "a.example"}, "\x22\x09a.example"},                               // field 4, 9 bytes
		{&pylonv1.ServiceEndpoint{TlsCaSource: pylonv1.UpstreamCASource_UPSTREAM_CA_SOURCE_SYSTEM}, "\x28\x01"},   // field 5, varint 1
		{&pylonv1.ServiceEndpoint{TlsCaSource: pylonv1.UpstreamCASource_UPSTREAM_CA_SOURCE_INTERNAL}, "\x28\x02"}, // field 5, varint 2
	} {
		raw, err := proto.Marshal(tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		if string(raw) != tc.want {
			t.Errorf("%v: binary = %x, want %x", tc.msg, raw, tc.want)
		}
		back := &pylonv1.ServiceEndpoint{}
		if err := proto.Unmarshal(raw, back); err != nil || !proto.Equal(back, tc.msg) {
			t.Errorf("%v: binary round trip = %v, %v", tc.msg, back, err)
		}
		roundTrip(t, tc.msg)
	}
}

// The expected upstream identity belongs to the route: an endpoint's source,
// which may change its address, must have no way to set it.
func TestUpstreamTLSIdentityIsRouteOnly(t *testing.T) {
	for _, m := range []proto.Message{&pylonv1.EndpointEntry{}, &pylonv1.EndpointAddress{}, &pylonv1.StaticBundle{}} {
		fields := m.ProtoReflect().Descriptor().Fields()
		if fields.ByName("tls_server_name") != nil || fields.ByName("tls_ca_source") != nil {
			t.Errorf("%T carries the upstream TLS identity", m)
		}
	}
}
