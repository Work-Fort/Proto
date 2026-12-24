import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  DriveSnapshotSchema,
  ImageTaskSchema,
  ReplaceVmEnvRequestSchema,
  ReplaceVmTagsRequestSchema,
  SetDrivePinHotRequestSchema,
  SetVmResourcesRequestSchema,
  UpdateDriveSnapshotScheduleRequestSchema,
  VirtualNetworkSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/nexus/v1/${name}.json`, import.meta.url), "utf8");

describe("the Nexus VM daemon's endpoints", () => {
  it.each([
    ["replace_vm_env_request", ReplaceVmEnvRequestSchema],
    ["set_vm_resources_request", SetVmResourcesRequestSchema],
    ["drive_snapshot", DriveSnapshotSchema],
    ["update_drive_snapshot_schedule_request", UpdateDriveSnapshotScheduleRequestSchema],
    ["virtual_network", VirtualNetworkSchema],
    ["image_task", ImageTaskSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("sends empty tags and an unpin", () => {
    const tags = { tags: [] };
    expect(toWireJson(ReplaceVmTagsRequestSchema, fromWireJson(ReplaceVmTagsRequestSchema, tags))).toEqual(tags);
    const pin = { pin_hot: false };
    expect(toWireJson(SetDrivePinHotRequestSchema, fromWireJson(SetDrivePinHotRequestSchema, pin))).toEqual(pin);
  });

  it("reads the byte counts Nexus sends as numbers", () => {
    expect(fromWireJson(DriveSnapshotSchema, { size_bytes: 5 }).sizeBytes).toBe(5n);
  });
});
