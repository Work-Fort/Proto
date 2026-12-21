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
| `policy/v1/capabilities.json` | `workfort.policy.v1.ListCapabilitiesResponse` (`GET /v1/policy/capabilities`) |
| `policy/v1/get_policy_response.json` | `workfort.policy.v1.GetPolicyResponse` (`GET /v1/policy`) |
| `policy/v1/replace_policy_request.json` | `workfort.policy.v1.ReplacePolicyRequest` (`PUT /v1/policy`, structured draft) |
| `policy/v1/replace_policy_response_rejected.json` | `workfort.policy.v1.ReplacePolicyResponse` (`422`: an issue and a failed test) |
| `policy/v1/eval_request.json` | `workfort.policy.v1.EvalPolicyRequest` (`POST /v1/policy/eval`) |
| `policy/v1/eval_response.json` | `workfort.policy.v1.EvalPolicyResponse` (allowed by a rule and a bundle) |
| `policy/v1/eval_response_denied.json` | `workfort.policy.v1.EvalPolicyResponse` (denied) |
| `policy/v1/list_policy_revisions_response.json` | `workfort.policy.v1.ListPolicyRevisionsResponse` (`GET /v1/policy/revisions`) |
| `policy/v1/rollback_policy_request.json` | `workfort.policy.v1.RollbackPolicyRequest` (`POST /v1/policy/rollback`) |
| `policy/v1/list_bundles_response.json` | `workfort.policy.v1.ListBundlesResponse` (Hive `GET /v1/policy/bundles`) |

`wire/samples_test.go` fails when a sample is out of date. Regenerate with:

```sh
UPDATE_SAMPLES=1 go test ./wire -run TestSamples
```
