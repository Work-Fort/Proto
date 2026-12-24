# Calls between WorkFort services

Every call between WorkFort services has a Proto type: REST bodies, webhooks,
stream messages and calls from CLIs. The only untyped parts allowed are open
maps (`google.protobuf.Struct`) and arrays inside a typed root message.

This inventory was read from the source on 2026-12-23: adjutant 7d08c64, allot
v0.34.0, anvil cli-v0.1.13, combine v0.62.0, flow v0.126.0, hive 8e2993d, nexus
v0.95.0, pylon v0.32.0, scope v0.78.2, sharkfin v0.134.2, voidable v0.56.2.

## Adopting a type

**The side that reads a body adopts its type first**: the server for a request,
the client for a response. The wire helpers write differently from today's
hand-written structs, and a hand-written reader may refuse the result:

- `int64` is written as a JSON string. Readers accept a string or a number.
- Fields with their default value (`0`, `false`, `""`, empty lists) are left out.
- Keys are always `snake_case`. Readers also accept each field's `json_name`.

So first release the reader with the generated type, then the writer. Encode and
decode only with the `wire` helpers.

### PascalCase and camelCase bodies

Hive's agent, role and document bodies use Go field names (`TeamID`). The types
carry these as `json_name`, so generated readers accept today's bodies. Allot
writes `lowerCamelCase`, which readers accept as well. Allot is C++ and has no
generated bindings here: check its bodies against the schema. Its hub reads only
the snake_case key of `SelectAccountRequest.avoid_cold_start`, so that field has
`json_name = "avoid_cold_start"`: writers without the `wire` helpers send it too.

### Bare arrays

A message cannot describe a JSON array at the root. These answers have one:

| Endpoint | Element | Wrapper to move to |
| --- | --- | --- |
| Hive `GET /v1/agents` | `AgentRecord` | `ListAgentsResponse` |
| Hive `GET /v1/api-keys` | `ApiKey` | `ListApiKeysResponse` |
| Hive `GET /v1/catalog/accounts` | `ProviderAccount` | `ListProviderAccountsResponse` |
| Hive `GET /v1/catalog/sign-ins` | `KeptSignIn` | `ListSignInsResponse` |
| Sharkfin `GET /api/v1/webhooks` | `MessageWebhook` | `ListWebhooksResponse` |

Until the server sends the wrapper, decode each element with the element type.
Moving to the wrapper breaks old readers, so readers must accept both first.

### Keys named after data

Allot's `GET /v1/status` puts the state of each quota window under a key named
after the window (`"weekly": {...}`), in the report and in each project. A message
cannot describe such keys, and readers ignore them. Decode the value under each
`windows[].id` with `WindowReport`, or `ProjectWindowUsage` in a project, until
Allot sends the maps `window_reports` and `window_usage`.

### Before a writer switches

Some hand-written readers would misread the generated form without an error:

- **Allot ingest.** The hub reads `int64` only from JSON numbers and only
  `lowerCamelCase` keys. It would refuse every item, under HTTP 200.
- **Nexus jobs.** Nexus refuses a job with a top-level key it does not know, so it
  must adopt a new field before a caller sends it.
- **Drain status.** Hive takes missing `auth_refs` and `secret_refs` to mean an old
  Adjutant and skips its credential check. The wire helpers leave empty lists out.
- **Web search.** `websearch` prints `"results": []` when it finds nothing or fails.
  The wire helpers leave the empty list out, so a script with `jq '.results[]'`
  would fail: change it to `.results[]?` first, also in Adjutant's web search skill.

## Inventory

"Typed" means both sides already use the generated type. "Defined" means the type
exists here and at least one side still uses a hand-written struct.

