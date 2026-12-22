# @workfort/proto

WorkFort shared Protobuf bindings and `snake_case` ProtoJSON wire helpers for TypeScript.

The package ships the generated [Protobuf-ES](https://github.com/bufbuild/protobuf-es) schemas for every `workfort.*.v1` package (common, flow, combine, hive, sharkfin, pylon, nexus, adjutant, arcade) and helpers that encode and decode them as deterministic `snake_case` ProtoJSON and [Standard Webhooks](https://www.standardwebhooks.com/) bodies (`{type, timestamp, data}`).

## Install

```sh
pnpm add @workfort/proto @bufbuild/protobuf
# or
npm install @workfort/proto @bufbuild/protobuf
```

The package is ESM-only and includes TypeScript declarations.

## Usage

```ts
import { create } from "@bufbuild/protobuf";
import {
  ScheduleFiredSchema,
  fromStandardWebhook,
  toStandardWebhookString,
  toWireJson,
  fromWireJson,
} from "@workfort/proto";

const body = toStandardWebhookString(
  "schedule.fired",
  new Date(),
  ScheduleFiredSchema,
  create(ScheduleFiredSchema, { scheduleId: "sch_1", agentId: "agt_1", attempt: 1 }),
);
// {"type":"schedule.fired","timestamp":"…Z","data":{"schedule_id":"sch_1","agent_id":"agt_1","attempt":1}}

const { type, timestamp, data } = fromStandardWebhook(body, ScheduleFiredSchema);
const json = toWireJson(ScheduleFiredSchema, data); // { schedule_id: "sch_1", ... }
const again = fromWireJson(ScheduleFiredSchema, json);
```

Always encode and decode through these helpers rather than Protobuf-ES's default JSON options, which emit `lowerCamelCase`. Decoders accept `snake_case` and `lowerCamelCase` field names and ignore unknown fields; `int64` fields are JSON strings.

## Links

- Source, schemas and Go/Rust bindings: https://github.com/Work-Fort/Proto
- Issues: https://github.com/Work-Fort/Proto/issues

## License

Apache-2.0
