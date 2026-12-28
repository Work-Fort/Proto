import { create, fromBinary, fromJsonString, toBinary, toJson, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  AccessSchema,
  BindScope,
  CreateRouteRequestSchema,
  GetRouteResponseSchema,
  ListRoutesResponseSchema,
  RouteAccessMode,
  RouteErrorSchema,
  RouteProtocol,
  RouteSchema,
  RouteState,
  ServiceEndpointSchema,
  TlsMode,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/${name}`, import.meta.url), "utf8");
const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, sample(name));

describe("pylon route contract (public entry)", () => {
  it("exports RouteSchema from the package index", () => {
    expect(RouteSchema.typeName).toBe("workfort.pylon.v1.Route");
  });

  it("reads a plain HTTP service route with a registered endpoint", () => {
    const req = read(CreateRouteRequestSchema, "pylon/v1/create_route_request_http_service.json");
    const route = req.route!;
    expect(route.listener?.protocol).toBe(RouteProtocol.HTTP);
    expect(route.listener?.bind?.scope).toBe(BindScope.PRIVATE);
    expect(route.listener?.match?.host).toBe("wiki.apps.example");
    expect(route.upstream?.kind.case).toBe("serviceEndpoint");
    if (route.upstream?.kind.case === "serviceEndpoint") {
      expect(route.upstream.kind.value.endpointId).toBe("ep_wiki");
    }
    expect(route.access?.mode).toBe(RouteAccessMode.AUTHENTICATED);
  });

  it("reads a static site by app_id and digest", () => {
    const route = read(GetRouteResponseSchema, "pylon/v1/get_route_response_static_site.json").route!;
    expect(route.listener?.tlsMode).toBe(TlsMode.TERMINATE);
    expect(route.upstream?.kind.case).toBe("staticBundle");
    if (route.upstream?.kind.case === "staticBundle") {
      expect(route.upstream.kind.value.appId).toBe("app_handbook");
      expect(route.upstream.kind.value.digest).toMatch(/^[0-9a-f]{64}$/);
    }
  });

  it("reads public and internal certificates and their status", () => {
    const site = read(GetRouteResponseSchema, "pylon/v1/get_route_response_static_site.json").route!;
    expect(site.listener?.certificate?.source).toBe("public");
    expect(site.status?.certificate?.source).toBe("public");
    expect(site.status?.certificate?.notAfter).toBeDefined();
    expect(site.status?.certificate?.lastError).toBe("");

    const admin = read(CreateRouteRequestSchema, "pylon/v1/create_route_request_role.json").route!;
    expect(admin.listener?.certificate?.source).toBe("internal");

    const denied = read(GetRouteResponseSchema, "pylon/v1/get_route_response_certificate_denied.json").route!;
    expect(denied.status?.state).toBe(RouteState.FAILED);
    expect(denied.status?.certificate?.notAfter).toBeUndefined();
    expect(denied.status?.certificate?.lastError).not.toBe("");
  });

  it("reads a refused host name", () => {
    const err = read(RouteErrorSchema, "pylon/v1/route_error_name_not_allowed.json");
    expect(err.code).toBe("name_not_allowed");
    expect(err.field).toBe("route.listener.match.host");
  });

  it("gives raw socket routes network policy access and no match", () => {
    for (const name of [
      "pylon/v1/get_route_response_tcp_service.json",
      "pylon/v1/get_route_response_udp_service.json",
    ]) {
      const route = read(GetRouteResponseSchema, name).route!;
      expect(route.listener?.match).toBeUndefined();
      expect(route.upstream?.kind.case).toBe("serviceEndpoint");
      expect(route.access?.mode).toBe(RouteAccessMode.NETWORK_POLICY);
      expect(route.access?.policyRef).not.toBe("");
    }
  });

  it("reads a route that forwards Authorization and keeps its host", () => {
    const req = read(CreateRouteRequestSchema, "pylon/v1/create_route_request_app_auth.json").route!;
    const stored = read(GetRouteResponseSchema, "pylon/v1/get_route_response_app_auth.json").route!;
    for (const route of [req, stored, fromBinary(RouteSchema, toBinary(RouteSchema, stored))]) {
      expect(route.listener?.protocol).toBe(RouteProtocol.HTTPS);
      expect(route.access?.mode).toBe(RouteAccessMode.OPEN);
      expect(route.access?.forwardAuthorization).toBe(true);
      expect(route.upstream?.kind).toMatchObject({ case: "serviceEndpoint", value: { preserveHost: true } });
    }
    expect(toJson(GetRouteResponseSchema, read(GetRouteResponseSchema, "pylon/v1/get_route_response_app_auth.json"), {
      useProtoFieldName: true,
    })).toEqual(JSON.parse(sample("pylon/v1/get_route_response_app_auth.json")));

    const err = read(RouteErrorSchema, "pylon/v1/route_error_forward_authorization.json");
    expect(err.code).toBe("invalid_route");
    expect(err.field).toBe("route.access.forward_authorization");
  });

  it("forwards no Authorization and keeps no host by default", () => {
    const route = read(CreateRouteRequestSchema, "pylon/v1/create_route_request_http_service.json").route!;
    expect(route.access?.forwardAuthorization).toBe(false);
    expect(route.upstream?.kind).toMatchObject({ case: "serviceEndpoint", value: { preserveHost: false } });

    const access = create(AccessSchema, { forwardAuthorization: false });
    const endpoint = create(ServiceEndpointSchema, { preserveHost: false });
    expect(toJson(AccessSchema, access)).toEqual({});
    expect(toJson(ServiceEndpointSchema, endpoint)).toEqual({});
    expect(toBinary(AccessSchema, access)).toHaveLength(0);
    expect(toBinary(ServiceEndpointSchema, endpoint)).toHaveLength(0);
  });

  it("lists all four routes", () => {
    expect(read(ListRoutesResponseSchema, "pylon/v1/list_routes_response.json").routes).toHaveLength(4);
  });

  it("reads a listener conflict", () => {
    expect(read(RouteErrorSchema, "pylon/v1/route_error_listener_conflict.json").code).toBe("listener_conflict");
  });
});
