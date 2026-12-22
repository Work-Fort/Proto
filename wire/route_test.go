package wire_test

import (
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
)

// routeSamples are Pylon route bodies for four kinds of route: a plain HTTP
// service, a static site, a TCP service and a UDP service. The service routes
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
		},
		Upstream: &pylonv1.Upstream{Kind: &pylonv1.Upstream_StaticBundle{StaticBundle: &pylonv1.StaticBundle{
			AppId: "app_handbook", Digest: webBundleDigest, IndexPath: "index.html",
		}}},
		Access: &pylonv1.Access{
			Mode: pylonv1.RouteAccessMode_ROUTE_ACCESS_MODE_OPEN, PolicyRef: "pol_docs_public_read",
		},
		Status:    active,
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
	httpStored := proto.Clone(httpService).(*pylonv1.Route)
	httpStored.Id = "rte_wiki"
	httpStored.Status = active
	httpStored.Revision = 1
	httpStored.CreatedAt = created
	httpStored.UpdatedAt = created

	return map[string]proto.Message{
		"pylon/v1/create_route_request_http_service.json":  &pylonv1.CreateRouteRequest{Route: httpService},
		"pylon/v1/create_route_response_http_service.json": &pylonv1.CreateRouteResponse{Route: httpStored},
		"pylon/v1/get_route_response_static_site.json":     &pylonv1.GetRouteResponse{Route: staticSite},
		"pylon/v1/get_route_response_tcp_service.json":     &pylonv1.GetRouteResponse{Route: tcpService},
		"pylon/v1/get_route_response_udp_service.json":     &pylonv1.GetRouteResponse{Route: udpService},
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
	}
}