| Caller → server | Calls | Types | State |
| --- | --- | --- | --- |
| Flow → Hive | wake | `WakeAgentRequest` / `WakeAgentResponse` | Request typed; `hold_check` and `hold_id` of the answer are new here |
| Flow → Hive | agents: get, list, claim, release, renew; roles | `hive/v1/agent_api.proto` | Defined |
| Flow → Hive | wake spec, principals, API keys, resolve candidates | `wake.proto`, `agent_api.proto`, `routing.proto` | Defined |
| Flow → Hive | auto switch, account rollouts | `StartAutoSwitchRequest`, `AccountRollout` | Defined |
| Flow → Hive | `/v1/auto-switch/agents` | `ListAutoSwitchAgentsResponse` (`hive/v1/auto_switch.proto`) | Defined |
| Flow → Hive | model issues, team directory | `ListModelIssuesResponse`, `TeamDirectory` | Defined; Flow still decodes by hand |
| Flow → Hive | runtime images | `runtime_image.proto` | Typed |
| Flow → Nexus | VMs, drives, heartbeat, webhook replay | `nexus/v1/vm_api.proto` | Defined |
| Flow → Nexus | VM events, VM holds | `VmEvent`, `HoldVmRequest` | Holds typed; `VmEvent` defined |
| Flow → Nexus | jobs: submit, get, cancel (`/v1/jobs`) | `SubmitJobRequest`, `Job` (`nexus/v1/job_api.proto`) | Defined; `run` stays an open map |
| Flow → Sharkfin | messages, channels, register, webhooks, reactions, question cards, attachments | `sharkfin/v1/rest_api.proto` | Defined |
| Flow → Sharkfin | wake events | `WakeEvent` | Typed |
| Flow → Combine | issues, comments, pull requests, publishing, CI, upstream pull requests | `combine/v1/repo_api.proto` | Defined |
| Flow → Combine | upstream events, web bundles | `UpstreamEventPage`, `web_bundle.proto` | Typed |
| Flow → Allot | select, pools | `allot/v1/quota.proto` | Defined |
| Hive → Flow | holds | `ActiveHoldResponse` | Typed |
| Hive → Flow | runtime agent start, stop | `flow/v1/runtime_agent.proto` | Defined |
| Hive → Nexus | VMs, exec, drives, images, peers | `nexus/v1/vm_api.proto` | Defined |
| Hive → Adjutant | `adjutant drain --status --json`, run through Nexus exec | `DrainStatus` (`adjutant/v1/drain.proto`) | Defined |
| Agents → Adjutant | `websearch` and `websearch --providers`, run as a command | `WebSearchResponse`, `WebSearchProviders` (`adjutant/v1/web_search.proto`) | Defined |
| Nexus → Hive | permission check | `CheckAuthzRequest` / `CheckAuthzResponse` | Defined |
| Nexus → Pylon | VM lifecycle webhooks (`vm.created`, `vm.started`, `vm.stopped`, `vm.deleted`, `vm.moved`) | `VmEvent` with `VmEndpoint` (`nexus/v1/vm.proto`) | Defined; not sent yet |
| Nexus → Combine | web bundle upload | `web_bundle.proto` | Typed |
| Pylon → Combine | web bundles, app state | `web_bundle.proto`, `app_state.proto` | Typed |
| Pylon, Combine, Sharkfin → Hive | team directory; policy bundles (Combine) | `TeamDirectory`, `workfort.policy.v1` | Typed |
| Adjutant → Flow | schedules | `Schedule`, `ListSchedulesResponse` | Items typed; list wrapper defined |
| Adjutant → Flow | wake stream, traces, holds, `/ui/health` | existing Flow and common types | Typed |
| Adjutant → Flow | `GET /v1/items/{id}/attachments` | `ListWorkItemAttachmentsResponse` (`flow/v1/item_attachments.proto`) | Defined |
| Adjutant → Hive | own record, provisioning, applied profile, handoff | `agent_api.proto`, `provisioning.proto` | Defined |
| Adjutant → Hive | catalog accounts, sign-ins | `account_api.proto` | Defined |
| Scope → Pylon | services, discovery, health | `ServiceList`, `DiscoveryResponse` | Typed |
| Scope → any service | slash-command manifest at `commands_path` (Nexus and Hive: `GET /v1/commands`) and the Markdown answers of its endpoints | `SlashCommandManifest`, `SlashCommandAnswer` (`common/v1/command.proto`) | Defined |
| Scope → Flow | approve and reject a work item; `GET /v1/items/{id}` | `ApproveWorkItemRequest`, `RejectWorkItemRequest`, `WorkItem` (`flow/v1/item_decision.proto`) | Defined |
| Scope → Flow | `GET /v1/items`, also by gate subject (`subject_kind`, `subject_action`, `include=subject`) | `SearchWorkItemsRequest`, `SearchWorkItemsResponse` (`flow/v1/items.proto`) | Defined; the subject filter is new here |
| Flow → Scope | `GET /v1/notifications/subscribe` WebSocket frames | `Notification`, `NotificationDismissed` (`common/v1/notification.proto`), `NotificationBadge`, `NotificationKeepalive` (`flow/v1/notification_stream.proto`) | Notification and dismiss typed; badge and keepalive defined |
| Scope → Sharkfin | `/api/v1/auth/session` | `CreateSessionResponse`, `GetSessionResponse` | Defined |
| Allot clients → Allot hub | ingest, status, budget, health | `IngestRequest` / `IngestResponse`, `AccountReport`, `CheckBudgetResponse`, `HubHealthResponse` (`allot/v1/hub_api.proto`) | Defined |
| Anvil, Voidable | none found | | |

Git over HTTP, log text and artifact files are not JSON and need no type.

## Still to do

- **Client and CLI endpoints.** The endpoints used only by web UIs and CLIs are
  not listed one by one and mostly have no type. A rough count of registered
  routes: Nexus 320, Hive 200, Combine 200, Sharkfin 180, Flow 130, Pylon 60
  (including its admin API).
- **Missing types**: Pylon settings (`wi_4856e5bd`).
- **Adoption** in each service, in the order described above.
- **A CI check in each service** that fails on a new endpoint without a type.

## Mismatches found

Read from the source of both sides, not tested against running services.

- **Question cards.** Flow sends `allow_other`, and `attachment_id` on options.
  Sharkfin reads `other`, and `image` or `media` on options, and ignores the
  rest. Free-text answers and option pictures from Flow are lost.
  `AskQuestionRequest` uses Sharkfin's names.
- **Job links and device leases.** Flow reads top-level `links` and
  `remote_devices` from Nexus's job. Nexus sends neither, so `Job` has no such
  fields. The devices a job asked for are in `spec.remote_devices`.
- **Wake answer.** Hive already sends `hold_check`, `hold_id` and the statuses
  `held` and `hold_unavailable`, which `WakeAgentResponse` lacked.
- **Slash commands.** Nexus writes `kind`, `endpoint` and `route` directly on
  each command. Scope reads them only inside `action`, as Hive sends them, so it
  skips Nexus's `/cluster` and `/machines`. `SlashCommand` has `action` and not
  the flat keys, which nothing reads. Nexus is moving to `action`.
