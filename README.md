# WorkFort Proto

Shared Protobuf (`proto3`) schemas, wire helpers, and generated bindings (Go, TypeScript, Rust) for WorkFort cross-service events, webhooks, manifests, and shared references.

## Conventions

- **Source of truth:** Protobuf v3 managed with [Buf](https://buf.build/).
- **Wire format:** Deterministic `snake_case` ProtoJSON over Standard Webhooks (`{type, timestamp, data}` with `webhook-id`, `webhook-timestamp`, `webhook-signature` headers), designed to transition cleanly to gRPC / ConnectRPC.
- **License:** Apache-2.0 (see [LICENSE.md](LICENSE.md)).

## Packages

| Package | Contents |
| --- | --- |
| `workfort.common.v1` | Standard Webhooks envelope and `EventMeta`, shared refs (`ActorRef`, `AgentRef`, `ProjectRef`, `RepoRef`, `CommitRef`), `ServiceManifest` (`GET /ui/health`; `capabilities` lists shared contracts served, such as `workfort.policy.v1`), `Notification` / `NotificationDismissed` (`/notifications/subscribe`), `ThemePayload` (`GET /api/theme`), `ResolveRefsRequest` / `ResolveRefsResponse` / `EntityRef` (`POST /v1/refs`, served by Flow and Hive; JSON samples in [`samples/`](samples/)). `AgentAttempt` (one immutable run: `WorkerAttempt` spawn attempt + Nexus VM ID, or `RunnerIncarnation`; no wildcards) for hold and interrupt controls. `Problem` / `ProblemError`: the error body of services that answer `application/problem+json`. |
| `workfort.policy.v1` | Shared authorization policy model and REST contract every service serves under `<api root>/policy/shared` (contract, naming rules and service map in [`docs/policy-v1.md`](docs/policy-v1.md); JSON samples in [`samples/policy/v1/`](samples/policy/v1/)): `PolicyService` (capabilities, with `optional bool bundles_supported`: whether the service accepts shared bundles, absent means unknown; get, replace, validate, eval, revisions, rollback) and Hive's `BundleService` (`GET <base>/bundles`, with central assignments, and get, create, update and delete of bundles and assignments). Every write takes an optional `base_revision`: a stale one is a `409` and saves nothing, and without one there is no check. `Policy` (groups, bundle assignments, rules of `Grant {permission, scope}`, assertion tests), `Capability` / `ScopeKey` (plain-language labels), `ValidationReport`, `EvalDecision` / `GrantSource` (why a permission is allowed), `PolicyRevision`. Grants only add; permission names are `<service>:<resource>:<action>` with explicit aliases. Revisions are `int64` JSON strings. Services advertise it with `"capabilities": ["workfort.policy.v1"]` and its base path in `capability_base_paths` in `ServiceManifest` (and Pylon `ServiceEntry`). |
| `workfort.flow.v1` | Workflow-agnostic Flow events: `Schedule`, `ScheduleFired` (`schedule.fired`), `AgentWake` (`agent.wake`), `WorkItemRef` (planning fields `milestone_id`, open lowercase `bucket` such as `backlog` / `icebox`, and `int64 rank`, a JSON string in ProtoJSON; sorted lowercase `tags`), `WorkItemTransitioned` (`work_item.transitioned`), `Milestone` (ordered planning target scoped to a project, team or org; open lowercase `scope_type` and `status`; strict 1-based `position` among active and planned milestones) and Standard Webhooks payloads `MilestoneActivated` (`milestone.activated`) and `MilestoneCompleted` (`milestone.completed`; carry-over milestone, carried count and promoted milestone). Work item files [`item_attachments.proto`](proto/workfort/flow/v1/item_attachments.proto): `ListWorkItemAttachmentsResponse` / `WorkItemAttachment` (`GET /v1/items/{id}/attachments`; `int64 size_bytes` is a JSON string, the signed URL fields are optional and never belong in logs or prompts). REST query `SearchWorkItemsRequest` and body `SearchWorkItemsResponse` / `WorkItemRow` / `WorkItemPullRequest` (`GET /v1/items`; `optional int32 total` and `optional bool is_terminal`, free-form string `due_at`; `subject_kind` and repeated `subject_action` `<key>:<value>` match the frozen subject of the current gate visit, `include=subject` adds it to each row; `tags` is left out when the item has none). `WorkItemGate` (`GET /v1/items/{id}/gate`): what the calling user may do at the gate and the saved release target. Decisions ([`item_decision.proto`](proto/workfort/flow/v1/item_decision.proto)): `ApproveWorkItemRequest` (`POST /v1/items/{id}/approve`; `subject_digest` binds it to the gate's `ApprovalSubject`, `optional string commit` approves a pull request head instead) and `RejectWorkItemRequest` (`POST /v1/items/{id}/reject`) both answer a bare `WorkItem`, the body of `GET /v1/items/{id}`. Agent holds ([`hold.proto`](proto/workfort/flow/v1/hold.proto) defines the routes, states and rules): Flow owns the durable record `Hold` (`hold_id`, `uint32 generation` as a JSON number, `HoldTarget` `agent` / `worker`, actor and delegating service, reason, timestamps, the exact `AgentAttempt`, runner and Nexus `HoldDelivery`; open lowercase state `accepted` / `holding` / `quiesced` / `partial` / `paused_unconfirmed` / `released`), REST bodies `CreateHoldRequest` (`POST /v1/holds`, idempotent per target), `ReleaseHoldRequest` (`POST /v1/holds/{hold_id}/release` with the generation; `409` `HoldConflict` when stale), `ActiveHoldResponse` (`GET /v1/holds?target=<kind>:<id>&active=true`; `optional bool active`, so `"active": false` is sent and there is never a 404) and Standard Webhooks payload `HoldEvent` (`hold.<state>`). Holds never carry prompts or secrets. Per-user preferences: `UserPreferences` (`badge_due_within`, a `google.protobuf.Duration`; unset is off), `GetMyPreferencesResponse`, `UpdateMyPreferencesRequest` / `UpdateMyPreferencesResponse` (`GET` / `PATCH /v1/me/preferences`; a field left out is unchanged, `clear_badge_due_within` removes it). `ActionSummary` (`GET /v1/me/action-summary`): counts of items needing the user's action, with `due_soon_count` only while a window is set; its comments define the counting rule, which the WebSocket badge frame shares. Frames of `GET /v1/notifications/subscribe` ([`notification_stream.proto`](proto/workfort/flow/v1/notification_stream.proto)): `NotificationBadge` (`optional int32 count`, so `0` is sent) and `NotificationKeepalive` (`ping` / `pong`), beside `Notification` and `NotificationDismissed` of `workfort.common.v1`; flat objects told apart by a top-level `type`, not a oneof wrapper. Calls from Hive ([`runtime_agent.proto`](proto/workfort/flow/v1/runtime_agent.proto)): `StartRuntimeAgentRequest`, `StopRuntimeAgentRequest`, `RuntimeAgentResponse`; and `ListSchedulesResponse`. Bodies that only the web UI and the CLI use, each file listing its routes: [`template.proto`](proto/workfort/flow/v1/template.proto), [`instance.proto`](proto/workfort/flow/v1/instance.proto) (instances, rules, boards), [`project.proto`](proto/workfort/flow/v1/project.proto) (projects, bots, audit, vocabularies), [`item_api.proto`](proto/workfort/flow/v1/item_api.proto), [`item_comments.proto`](proto/workfort/flow/v1/item_comments.proto) (comments, attachment URLs, gate cards), [`worker.proto`](proto/workfort/flow/v1/worker.proto), [`agent_provider.proto`](proto/workfort/flow/v1/agent_provider.proto), [`milestone_api.proto`](proto/workfort/flow/v1/milestone_api.proto), [`schedule_api.proto`](proto/workfort/flow/v1/schedule_api.proto), [`policy_api.proto`](proto/workfort/flow/v1/policy_api.proto) and [`access.proto`](proto/workfort/flow/v1/access.proto) (API keys, principals, pool agents, health). |
| `workfort.combine.v1` | Git/forge events from Combine: `UpstreamEvent` / `UpstreamEventPage` (upstream forge event feed) and native repository Standard Webhooks payloads `RepoPushed` (`repo.pushed`), `RefChanged` (`repo.ref.created` / `repo.ref.deleted`), `PullRequestEvent` (`pull_request.*`), `PullRequestReviewEvent` (`pull_request.review.submitted`), `IssueEvent` (`issue.*`), `RepositoryEvent` (`repo.updated` / `deleted` / `renamed` / `visibility_changed` / `default_branch_changed`), `CollaboratorEvent` (`repo.collaborator.*`). `int64` sequence fields (`seq`, `next_after`, `oldest_seq`, `latest_seq`) are JSON strings in ProtoJSON. Private web bundles ([`web_bundle.proto`](proto/workfort/combine/v1/web_bundle.proto) defines the digest, path rules and error codes): `WebBundleManifest` (file index and launch metadata), begin / file / complete upload bodies, `WebBundleReceipt`, `WebBundleReleaseTarget` and `WebBundlePromotion` (promotion pointer; `optional int64 expected_prior_revision`, so `0` is still sent), `WebBundleVisibility` (who may see a game, per channel: `team` by default or `signed_in`) with get and set bodies, the promoted list (an empty project set returns nothing; `all_projects` asks for everything the caller may see; entries name the owning team) and the list of all builds of one game. JSON samples and a known digest are in [`samples/combine/v1/`](samples/combine/v1/). Per-user app state for any hosted app, keyed on `app_id`, under `/combine/v1/app-state` ([`app_state.proto`](proto/workfort/combine/v1/app_state.proto) defines `AppStateSlot`, `AppStateSnapshot`, `AppStateFile`, `AppStateConflict`, `AppStateError`, ownership, path rules, idempotency keys and error codes): `UserAppStateService` (signed-in user: list, create, fork, rename, delete, conflicts, sharing by named invitation) and `RuntimeAppStateService` (app gateway, for one `AppStateGrant`: load and write only). App state may contain code: always show `shared_by`. `optional int64 expected_revision` keeps `0` distinct from missing. JSON samples in [`samples/combine/v1/app_state/`](samples/combine/v1/app_state/). Repository REST bodies other services use ([`repo_api.proto`](proto/workfort/combine/v1/repo_api.proto)): issues, comments, pull requests, branch publishing, CI checks and job logs, and upstream pull requests. Runtime settings ([`settings.proto`](proto/workfort/combine/v1/settings.proto) defines the routes under `/api/v1/settings` and the `ApiError` codes): `Setting` (value always text, with `value_type` and `allowed_values` to edit it; `source` is an open string), `ListSettingsResponse`, `UpdateSettingRequest` (an empty value is a real value, a missing one is refused) and `SettingChange` / `ListSettingChangesResponse` (audit trail). |
| `workfort.hive.v1` | Hive domain events (agents, provisioning, profiles, tool sets, memory, replacements, rollouts): refs `ProfileRef` (effective resolved profile; `credential_ref` is a bare secret name only), `ToolSetRef` (non-secret image `env`), `MemoryRef`, and Standard Webhooks payloads `AgentDisabled` (`agent.disabled`), `AgentDeleted` (`agent.deleted`), `AgentProvisioningChanged` (`agent.provisioning_changed`), `MemoryUpdated` (`memory.updated`, metadata only), `ReplacementStatus` (`replacement.started` / `updated` / `finished` / `failed`), `RolloutStatus` / `RolloutAgentEntry` (`rollout.progress` / `paused` / `finished` / `cancelled` / `failed`). Revisions and counters are `uint32` JSON numbers; no raw credentials or previous environments are modeled. REST bodies `TeamDirectory` / `DirectoryTeam` / `DirectoryTeamMember` / `DirectoryProject` (`GET /v1/directory/teams`; `optional int32 team_count`, `optional string sharkfin_handle`), `ListModelIssuesResponse` / `ModelIssue` (`GET /v1/model-issues`), and the runtime image lookup `ListRuntimeImagesResponse` / `RuntimeImage` (`GET /v1/runtime-images`) and `ResolveRuntimeImageRequest` (`GET /v1/runtime-images/resolve`, answers `RuntimeImage`, `404` with `RuntimeImageNotFound`, or `400` for a bad request). Tool accounts ([`tool_account.proto`](proto/workfort/hive/v1/tool_account.proto) lists the routes), credentials for tools and never for models: `ToolAccount`, `ToolGrant` (one account to one agent), `ToolBinding` / `ListToolBindingsResponse` (`GET /v1/agents/me/tool-bindings`) and `ToolCredentialSource` (open `kind` and a bare credential name, never the secret; a missing credential fails the tool closed). REST bodies other services use: agents, leases, principals, API keys and permission checks ([`agent_api.proto`](proto/workfort/hive/v1/agent_api.proto)), provisioning ([`provisioning.proto`](proto/workfort/hive/v1/provisioning.proto)), profile candidates ([`routing.proto`](proto/workfort/hive/v1/routing.proto)), model accounts and sign-ins ([`account_api.proto`](proto/workfort/hive/v1/account_api.proto)), wake and wake spec ([`wake.proto`](proto/workfort/hive/v1/wake.proto)), agents with auto switch on ([`auto_switch.proto`](proto/workfort/hive/v1/auto_switch.proto): `ListAutoSwitchAgentsResponse`, `GET /v1/auto-switch/agents`; `off_list` marks an agent moved outside its own list by hand; `optional bool usable`, so `"usable": false` is sent). Agent, team, project and task REST bodies: create, change, switch, roles and permissions ([`agent_admin.proto`](proto/workfort/hive/v1/agent_admin.proto)), replacements, their lock, recovery and verified state ([`agent_replacement.proto`](proto/workfort/hive/v1/agent_replacement.proto)), agent and team profiles and the agent card ([`profile_api.proto`](proto/workfort/hive/v1/profile_api.proto)), teams and members ([`team_api.proto`](proto/workfort/hive/v1/team_api.proto)), projects ([`project_api.proto`](proto/workfort/hive/v1/project_api.proto)) and tasks ([`task_api.proto`](proto/workfort/hive/v1/task_api.proto)). |
| `workfort.sharkfin.v1` | Sharkfin chat events: `AttachmentBrief` (attachment metadata only; signed URLs are never embedded, fetch them through Sharkfin's attachment URL API) and Standard Webhooks payloads `MessagePosted` (`message.posted`), `HandleChanged` (`handle.changed`, role handle claimed / handed off / released) and `A2UIResponded` (`a2ui.responded`, question card answered; optional `source` names the service that resolved the card, absent if answered in Sharkfin; Rust type `A2uiResponded`). `int64` fields (`seq`, `reply_seq`, `size_bytes`, `duration_ms`) are JSON strings in ProtoJSON; A2UI surfaces travel in `google.protobuf.ListValue`. `WakeEvent` is the `data:` line of the `GET /api/v1/wake/events` stream (`offline_mention`; `int64` `seq` and `message_id` are JSON strings when written and accept JSON numbers when read). Channel teams (grouping only, never access): `ChannelTeam`, `SetChannelTeamRequest` / `SetChannelTeamResponse` (`PATCH /api/v1/channels/{channel}`, WebSocket `channel_set_team`; an absent `team` differs from `""`, which clears it), `SetChannelDefaultRequest` / `SetChannelDefaultResponse` (same `PATCH`, WebSocket `channel_set_default`; whether new users join the channel, `optional bool default` so `false` is sent), `ChannelUpdated` (`channel.updated` WebSocket event; an empty or absent `display_name` means none) and `ClientCapabilities` (WebSocket `capabilities` reply). Agent cards ([`card.proto`](proto/workfort/sharkfin/v1/card.proto)): `CardUpdated` (`card.updated` WebSocket event), `A2UICard` (the whole latest card) and `A2UICardAction` (message metadata `a2ui_card_action` of a reply posted from a card); IDs and seqs are `uint32` JSON numbers here, as Sharkfin sends them, and samples are in [`samples/sharkfin/v1/`](samples/sharkfin/v1/). REST bodies other services use ([`rest_api.proto`](proto/workfort/sharkfin/v1/rest_api.proto)): messages, channels, webhooks (`MessageWebhook`), reactions, question cards and attachments. Sessions (`/api/v1/auth/session`): `CreateSessionResponse` (`token` is a secret), `GetSessionResponse` and `SessionIdentity`. |
| `workfort.pylon.v1` | Pylon fort-level service discovery: REST bodies `ServiceEntry` / `ServiceList` (`GET /api/services`; empty `display` means `"nav"`), `OidcDiscovery` / `DiscoveryResponse` (`GET /api/discovery`), and Standard Webhooks payloads `ServiceConnected` (`service.connected`), `ServiceDisconnected` (`service.disconnected`, open lowercase `reason` such as `timeout`, `connection_refused`, `http_error`) and `ThemeUpdated` (`theme.updated`; `cleared` is `true` when `DELETE /api/theme` cleared the fort theme, otherwise `theme` carries the `workfort.common.v1.ThemePayload`). `ServiceEntry.project_id` names a service's Hive project; Pylon returns only services of projects the caller can access, plus fort-wide ones without it. Endpoint registry ([`endpoint.proto`](proto/workfort/pylon/v1/endpoint.proto) defines the routes, write rules and error codes): `EndpointEntry` (stable `endpoint_id`, unique on open-string `source`, `source_ref` and `name`; free-form `roles`), written only by its source, while operators may only set `disabled` (`SetEndpointDisabledRequest`). A route whose endpoint is stopped or missing is kept and answers `503` or refuses the connection. `Access.required_role_id` limits an authenticated route to holders of a Hive role. `Listener.certificate` (open-string `source`: `public` or `internal`, both ACME) says which CA issues the certificate Pylon serves for an `https` or terminated `tls` route; a project may only use host names under suffixes granted to it (`name_not_allowed`), and `RouteStatus.certificate` shows expiry and the last issuance error. Network access policies ([`network_policy.proto`](proto/workfort/pylon/v1/network_policy.proto) defines the routes, effect on routes and error codes): `NetworkPolicy` (unique `name`, which `Access.policy_ref` of a network policy route names, and `source_cidrs`), managed by operators only. Opening an HTTP or HTTPS app through a route with access mode ticket ([`app_access.proto`](proto/workfort/pylon/v1/app_access.proto) defines the steps and error codes): `CreateAppLaunchRequest` (by `route_id`, or by `project_id` and `app_id`, optional `digest`, which can name a build that isn't live for a member of the Hive team that owns the project, and optional `slot_id`, the app state slot the app reads and writes; the user comes from the sign-in, never the body) / `CreateAppLaunchResponse` (`launch_url` with the ticket in the fragment, `app_domain`), `RedeemAppTicketRequest` / `RedeemAppTicketResponse` (generic app metadata from Combine's app bundle store, and the `slot_id` the session is bound to) and `AppAccessError`. Browser checks on a single computer ([`browser_check.proto`](proto/workfort/pylon/v1/browser_check.proto) defines the routes, time limits and error codes): `BrowserCheck` (`url` to open in the browser under test, `state`, and open-string `failures`) tells the local user whether a browser can open apps; passing one authorizes nothing. Runtime settings ([`settings.proto`](proto/workfort/pylon/v1/settings.proto) defines the routes and fields): `Settings` (`fort_name`, `poll_interval`, `probe_timeout`, `route_private_addresses`, `app_domain`), the bare answer of both `GET` and `PATCH /api/admin/settings`, stored in Pylon's database and applied without a restart; `PatchSettingsRequest` changes only the settings it names. Admin API: the service catalog ([`service_admin.proto`](proto/workfort/pylon/v1/service_admin.proto): `ServiceSpec`, `ServiceRecord`, `ProbeServiceRequest` / `ProbeServiceResponse`), who is an operator or super admin ([`policy_admin.proto`](proto/workfort/pylon/v1/policy_admin.proto): `PolicyGrant`, `PolicyGroupMember`) and the operator view of endpoints ([`endpoint_admin.proto`](proto/workfort/pylon/v1/endpoint_admin.proto): `AdminEndpoint`; `EndpointEntry` is the registry contract). `PylonHealth` ([`health.proto`](proto/workfort/pylon/v1/health.proto)) is the body of `GET /v1/health`. **Deprecated**, use `app_access.proto`: starting a game ([`game_launch.proto`](proto/workfort/pylon/v1/game_launch.proto) defines the steps and error codes): `CreateGameLaunchRequest` / `CreateGameLaunchResponse` (the player comes from the sign-in, never the body; the ticket travels in the URL fragment), `RedeemGameTicketRequest` / `RedeemGameTicketResponse` and `GameLaunchError`. Probe `http_status` is a `uint32` JSON number. |
| `workfort.arcade.v1` | **Deprecated:** use the generic app state types in `workfort.combine.v1` (`app_state*.proto`); these stay for existing clients ([audit and migration table](docs/arcade-v1-audit.md)). Player saves for Arcade, under `/arcade/v1`; hosted by Combine for now, imports no other package. [`save.proto`](proto/workfort/arcade/v1/save.proto) defines the shared types (`SaveSlot`, `SaveSnapshot`, `SaveFile`, `SaveConflict`, `SaveError`), ownership, path rules, idempotency keys and error codes. Two services with different credentials: `PlayerSaveService` (signed-in player: list, create, fork, rename, delete, conflicts, sharing by named invitation) and `RuntimeSaveService` (game gateway, for one `SaveGrant`: load and save only). A save may contain code: always show `shared_by`. Revisions and sizes are `int64` JSON strings; `optional int64 expected_revision` keeps `0` distinct from missing. JSON samples in [`samples/arcade/v1/`](samples/arcade/v1/). |
| `workfort.nexus.v1` | Nexus compute jobs, webhook admin and VM/worker lifecycle (workflow-agnostic; callers correlate via `owner`, `runs_as`, `labels`, `tags` and `metadata`): Standard Webhooks job payloads `JobSubmitted` (`job.submitted`), `JobStarted` (`job.started`), `JobStepFinished` (`job.step_finished`; schemaless `output`), `JobArtifactsReady` (`job.artifacts_ready`, `ArtifactRef`) and `JobFinished` (`job.finished`; human-readable string `error_detail`) with `JobLinks`; webhook admin shapes `WebhookSubscription` / `LabelSelector` (signing secret is write-only and never modeled) and `WebhookDelivery` (`webhook_id` is the Standard Webhooks message ID); `VmRef` and `VmEvent` (`GET /v1/vms/events` SSE and `vm.<type>` webhooks; Rust types `VmRef` / `VmEvent`). States, lanes, outcomes, event types and reasons are open lowercase strings. `exit_code` is `optional int32`, so `0` is kept distinct from absent; `int64` byte counts (`bytes`, `artifact_bytes`) are JSON strings in ProtoJSON. `JobOutputSink` names where a job's outputs are uploaded (open `type` and an opaque `target` only the sink type interprets) and `JobFinished.sink_receipt` carries the sink's generic `OutputSinkReceipt` (`type`, opaque `ref`, `digest`); `JobOutputSink.project_id` / `game_id` and `JobFinished.bundle_receipt` are deprecated legacy fields that Nexus never reads or writes. VM holds: `VmHold` (Nexus's own per-VM `uint32 generation`, a JSON number; the caller's opaque `hold_id` correlates it with Flow's hold; reason and principal) on `VmRef` (with `paused`) and on `VmEvent` `vm.held` / `vm.released` / `vm.paused` / `vm.resumed` (`release_outcome` `stopped` / `resumed` / `released`; the legacy `metadata` copy stays for older readers), and REST bodies `HoldVmRequest` (`POST /v1/vms/{id}/hold` and `/interrupt`) and `ReleaseVmRequest` (`DELETE /v1/vms/{id}/hold`: generation, `force`, `resume`; the default stops a paused VM, never thaws it). Cloud job runtime (bring your own compute): `CloudPool` (list view, plus admin-only detail fields), `ListCloudPoolsResponse`, `CloudPoolCheck` / `CloudPoolCheckItem`, `CloudUsageRow` / `CloudUsageTotal` / `CloudUsageRequest` / `CloudUsageResponse`, `JobRemoteStatus` (`run.build.remote` of a cloud job), and `runtime` / `cloud_pool` on `JobStarted` and `JobFinished`; no credentials or account identifiers are modeled. Hosted services: `project_id` (Hive project, beside `owner`) and `VmEndpoint` (`name`, `port`, open `protocol`, free-form `roles`, scrape `path`, and `address`, the published `<address>:<host port>` with the node's advertised address, which the operator configures; only Nexus sets the field) on `VmRef`, `VmEvent`, `Vm` and `CreateVmRequest`; the lifecycle webhooks `vm.created` / `vm.started` / `vm.stopped` / `vm.deleted` / `vm.moved` are only a nudge, and consumers reconcile against `GET /v1/vms`; `VmLogEvent` (`GET /v1/vms/{id}/logs?follow=true` SSE, right `vm:logs`; `partial`, optional `stream` and `time`, `int64 offset`, also the SSE `id`, for resuming with `offset=<offset>` or the `Last-Event-ID` header, `tail=` as the fallback; a keepalive at least every 15 s). REST bodies for VMs, drives, images and peers are in [`vm_api.proto`](proto/workfort/nexus/v1/vm_api.proto). Job API ([`job_api.proto`](proto/workfort/nexus/v1/job_api.proto)): `SubmitJobRequest` (`POST /v1/jobs`) and `Job` (the answer of submit, get and cancel); unions such as `server` are `google.protobuf.Value`, and Nexus refuses unknown top-level keys. |
| `workfort.adjutant.v1` | Adjutant runner and turn lifecycle (workflow-agnostic; no schedules, Hive agent lifecycle, chat or VM/job events): `TokenCounts` (typed `optional uint32` token counts, so an unreported count stays absent and is distinct from `0`) and Standard Webhooks payloads `TurnFinished` (`turn.finished`; supersedes the local `prompt_done` post-turn hook over webhooks; `duration` is a `google.protobuf.Duration`, provider-specific usage in `google.protobuf.Struct usage`) and `AgentStateChanged` (`agent.state_changed`; runner boot, drain and health state). Runtimes, harnesses, providers, statuses, states, unhealthy reasons and transition reasons are open lowercase strings; `profile_revision` is a `uint32` JSON number. `error`, `unhealthy_detail` and `boot_error` are redacted summaries and never carry secrets. Runner control from Flow, out of band and accepted from Flow's identity only ([`control.proto`](proto/workfort/adjutant/v1/control.proto)): `RunnerInterrupt`, `RunnerRelease` and the answer `RunnerControlStatus` (`accepted` / `holding` / `quiesced` / `partial` / `released` / `refused`), each naming `hold_id`, `generation` and the exact `AgentAttempt`; a mismatch is `refused`, never a wildcard match. `DrainStatus` ([`drain.proto`](proto/workfort/adjutant/v1/drain.proto)) is the output of `adjutant drain --status --json`. Web search ([`web_search.proto`](proto/workfort/adjutant/v1/web_search.proto)), the output of the `websearch` command, the same for every provider: `WebSearchResponse` / `WebSearchResult` / `WebSearchError` (open string `code`) and `WebSearchProviders` / `WebSearchProvider` (`websearch --providers`; `optional bool default` and `ready`, so `false` is sent). |
| `workfort.allot.v1` | Allot's hub REST bodies: `SelectAccountRequest` / `SelectAccountResponse` (`POST /v1/select`) and `ListPoolsResponse` / `QuotaPool` / `QuotaWindow` (`GET /v1/pools`). `optional` numbers keep a spent quota (`0`) distinct from an unknown one. Allot writes `lowerCamelCase` keys, which readers accept. Hub calls ([`hub_api.proto`](proto/workfort/allot/v1/hub_api.proto)): `IngestRequest` / `IngestResponse` (`POST /v1/ingest`), `AccountReport` (`GET /v1/status`), `CheckBudgetResponse` (`GET /v1/budget`) and `HubHealthResponse` (`GET /v1/health`). |

`workfort.flow.v1` carries no Git, PR, CI, SDLC or VM specific events: forge events belong in `workfort.combine.v1` and job/VM lifecycle in `workfort.nexus.v1`. Template-specific data travels in `google.protobuf.Struct`, `google.protobuf.ListValue` and `map<string, string>` fields.

Every call between WorkFort services uses a type from this repo. [`docs/service-calls.md`](docs/service-calls.md) lists the calls, their types, the calls that still lack one, and the order in which to adopt a type.

### Wire rules

- JSON field names are the proto names (`snake_case`). Decoders accept `snake_case` and `lowerCamelCase` and ignore unknown fields.
- Opaque IDs and open types/actions are `string`. Bounded numbers are `int32`/`uint32` (JSON numbers). Any `int64`/`uint64` field is a JSON string in ProtoJSON and is documented as such. Integer-sensitive data never goes inside a `Struct`.
- Webhooks keep the Standard Webhooks body `{"type", "timestamp", "data"}` and the `webhook-id`, `webhook-timestamp`, `webhook-signature` headers. `EventMeta` lives inside `data`.
- Always encode and decode through the `wire` helpers below, never with a language's default JSON options (which emit `lowerCamelCase`).

### Domain neutrality

WorkFort services are generic building blocks (Kaz, #nexus#1201, #nexus#1213): Combine hosts any web app bundle, Pylon routes any protocol to any authorized upstream, Nexus uploads job outputs to any sink and Flow gates any artifact. A product such as Arcade is one consumer in front of them, never the design. `mise run check:domain` (also part of `go test ./...` and CI) enforces two rules on every package under `proto/`:

- **No product identifiers.** File, package, message, enum, enum value, service, rpc, oneof and field names may not contain the words `game`, `games`, `gamer`, `arcade`, `player`, `players`, `save` or `saves` (so `game_id`, `GameControl`, `Arcade*`, `Player*` and `*Save*` fail). Only whole words of identifiers count: comments and identifiers such as `workfort.policy.v1`'s `saved` pass. Name things for what they generically are (`app_id`, not `game_id`).
- **No cross-service imports.** A package may import only `workfort.common.v1`, `workfort.policy.v1`, `google/protobuf` and its own package. Cross-service references are generic (a kind, an immutable ref, a digest), never another service's types.

Legacy declarations that break a rule are listed in [`domain-neutrality.conf`](domain-neutrality.conf), one exact declaration or import per line (`<kind> <file> <target> <work item that retires it>`). There are no wildcards or package exemptions, and an entry that no longer matches fails the check. Never add an entry for new code. The checker and its fixtures are in [`internal/domainguard/`](internal/domainguard/); the wire tests in [`wire/domain_neutrality_test.go`](wire/domain_neutrality_test.go) show that a non-web sink passes the Nexus and Flow contracts and a plain HTTP service route passes the Pylon route contract.

## Usage

### Go

```sh
go get github.com/Work-Fort/Proto
```

```go
import (
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

body, err := wire.MarshalStandardWebhook("schedule.fired", time.Now(), &flowv1.ScheduleFired{
	ScheduleId: "sch_1",
	AgentId:    "agt_1",
	Attempt:    1,
})
// {"type":"schedule.fired","timestamp":"…Z","data":{"schedule_id":"sch_1","agent_id":"agt_1","attempt":1}}

eventType, _, err := wire.PeekStandardWebhook(body) // route on the type
var fired flowv1.ScheduleFired
eventType, ts, err := wire.UnmarshalStandardWebhook(body, &fired)

b, err := wire.Marshal(&fired) // snake_case ProtoJSON
err = wire.Unmarshal(b, &fired) // unknown fields ignored
```

### TypeScript

Recommended: install from the npm registry (published from GitHub Actions with npm provenance):

```json
{
  "dependencies": {
    "@workfort/proto": "^0.8.0"
  }
}
```

Fallback: install the GitHub Release tarball. It ships pre-built `dist/`, so no install scripts run, and pnpm locks its integrity hash in `pnpm-lock.yaml`:

```json
{
  "dependencies": {
    "@workfort/proto": "https://github.com/Work-Fort/Proto/releases/download/vX.Y.Z/workfort-proto-vX.Y.Z.tgz",
    "@bufbuild/protobuf": "^2.17.0"
  }
}
```

Fallback: install from the git subdirectory. The package's `prepare` script builds `dist/` on install (pnpm 10 may need the package allowed to run build scripts):

```json
{
  "dependencies": {
    "@workfort/proto": "github:Work-Fort/Proto#vX.Y.Z&path:ts"
  }
}
```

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

const { type, timestamp, data } = fromStandardWebhook(body, ScheduleFiredSchema);
const json = toWireJson(ScheduleFiredSchema, data); // { schedule_id: "sch_1", ... }
const again = fromWireJson(ScheduleFiredSchema, json);
```

### Rust

```toml
[dependencies]
workfort-proto = { git = "https://github.com/Work-Fort/Proto", tag = "vX.Y.Z" }
```

```rust
use workfort_proto::workfort::flow::v1::ScheduleFired;
use workfort_proto::wire;

let fired = ScheduleFired {
    schedule_id: "sch_1".into(),
    agent_id: "agt_1".into(),
    attempt: 1,
    ..Default::default()
};
let body = wire::to_standard_webhook_json("schedule.fired", chrono::Utc::now(), &fired)?;

let env: wire::StandardWebhook<ScheduleFired> = wire::from_standard_webhook(&body)?;
let json = wire::to_wire_json(&env.data)?; // {"agent_id":"agt_1",...}
let again: ScheduleFired = wire::from_wire_json(&json)?;
```

The Rust helpers sort object keys so output is byte-stable, and `pbjson-types` writes message `Timestamp` fields with a `+00:00` offset instead of `Z`; both are valid RFC 3339 and accepted by the Go and TypeScript decoders.

## Contributing

Tools are pinned in `mise.toml` (Go, Node, npm, pnpm, Rust, Buf and the `protoc-gen-go`, `protoc-gen-prost*` plugins; `protoc-gen-es` comes from `ts/node_modules`).

```sh
mise install          # install the toolchain
mise run generate     # regenerate gen/go, ts/src/gen and rust/src/gen after editing proto/
mise run ci           # buf lint + breaking, domain neutrality, codegen drift check, Go/TS/Rust tests
```

Generated code is committed; CI fails if it drifts from `proto/`.

Commits follow Conventional Commits; releases are tagged `vX.Y.Z` automatically from `master`; each release publishes `@workfort/proto` to npmjs.org (GitHub Actions OIDC Trusted Publishing with provenance, no token) and attaches the same packed `workfort-proto-vX.Y.Z.tgz` to the GitHub Release (`mise run check:ts-pack` checks the tarball offline, including `npm publish --dry-run`; `mise run check:ts-consumer` also installs it into a fresh pnpm project). Breaking changes (`type!:` or `BREAKING CHANGE:`) are refused unless a major bump is approved via the `ALLOW_MAJOR_BUMP` repository variable (`mise run check:breaking` runs the same guard locally).
