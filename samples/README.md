# JSON samples

JSON generated from the Proto types with the Go `wire` helpers, for readers
that have no generated bindings (Scope's Android parser tests,
#workfort#1996). Each file is one message as compact snake_case ProtoJSON.

| File | Type |
| --- | --- |
| `common/v1/notification.json` | `workfort.common.v1.Notification` (all fields) |
| `common/v1/notification_minimal.json` | `workfort.common.v1.Notification` (no sound, metadata or channel details) |
| `common/v1/notification_dismissed.json` | `workfort.common.v1.NotificationDismissed` |
| `common/v1/resolve_refs_response.json` | `workfort.common.v1.ResolveRefsResponse` (`POST /v1/refs`) |
| `common/v1/resolve_refs_response_empty.json` | `workfort.common.v1.ResolveRefsResponse` with no refs |

`wire/samples_test.go` fails when a sample is out of date. Regenerate with:

```sh
UPDATE_SAMPLES=1 go test ./wire -run TestSamples
```
