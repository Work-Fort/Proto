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
| `policy/v1/capabilities.json` | `workfort.policy.v1.ListCapabilitiesResponse` (`GET <base>/capabilities`) |
| `policy/v1/get_policy_response.json` | `workfort.policy.v1.GetPolicyResponse` (`GET <base>`) |
| `policy/v1/replace_policy_request.json` | `workfort.policy.v1.ReplacePolicyRequest` (`PUT <base>`, structured draft) |
| `policy/v1/replace_policy_response_rejected.json` | `workfort.policy.v1.ReplacePolicyResponse` (`422`: an issue and a failed test) |
| `policy/v1/eval_request.json` | `workfort.policy.v1.EvalPolicyRequest` (`POST <base>/eval`) |
| `policy/v1/eval_response.json` | `workfort.policy.v1.EvalPolicyResponse` (allowed by a rule and a bundle) |
| `policy/v1/eval_response_denied.json` | `workfort.policy.v1.EvalPolicyResponse` (denied) |
| `policy/v1/list_policy_revisions_response.json` | `workfort.policy.v1.ListPolicyRevisionsResponse` (`GET <base>/revisions`) |
| `policy/v1/rollback_policy_request.json` | `workfort.policy.v1.RollbackPolicyRequest` (`POST <base>/rollback`) |
| `policy/v1/list_bundles_response.json` | `workfort.policy.v1.ListBundlesResponse` (Hive `GET <base>/bundles`: bundles and central assignments) |
| `policy/v1/get_policy_response_service_settings.json` | `workfort.policy.v1.GetPolicyResponse` with read-only `service_settings` and no `can_replace` |
| `policy/v1/validate_policy_response_comments_dropped.json` | `workfort.policy.v1.ValidatePolicyResponse` (`POST <base>/validate`: valid, but saving drops comments) |
| `policy/v1/eval_response_who_may.json` | `workfort.policy.v1.EvalPolicyResponse` without a principal: an unexpanded team |
| `policy/v1/eval_response_team_unknown.json` | `workfort.policy.v1.EvalPolicyResponse` denied: team membership unknown |
| `combine/v1/begin_web_bundle_upload_request.json` | `workfort.combine.v1.BeginWebBundleUploadRequest` (its manifest is the digest sample) |
| `combine/v1/begin_web_bundle_upload_response.json` | `workfort.combine.v1.BeginWebBundleUploadResponse` |
| `combine/v1/complete_web_bundle_upload_response.json` | `workfort.combine.v1.CompleteWebBundleUploadResponse` (receipt with the known digest) |
| `combine/v1/promote_web_bundle_request.json` | `workfort.combine.v1.PromoteWebBundleRequest` (first promotion, prior revision 0) |
| `combine/v1/promote_web_bundle_response.json` | `workfort.combine.v1.PromoteWebBundleResponse` |
| `combine/v1/web_bundle_error_stale_revision.json` | `workfort.combine.v1.WebBundleError` (`409`) |
| `combine/v1/list_promoted_web_bundles_request.json` | `workfort.combine.v1.ListPromotedWebBundlesRequest` |
| `combine/v1/list_promoted_web_bundles_response.json` | `workfort.combine.v1.ListPromotedWebBundlesResponse` |
| `combine/v1/list_web_bundle_builds_response.json` | `workfort.combine.v1.ListWebBundleBuildsResponse` (two commits, one digest) |
| `flow/v1/work_item_gate.json` | `workfort.flow.v1.WorkItemGate` (`GET /v1/items/{id}/gate`) |
| `flow/v1/work_item_gate_no_target.json` | `workfort.flow.v1.WorkItemGate` (nothing allowed, no target) |
| `nexus/v1/job_finished_bundle_receipt.json` | `workfort.nexus.v1.JobFinished` (with a bundle receipt) |
| `nexus/v1/job_output_sink.json` | `workfort.nexus.v1.JobOutputSink` |
| `pylon/v1/create_game_launch_request.json` | `workfort.pylon.v1.CreateGameLaunchRequest` |
| `pylon/v1/create_game_launch_response.json` | `workfort.pylon.v1.CreateGameLaunchResponse` (made-up ticket) |
| `pylon/v1/redeem_game_ticket_request.json` | `workfort.pylon.v1.RedeemGameTicketRequest` (made-up ticket) |
| `pylon/v1/redeem_game_ticket_response.json` | `workfort.pylon.v1.RedeemGameTicketResponse` |
| `pylon/v1/game_launch_error_ticket_invalid.json` | `workfort.pylon.v1.GameLaunchError` (`403`) |
| `hive/v1/team_directory.json` | `workfort.hive.v1.TeamDirectory` (`GET /v1/directory/teams`: a team with projects and one without) |

For `policy/v1`, `<base>` is the path the service advertises in
`capability_base_paths` (for example `/v1/policy/shared`).

`wire/samples_test.go` fails when a sample is out of date. Regenerate with:

```sh
UPDATE_SAMPLES=1 go test ./wire -run TestSamples
```

## Web bundle digest

`combine/v1/web_bundle_canonical.txt` is not JSON: it holds the exact bytes
that are hashed for the manifest in
`combine/v1/begin_web_bundle_upload_request.json`. The rules are in
`proto/workfort/combine/v1/web_bundle.proto`. To check an implementation,
build the canonical form from the JSON, compare it with this file, and compare
its SHA-256 with:

```
0b84c0e90dccc32642f2638cfa41ba5107ccf4ba9a813545dda6809ca6bf1ef7
```

The manifest lists its files out of order, and two of its paths sort
differently in UTF-8 and UTF-16.
