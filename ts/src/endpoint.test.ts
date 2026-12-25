import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CreateRouteRequestSchema,
  EndpointState,
  ListEndpointsResponseSchema,
  RouteAccessMode,
  RouteProtocol,
  ServiceListSchema,
  SetEndpointDisabledRequestSchema,
  UpdateEndpointRequestSchema,
} from "./index.js";

const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, readFileSync(new URL(`../../samples/pylon/v1/${name}`, import.meta.url), "utf8"));

describe("pylon endpoint registry (public entry)", () => {
  it("reads entries of two sources", () => {
    const [nexus, operator] = read(ListEndpointsResponseSchema, "list_endpoints_response.json").endpoints;
    expect([nexus.source, nexus.sourceRef, nexus.name]).toEqual(["nexus", "vm_7f3a", "admin"]);
    expect(nexus.roles).toEqual(["ui", "admin"]);
    expect(nexus.address?.port).toBe(30080);
    expect(operator.source).toBe("operator");
    expect(operator.protocol).toBe(RouteProtocol.UDP);
  });

  it("keeps the endpoint ID when the service stops", () => {
    const req = read(UpdateEndpointRequestSchema, "update_endpoint_request_stopped.json");
    expect(req.endpointId).toBe("ep_wiki_admin");
    expect(req.endpoint?.state).toBe(EndpointState.STOPPED);
    expect(req.endpoint?.address).toBeUndefined();
    expect(req.baseRevision).toBe(1n);
  });

  it("reads disable, role condition and project_id", () => {
    expect(read(SetEndpointDisabledRequestSchema, "set_endpoint_disabled_request.json").disabled).toBe(true);
    const access = read(CreateRouteRequestSchema, "create_route_request_role.json").route?.access;
    expect(access?.mode).toBe(RouteAccessMode.AUTHENTICATED);
    expect(access?.requiredRoleId).toBe("role_wiki_admins");
    const services = read(ServiceListSchema, "service_list_project.json").services;
    expect(services.map((s) => s.projectId)).toEqual([undefined, "prj_wiki"]);
  });

  it("reads the route that opens a project's service", () => {
    const services = read(ServiceListSchema, "service_list_route.json").services;
    expect(services.map((s) => s.projectId)).toEqual(["prj_wiki", "prj_wiki"]);
    expect(services.map((s) => s.routeId)).toEqual(["rte_7f3a", undefined]);
  });
});
