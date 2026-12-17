# WorkFort Proto

Shared Protobuf (`proto3`) schemas, wire helpers, and generated bindings (Go, TypeScript, Rust) for WorkFort cross-service events, webhooks, manifests, and shared references.

## Conventions

- **Source of truth:** Protobuf v3 managed with [Buf](https://buf.build/).
- **Wire format:** Deterministic `snake_case` ProtoJSON over Standard Webhooks (`{type, timestamp, data}` with `webhook-id`, `webhook-timestamp`, `webhook-signature` headers), designed to transition cleanly to gRPC / ConnectRPC.
- **License:** Apache-2.0 (see [LICENSE.md](LICENSE.md)).
