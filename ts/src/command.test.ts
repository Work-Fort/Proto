import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { expect, it } from "vitest";

import {
  SlashCommandAnswerSchema,
  SlashCommandCompletionsResponseSchema,
  SlashCommandManifestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/common/v1/${name}`, import.meta.url), "utf8");

const cases: [DescMessage, string][] = [
  [SlashCommandManifestSchema, "slash_command_manifest.json"],
  [SlashCommandManifestSchema, "slash_command_manifest_all_fields.json"],
  [SlashCommandAnswerSchema, "slash_command_answer.json"],
  [SlashCommandAnswerSchema, "slash_command_answer_empty.json"],
  [SlashCommandAnswerSchema, "slash_command_answer_summary.json"],
  [SlashCommandAnswerSchema, "slash_command_answer_summary_state.json"],
  [SlashCommandCompletionsResponseSchema, "slash_command_completions.json"],
];

it.each(cases)("round-trips a slash-command sample: %s %s", (schema, name) => {
  expect(toWireJson(schema, fromJsonString(schema, sample(name)))).toEqual(JSON.parse(sample(name)));
});

it("tells a missing shareable from false", () => {
  const manifest = fromWireJson(SlashCommandManifestSchema, {
    version: 1,
    commands: [{ name: "a" }, { name: "b", shareable: false }],
  });
  expect(manifest.commands.map((c) => c.shareable)).toEqual([undefined, false]);
});
