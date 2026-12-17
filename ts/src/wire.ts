/**
 * Deterministic snake_case ProtoJSON wire helpers and Standard Webhooks
 * envelope helpers for WorkFort messages.
 *
 * - Field names are proto names (snake_case), never lowerCamelCase.
 * - Unknown fields are ignored on decode; both snake_case and lowerCamelCase
 *   keys are accepted.
 */
import {
  fromJson,
  fromJsonString,
  toJson,
  toJsonString,
  type DescMessage,
  type JsonObject,
  type JsonReadOptions,
  type JsonValue,
  type JsonWriteOptions,
  type MessageShape,
} from "@bufbuild/protobuf";
import {
  TimestampSchema,
  timestampDate,
  timestampFromDate,
} from "@bufbuild/protobuf/wkt";

/** Standard Webhooks HTTP header names. */
export const HEADER_WEBHOOK_ID = "webhook-id";
export const HEADER_WEBHOOK_TIMESTAMP = "webhook-timestamp";
export const HEADER_WEBHOOK_SIGNATURE = "webhook-signature";

/** ProtoJSON write options used by every encoder in this module. */
export const wireWriteOptions: Partial<JsonWriteOptions> = Object.freeze({
  useProtoFieldName: true,
});

/** ProtoJSON read options used by every decoder in this module. */
export const wireReadOptions: Partial<JsonReadOptions> = Object.freeze({
  ignoreUnknownFields: true,
});

/** Encode a message as a snake_case ProtoJSON value. */
export function toWireJson<Desc extends DescMessage>(
  schema: Desc,
  message: MessageShape<Desc>,
): JsonValue {
  return toJson(schema, message, wireWriteOptions);
}

/** Encode a message as a compact snake_case ProtoJSON string. */
export function toWireJsonString<Desc extends DescMessage>(
  schema: Desc,
  message: MessageShape<Desc>,
): string {
  return toJsonString(schema, message, wireWriteOptions);
}

/** Decode a ProtoJSON value, ignoring unknown fields. */
export function fromWireJson<Desc extends DescMessage>(
  schema: Desc,
  json: JsonValue,
): MessageShape<Desc> {
  return fromJson(schema, json, wireReadOptions);
}

/** Decode a ProtoJSON string, ignoring unknown fields. */
export function fromWireJsonString<Desc extends DescMessage>(
  schema: Desc,
  json: string,
): MessageShape<Desc> {
  return fromJsonString(schema, json, wireReadOptions);
}

/** A Standard Webhooks body: `{type, timestamp, data}`. */
export interface StandardWebhook<T = JsonObject> {
  type: string;
  /** RFC 3339 time, formatted like a ProtoJSON Timestamp. */
  timestamp: string;
  data: T;
}

/** A decoded Standard Webhooks body. */
export interface DecodedStandardWebhook<T> {
  type: string;
  timestamp: Date;
  data: T;
}

function formatTimestamp(at: Date): string {
  if (Number.isNaN(at.getTime())) {
    throw new Error("wire: invalid webhook timestamp");
  }
  return toJson(TimestampSchema, timestampFromDate(at)) as string;
}

function parseTimestamp(raw: unknown): Date {
  if (typeof raw !== "string") {
    throw new Error("wire: standard webhook timestamp must be a string");
  }
  // Parse with the ProtoJSON Timestamp rules (RFC 3339, any offset).
  return timestampDate(fromJson(TimestampSchema, raw));
}

/** Build a Standard Webhooks body with `message` as its `data`. */
export function toStandardWebhook<Desc extends DescMessage>(
  type: string,
  at: Date,
  schema: Desc,
  message: MessageShape<Desc>,
): StandardWebhook {
  if (!type) {
    throw new Error("wire: standard webhook type is empty");
  }
  return {
    type,
    timestamp: formatTimestamp(at),
    data: toWireJson(schema, message) as JsonObject,
  };
}

/** Build a Standard Webhooks body and serialise it as compact JSON. */
export function toStandardWebhookString<Desc extends DescMessage>(
  type: string,
  at: Date,
  schema: Desc,
  message: MessageShape<Desc>,
): string {
  return JSON.stringify(toStandardWebhook(type, at, schema, message));
}

/**
 * Read the type and timestamp of a Standard Webhooks body without decoding
 * its data, for routing before choosing a schema.
 */
export function peekStandardWebhook(
  raw: string | unknown,
): DecodedStandardWebhook<JsonValue> {
  const body: unknown = typeof raw === "string" ? JSON.parse(raw) : raw;
  if (body === null || typeof body !== "object" || Array.isArray(body)) {
    throw new Error("wire: standard webhook body must be a JSON object");
  }
  const env = body as Record<string, unknown>;
  if (typeof env.type !== "string" || env.type === "") {
    throw new Error("wire: standard webhook has no type");
  }
  if (env.data === undefined || env.data === null) {
    throw new Error("wire: standard webhook has no data");
  }
  return {
    type: env.type,
    timestamp: parseTimestamp(env.timestamp),
    data: env.data as JsonValue,
  };
}

/** Decode a Standard Webhooks body, decoding its data with `schema`. */
export function fromStandardWebhook<Desc extends DescMessage>(
  raw: string | unknown,
  schema: Desc,
): DecodedStandardWebhook<MessageShape<Desc>> {
  const env = peekStandardWebhook(raw);
  return {
    type: env.type,
    timestamp: env.timestamp,
    data: fromWireJson(schema, env.data),
  };
}
