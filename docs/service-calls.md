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

Hive's agent, role, document, team, project and task bodies use Go field names
(`TeamID`). The types carry these as `json_name`, so generated readers accept
today's bodies. Allot writes `lowerCamelCase`, which readers accept as well. Allot is C++ and has no
generated bindings here: check its bodies against the schema. Its hub reads only
the snake_case key of `SelectAccountRequest.avoid_cold_start`, so that field has
`json_name = "avoid_cold_start"`: writers without the `wire` helpers send it too.

### Bare arrays

A message cannot describe a JSON array at the root. These answers have one:

| Endpoint | Element | Wrapper to move to |
| --- | --- | --- |
| Combine `GET /api/v1/api-keys` | `CombineApiKey` | `ListCombineApiKeysResponse` |
| Combine `GET /api/v1/policy/audit` | `CombinePolicyAuditRecord` | `ListCombinePolicyAuditRecordsResponse` |
| Combine `GET /api/v1/policy/revisions` | `CombinePolicyRevision` | `ListCombinePolicyRevisionsResponse` |
| Combine `GET /api/v1/pulls`, `/api/v1/repos/{repo}/pulls` | `PullRequest` | `ListPullRequestsResponse` |
| Combine `GET /api/v1/repos` | `Repo` | `ListReposResponse` |
| Combine `GET /api/v1/repos/{repo}/branches` | `RepoBranch` | `ListRepoBranchesResponse` |
| Combine `GET /api/v1/repos/{repo}/issues` | `Issue` | `ListIssuesResponse` |
| Combine `GET /api/v1/repos/{repo}/issues/{number}/comments` | `IssueComment` | `ListIssueCommentsResponse` |
| Combine `GET /api/v1/repos/{repo}/pulls/{number}/commits` | `RepoCommit` | `ListPullRequestCommitsResponse` |
| Combine `GET /api/v1/repos/{repo}/pulls/{number}/files` | `PullRequestFile` | `ListPullRequestFilesResponse` |
| Combine `GET /api/v1/repos/{repo}/pulls/{number}/reviews` | `PullRequestReview` | `ListPullRequestReviewsResponse` |
| Combine `GET /api/v1/repos/{repo}/tags` | `RepoTag` | `ListRepoTagsResponse` |
| Combine `GET /api/v1/repos/{repo}/webhooks` | `RepoWebhook` | `ListRepoWebhooksResponse` |
| Combine `GET /api/v1/settings` | `Setting` | `ListSettingsResponse` |
| Combine `GET /api/v1/settings/changes` | `SettingChange` | `ListSettingChangesResponse` |
| Combine `GET /api/v1/user/keys` | `UserSshKey` | `ListUserSshKeysResponse` |
| Combine `GET /api/v1/user/tokens` | `UserToken` | `ListUserTokensResponse` |
| Flow `GET /v1/agent-providers` | `AgentProvider` | `ListAgentProvidersResponse` |
| Flow `GET /v1/boards` | `Board` | `ListBoardsResponse` |
| Flow `GET /v1/instances`, `/v1/projects/{id}/instances` | `WorkflowInstance` | `ListWorkflowInstancesResponse` |
| Flow `GET /v1/instances/{id}/items`, `/v1/projects/{id}/work-items`, `/v1/milestones/{id}/items` | `WorkItem` | `ListWorkItemsResponse` |
| Flow `GET /v1/instances/{id}/rule-runs` | `RuleRun` | `ListRuleRunsResponse` |
| Flow `GET /v1/items/{id}/approvals` | `WorkItemApproval` | `ListWorkItemApprovalsResponse` |
| Flow `GET /v1/items/{id}/comments` | `WorkItemComment` | `ListWorkItemCommentsResponse` |
| Flow `GET /v1/items/{id}/gate-cards` | `GateCard` | `ListGateCardsResponse` |
| Flow `GET /v1/items/{id}/history` | `WorkItemHistoryEntry` | `ListWorkItemHistoryResponse` |
| Flow `GET /v1/items/{id}/links` | `WorkItemExternalLink` | `ListWorkItemLinksResponse` |
| Flow `GET /v1/keys` | `FlowApiKey` | `ListFlowApiKeysResponse` |
| Flow `GET /v1/milestones`, `POST /v1/milestones/reorder` | `Milestone` | `ListMilestonesResponse` |
| Flow `GET /v1/policy/groups` | `FlowPolicyGroup` | `ListFlowPolicyGroupsResponse` |
| Flow `GET /v1/policy/revisions` | `FlowPolicyDocumentRevision` | `ListFlowPolicyDocumentRevisionsResponse` |
| Flow `GET /v1/policy/rules` | `FlowPolicyRule` | `ListFlowPolicyRulesResponse` |
| Flow `GET /v1/projects` | `FlowProject` | `ListFlowProjectsResponse` |
| Flow `GET /v1/templates`, `POST /v1/templates/seed` | `WorkflowTemplate` | `ListWorkflowTemplatesResponse` |
| Flow `GET /v1/vocabularies` | `Vocabulary` | `ListVocabulariesResponse` |
| Flow `GET /v1/worker-resources` | `WorkerResource` | `ListWorkerResourcesResponse` |
| Flow `GET /v1/workers` | `ItemWorker` | `ListItemWorkersResponse` |
| Hive `GET /v1/account-rollouts` | `AccountRollout` | `ListAccountRolloutsResponse` |
| Hive `GET /v1/agents` | `AgentRecord` | `ListAgentsResponse` |
| Hive `GET /v1/agent-profiles` | `AgentProfile` | `ListAgentProfilesResponse` |
| Hive `GET` and `PUT /v1/agents/{id}/permissions` | `AgentPermission` | `ListAgentPermissionsResponse` |
| Hive `PUT /v1/agents/{id}/roles` | `AgentRoleAssignment` | `ListAgentRolesResponse` |
| Hive `GET /v1/api-keys` | `ApiKey` | `ListApiKeysResponse` |
| Hive `GET /v1/base-prompts` | `BasePrompt` | `ListBasePromptsResponse` |
| Hive `GET /v1/catalog/accounts` | `ProviderAccount` | `ListProviderAccountsResponse` |
| Hive `GET /v1/catalog/presets` | `ModelPreset` | `ListModelPresetsResponse` |
| Hive `GET /v1/catalog/sign-ins` | `KeptSignIn` | `ListSignInsResponse` |
| Hive `GET /v1/memory/search` | `MemorySearchResult` | `SearchMemoryResponse` |
| Hive `GET /v1/permissions` | `PermissionRecord` | `ListPermissionsResponse` |
| Hive `GET /v1/policy/groups` | `HivePolicyGroup` | `ListHivePolicyGroupsResponse` |
| Hive `GET /v1/policy/rules` | `HivePolicyRule` | `ListHivePolicyRulesResponse` |
| Hive `GET /v1/roles` | `RoleRecord` | `ListRolesResponse` |
| Hive `GET /v1/roles/{id}/documents`, `/v1/agents/{id}/memory`, `/v1/teams/{id}/memory`, `/v1/projects/{id}/memory`, `/v1/org/memory` | `DocumentRecord` | `ListDocumentsResponse` |
| Hive `GET /v1/projects` | `ProjectRecord` | `ListProjectsResponse` |
| Hive `GET /v1/teams` | `TeamRecord` | `ListTeamsResponse` |
| Hive `GET /v1/teams/{id}/members` | `TeamMember` | `ListTeamMembersResponse` |
| Hive `GET /v1/teams/{id}/tasks` | `TaskRecord` | `ListTasksResponse` |
| Hive `GET /v1/tool-sets` | `ToolSet` | `ListToolSetsResponse` |
| Nexus `GET` and `PUT /v1/config/cluster-links` | `ClusterLinkPairConfig` | `ClusterLinksConfig` |
| Nexus `GET` and `PUT /v1/config/listen` | string | `ListenConfig` |
| Nexus `GET /v1/devices` | `HostDevice` | `ListHostDevicesResponse` |
| Nexus `GET /v1/drive-snapshot-schedules` | `DriveSnapshotSchedule` | `ListDriveSnapshotSchedulesResponse` |
| Nexus `GET /v1/drive-snapshots` | `DriveSnapshot` | `ListDriveSnapshotsResponse` |
| Nexus `GET /v1/networks` | `VirtualNetwork` | `ListVirtualNetworksResponse` |
| Nexus `GET /v1/resources` | `MachineResource` | `ListMachineResourcesResponse` |
| Nexus `GET /v1/templates` | `ProvisioningTemplate` | `ListProvisioningTemplatesResponse` |
| Nexus `GET /v1/vms/{id}/snapshots` | `VmSnapshot` | `ListVmSnapshotsResponse` |
| Sharkfin `GET /api/v1/api-keys` | `SharkfinApiKey` | `ListSharkfinApiKeysResponse` |
| Sharkfin `GET /api/v1/channel-aliases` | `ChannelAlias` | `ListChannelAliasesResponse` |
| Sharkfin `GET /api/v1/channels` | `ChannelRecord` | `ListChannelsResponse` |
| Sharkfin `GET /api/v1/channels/{channel}/messages` | `ChannelMessage` | `ListMessagesResponse` |
| Sharkfin `GET /api/v1/handles` | `Handle` | `ListHandlesResponse` |
| Sharkfin `GET /api/v1/watches` | `ChannelWatch` | `ListChannelWatchesResponse` |
| Sharkfin `GET /api/v1/webhooks` | `MessageWebhook` | `ListWebhooksResponse` |

Until the server sends the wrapper, decode each element with the element type.
Moving to the wrapper breaks old readers, so readers must accept both first.

### Lists that replace the old one

In Flow's `PATCH` bodies and Hive's `SetMemoryMarksRequest`, a list that is left
out stays as it is, and an empty list clears it. A repeated field cannot tell these
apart, so such lists are `google.protobuf.ListValue` fields; the comment names the
message of the entries.
The `PUT` bodies for a VM's tags and shares are `ListValue` fields too, and its
environment is a `google.protobuf.Struct`: Nexus requires the key, also when empty.
Fields where `null` has its own meaning, such as `ui_config`, are
`google.protobuf.Value`.

### Keys named after data

Allot's `GET /v1/status` puts the state of each quota window under a key named
after the window (`"weekly": {...}`), in the report and in each project. A message
cannot describe such keys, and by default protojson fails on them. Until Allot sends
the maps `window_reports` and `window_usage` (Allot wi_ea2a801e), readers must decode
`AccountReport` and `ReportProject` with unknown fields discarded (Go
`protojson.UnmarshalOptions{DiscardUnknown: true}`, TypeScript `ignoreUnknownFields`),
and decode the value under each `windows[].id` with `WindowReport`, or
`ProjectWindowUsage` in a project.

Nexus's `GET` and `PUT /v1/config/cloud_pools` are an object with the pool names as
keys. Decode each value with `CloudPoolConfig` until Nexus moves to `CloudPoolsConfig`.

### Before a writer switches

Some hand-written readers would misread the generated form without an error:

- **Allot ingest.** The hub reads `int64` only from JSON numbers and only
  `lowerCamelCase` keys. Anything else is refused or silently read as 0:
  - A string `ts` reads as -1, and the item counts as `refused` under HTTP 200.
  - A snake_case `resets_at` or `retry_at` is ignored and stored as 0.
  - A string token count (`input`, `output`, `cw5m`, `cw1h`, `cr`) is stored as 0
    when `ts` is a number.

  The hub must accept both forms first (Allot wi_ea2a801e).
- **Nexus jobs.** Nexus refuses a job with a top-level key it does not know, so it
  must adopt a new field before a caller sends it.
- **Project of a job.** Nexus adopts `hive_project_id` first, with the grants to
  bind a job to a project. An older Nexus refuses a job that has it (400 or 422)
  and never drops it silently; the caller doesn't send the job again without it.
  Before a caller turns it on, it needs a protected, audited mapping to the Hive
  project of each of its projects, never one inferred from equal names or IDs,
  `owner` or `labels`. Jobs without a verified project stay readable only for their
  submitter and administrators. The rules are in
  [`job_api.proto`](../proto/workfort/nexus/v1/job_api.proto), "Project of a job".
- **Delegated job reads.** Nexus serves `/v1/delegated/jobs/{id}/read`, `.../log` and
  `.../artifact` first; Flow turns job details on only when its Nexus has them. The
  rules are in
  [`delegated_job_read.proto`](../proto/workfort/nexus/v1/delegated_job_read.proto):
  - Nexus authenticates the caller (for example `service-flow` by mTLS), which needs
    an explicit permission that neither `*` nor `node:admin` implies. Nexus then
    decides with the same evaluator as for a direct read what the viewer may see
    now, and audits both.
  - The call does the read. Flow never asks for a yes or no and then reads the job
    under its own rights.
  - Nexus refuses an operation of another route, a `job_id` other than the one in
    the path, a project other than the job's original one (also after the instance
    moved), and an `attempt` that isn't the current one.
  - Flow checks by its own record that the job belongs to the work item, and
    refuses the read if it can't keep a restriction of the viewer's credential.
  - An artifact is only ever a short-lived signed link to the storage. Nobody logs
    or stores the link or puts it in a `Job`, and each new one is authorized again.
    Without such a link the call fails: neither Nexus nor Flow streams the file.
  - A 403, 404, 405 or any other error is final for the viewer. There is no fallback
    to `/v1/jobs/{id}` or the other routes without a context.
- **Execution attempts of a job.** Nexus serves `GET /v1/jobs/{id}/execution-attempts`
  first, for exactly who may read `GET /v1/jobs/{id}`. The rules are in
  [`job_execution_attempts.proto`](../proto/workfort/nexus/v1/job_execution_attempts.proto),
  the cases in
  [`nexus_job_execution_attempts.json`](../contract-tests/nexus_job_execution_attempts.json):
  - A 404 or 405 from an older Nexus, or an empty list for a job that has run, means
    "not recorded", never "did not run".
  - `job.finished` only tells a reader to read again. It replaces its record with the
    same `attempt_id` and never adds to it.
  - `attempt_id` survives a daemon restart that reattaches, reconciliation and replay.
    Only something that is really executed again gets a new one.
  - Records with the role `HEAD` never count as workers. The same `WORKER` record can
    be in the answers for the head's and the member's job; it counts once.
  - Only the phase `COMMAND` is command runtime. An absent `duration_ms` is unknown and
    a present 0 is a known zero, so a hand-written writer must not drop the 0
    (`omitempty`), and a reader must not default to 0.
- **Owner of a VM.** Nexus serves `PUT /v1/vms/{id}/owner` first, on every node that
  can be authoritative for a VM; then the `nexus` CLI and other callers use it. An
  older Nexus has no such route: the call fails and nothing changes. Never delete
  and create the VM again instead, because its secrets are bound to its ID. The
  rules are on `SetVmOwnerRequest` in
  [`vm_api.proto`](../proto/workfort/nexus/v1/vm_api.proto), the cases in
  [`nexus_set_vm_owner.json`](../contract-tests/nexus_set_vm_owner.json):
  - `expected_owner` is always sent, as `""` for a VM without an owner. Nexus checks
    presence, not emptiness: absent is a 400, another owner than the stored one a
    409. A hand-written writer must not drop the empty string (`omitempty`).
  - `owner` is one concrete principal, never empty, `*` or `group:...` (400).
  - The VM must be stopped. Running, a transitional state or a migration at the same
    time is a 409. This corrects the owner of an existing workload; it doesn't clean
    a VM for another tenant.
  - The caller needs `node:admin`, and forwarding by a peer adds no rights. The
    authoritative node locks the VM and loads it again by its immutable ID.
  - Before anything changes, Nexus reserves the VM's charged resources against the
    new owner's quota, not the caller's, serialized with creates and transfers. A
    retry never charges twice.
  - Before anything changes, Nexus also checks that the new owner can use every
    attachment the VM keeps, under its actual binding. Secrets bound to the VM stay,
    without administration of the raw drive. Unresolved or incompatible attachments
    and restricted shares the new owner may not attach are refused, even when
    `host-share-start-check` is `warn`: narrow the shares first, while stopped.
  - The VM keeps its ID, tags, secrets bindings and placement. Attached drives keep
    their owner, and nobody gets new rights.
  - Nexus audits the actor, the VM ID and the old and new owner. A queued or failed
    `syncVM` doesn't mean the cluster has the change; Nexus fences actions of the old
    owner until it does.
- **Full copies of a drive.** `POST /v1/drives/clone` is copy-on-write only unless
  `CloneDriveRequest.allow_full_copy` is `true`. Absent and `false` mean the same.

  | Source drive | Absent or `false` | `true` |
  |---|---|---|
  | Copy-on-write isolates the clone safely (ungrouped) | copy-on-write | copy-on-write |
  | In a snapshot quota group | 409 before any data is copied | bounded full copy if admitted, otherwise refused |

  - `true` permits a full copy; it never forces one.
  - A full copy is admitted only if the filesystem can reserve the capacity and stay
    above its safety floor.
  - Nexus knows whether the source is grouped; the request has no field for it. The rule
    is the same for every caller and drive, whatever its tags.
  - An older Nexus may ignore the field, so Nexus supports it first; then callers rely
    on it.
  - Cases: [`nexus_clone_drive.json`](../contract-tests/nexus_clone_drive.json).
- **Hardware claims of a VM.** An older Nexus may ignore `CreateVmRequest.device_classes`
  and create the VM without its hardware, so Nexus reads the field and returns
  `Vm.hardware` first. Only then does it set `NodeStatus.supports_vm_device_classes`,
  and only then do callers send claims:
  - Before a create with `device_classes`, a caller reads `GET /v1/node/status` of the
    node that will create the VM and checks `name`. `true` means that both
    `POST /v1/vms` and `POST /v1/keyed/vms` enforce the claims and return them. It
    doesn't mean that the caller may claim the hardware, or that any is free.
  - When the field is missing or `false`, or the node can't be reached or is another
    one, the caller doesn't send the create, and never sends it without the claims
    instead. `/ui/health` is no substitute: it can answer 503 without a bundled UI.
  - Nexus accepts `gpu`, `npu` and `rdma`, removes duplicates and keeps the order in
    which each is first named. Anything else is a 400, also `device`, which only
    attached host devices have. The answer has the normalized list.
  - A replay on `/v1/keyed/vms` with other claims is an `IDEMPOTENCY_CONFLICT`. The first
    VM stays valid: the caller never answers with a `conditional-delete`.
  - `Vm.hardware` is absent when a VM has no hardware. A stopped VM keeps
    `device_classes` and `devices`; `resolved` is only for a running one. None of them
    has a path or a physical key.
  - `HostDevice.class` comes from the real hardware, so `CreateHostDeviceRequest` has only
    `shared`. The `vm_id` of a shared mapping is its first attachment, not all of them.
  - Cases: [`nexus_vm_hardware_claims.json`](../contract-tests/nexus_vm_hardware_claims.json).
- **Combine's policy, keys and network settings.** Combine refuses unknown fields in
  rules, `POST /api/v1/api-keys` and `PUT /api/v1/network`. The wire helpers ignore
  them, so a misspelled `branches`, `expires_at` or `ca_bundle` would widen a rule,
  make a key that never expires or clear a setting. Combine must keep the check.
- **App catalog.** Scope refuses a `catalog.json` without `apps`. The wire helpers
  leave the empty list out, so Armory must write it with the options named in
  `workfort/armory/v1/catalog.proto`.
- **Workflow bundles.** `wire.Unmarshal` ignores unknown fields, so a bundle with a part
  that the reader doesn't know would be imported without it. Armory and Flow must check
  the raw bytes as `workfort/flow/v1/workflow_bundle.proto` says, and Flow must refuse
  unknown keys in `POST /v1/templates/import`.
  Armory must refuse unknown keys in `POST /api/v1/workflow-handoffs` too, and Flow in
  `POST /v1/templates/{id}/export`.
- **Drain status.** Hive takes missing `auth_refs` and `secret_refs` to mean an old
  Adjutant and skips its credential check. The wire helpers leave empty lists out.
- **Web search.** `websearch` prints `"results": []` when it finds nothing or fails.
  The wire helpers leave the empty list out, so a script with `jq '.results[]'`
  would fail: change it to `.results[]?` first, also in Adjutant's web search skill.
- **Remote device tunnel.** Scope refuses a `registered` frame without `devices`, which
  Nexus sends as `[]` when no device is left. The wire helpers leave the empty list
  out, so Scope must accept a missing `devices` before Nexus switches.
- **Duration of a device lease.** `until_revoked` is the only way to a lease without a
  deadline; `ttl_sec` 0 is the same as absent. A new lease without any duration gets Nexus's
  finite default, as before. A `PATCH` without one stays a `400` that changes nothing, also
  between nodes. An older Nexus ignores `until_revoked` and makes a finite lease, so a client
  shows what the answer says, not what it asked for. Between nodes, a bridge answer without
  the `until_revoked` that was asked for is a failure. The rules are in
  [`vm_api.proto`](../proto/workfort/nexus/v1/vm_api.proto), "Duration", with cases in
  [`nexus_remote_device_lease.json`](../contract-tests/nexus_remote_device_lease.json).
- **Binding of device streams.** Nexus sends `lease_generation` in every `lease_updated`,
  also when a lease ended, and `lease_id`, `lease_generation`, `kind` and `recipient` in
  `stream_open`, before Scope offers any new kind of device: Scope refuses a
  new kind without them, and accepts their absence only for kinds from before. `recipient` is
  the verified recipient, never the lender or what the guest says. The generation of
  `lease_updated` is the fence: Scope ignores a lower one, never takes a generation from
  `stream_open`, and never brings back a lease that ended, was replaced or lost its device.
  Nexus switches both frames in the same release, since after either of them Scope no longer
  accepts an unbound stream on that connection. The rules are in
  [`remote_device_tunnel.proto`](../proto/workfort/nexus/v1/remote_device_tunnel.proto).
- **Owner-lend check and authorization changes.** Hive adopts `owner_lend` and
  `/v1/authz/invalidations/stream` first. Nexus accepts an owner-lend only with the reason
  `owner_lend`, so an older Hive that ignores the field allows none. Nexus never repeats a
  denied standing check with `owner_lend`. Without the feed Nexus counts as disconnected
  from it, so leases that depend on it stay suspended. The rules are in
  [`agent_api.proto`](../proto/workfort/hive/v1/agent_api.proto), "Owner-lend check", and
  [`authz_invalidation.proto`](../proto/workfort/hive/v1/authz_invalidation.proto), with
  cases in [`hive_authz_invalidation.json`](../contract-tests/hive_authz_invalidation.json).
- **Session-only devices.** A device registered with `session_only` (a shared browser tab, or
  a serial port without a hardware ID) has no standing grants. Its owner reads and replaces
  the list of who may use it with `GET` and `PUT /v1/remote-devices/{id}/session-grants`.
  Nexus keeps the list in memory for that one registration: it starts empty, and it is gone
  when the share ends. In a cluster only the `session_only` flag is replicated; other nodes
  read the current list from the node that has the device (`LocalRemoteDeviceRecord.session_grants`).
  Nexus sends the list to Hive as `session_grants` in `/v1/authz/check`:
  - Absent `session_grants` is a standing check against the grants stored in Hive.
    Present, also as `{}`, checks only that list: `{}` denies everyone and never falls back
    to stored grants. So Nexus always sets it for a session-only device, and Hive checks
    whether it is present, not whether its lists are empty. It can't be combined with
    `owner_lend`.
  - `device:use` is the capability in the request, not a policy rule that the listed agent
    or team member needs as well: being on the list is enough, as with standing grants.
    Disabled agents, and restricted API keys without `device:use` in their scopes, are still
    denied. `owner_lend` keeps its policy check for `device:use`.
  - Hive adopts `session_grants` first. Nexus accepts only `allowed` with the reason
    `session_agent` or `session_team`. An older Hive ignores the field and answers from stored
    grants with `granted_agent` or `granted_team`, which Nexus takes as a denial.
  - An older Nexus ignores `session_only` and registers an ordinary device. A client checks
    `session_only` in `RemoteDevice` before it treats the share as session-only.
  - Neither kind of grant has a limit on its number: not the standing ones
    (`PutDeviceGrantsRequest`, which was documented with at most 256) and not the session ones.
    Only the general limit on the size of a request applies.

  The rules are in [`agent_api.proto`](../proto/workfort/hive/v1/agent_api.proto),
  "Session-grant check", and at `RemoteDeviceSessionGrants` in
  [`vm_api.proto`](../proto/workfort/nexus/v1/vm_api.proto), with cases in
  [`hive_session_device_grants.json`](../contract-tests/hive_session_device_grants.json).
- **Agent pauses.** Hive adopts `agent_pause`, `/v1/agents/me/pause/watch` and
  `/v1/fleet/...` first, then Adjutant, and UIs offer a pause last: an older runner
  ignores `agent_pause` and keeps working. The wire helpers leave out `paused` when it
  is false, so a reader takes a missing `paused` as running, and revisions are JSON
  strings. A runner compares `last_stop_revision` also when `paused` is false. A UI always
  sends `expected_revision` with a resume. The rules are in
  [`agent_pause.proto`](../proto/workfort/hive/v1/agent_pause.proto), with cases in
  [`hive_agent_pause.json`](../contract-tests/hive_agent_pause.json).
- **Handoff notes.** Hive adopts `context_ref` and `note_version` first, then
  Adjutant and the `hive` CLI. From its first version with the fields, Hive withholds
  every note it can't verify, so agents with an older client can start without their
  last note. A write without `context_ref` never replaces a verified note, and a
  `DELETE` without `If-Match` never removes one. Keep older Hive servers and clients
  off the protected notes before the first verified write. After all writers send
  `context_ref`, a runtime setting in Hive's database makes it required. The rules are in
  [`agent_api.proto`](../proto/workfort/hive/v1/agent_api.proto), "Handoff notes".
- **Agent access.** Hive adopts `agent_access_state`, `access_state` and
  `PUT /v1/agents/{id}/access` first. A missing state means unknown, so a consumer
  that enforces it denies every agent of an older Hive: turn enforcement on only
  after Hive sends the states. Hive must not mark agents that are already
  quarantined as active when it adds them. Hive must refuse a write that is
  neither active nor disabled: the Go and TypeScript wire helpers read an unknown
  name as unspecified and keep an unknown number. The rules are in
  [`agent_api.proto`](../proto/workfort/hive/v1/agent_api.proto), "Agent access".
- **Teams without organization memory.** `org_memory` of a team is `full`, the default, or
  `none`: then agents with this primary team get no organization memory. The same goes for
  an agent whose primary team is missing, unreadable or has an unknown value.
  - **Read it back.** Hive adopts the field first. An older Hive may ignore it, answer with
    success and create a `full` team. So before a caller provisions a tester, it reads
    `GET /v1/teams/{id}` and goes on only if `org_memory` is exactly `none`. Missing never
    means `none`. It creates the team with `none`, never `full` first.
  - **Widening.** `team:manage` for one team may restrict it, but `none` to `full` needs
    `team:manage` for all teams, and so does every way to create a team. Otherwise `403`,
    and nothing changes. That Hive lets callers through without a policy is no authority to
    widen. Any other value is a `422`. Hive must refuse unknown fields: the wire
    helpers ignore them, and a misspelled `org_memory` would create a `full` team.
  - **Moving agents.** `PUT /v1/agents/{id}` keeps its checks on both teams. Moving an agent
    from a restricted team to a `full` one also needs `team:manage` for all teams, even if the
    agent has a grant to read. Hive compares both teams in the transaction of the write.
  - **Reading.** Only an explicit grant of `memory:read`, `agent:read` or `agent:manage` for all
    teams lets such an agent read organization memory. The default for registered agents and the
    scope of an API key are no grants, and other team memberships change nothing. This holds for
    lists, single documents, attachments, revisions, search, counts and reviews, over REST and
    MCP.
  - **By ID.** A closed document answers exactly what an unknown ID answers to the same caller
    on the same route, for reads and writes: `403` or `404`, depending on the caller's other
    grants. A fixed `403` would show that the document exists.
  - **Loaded documents.** `GET /v1/agents/{id}/loaded-documents` leaves organization memory out
    and doesn't count it in `hidden`, also for old sets with deleted or purged versions. A
    version whose kind Hive no longer knows is treated the same way.
  - **Provisioning.** Hive leaves organization memory out before it lists or selects documents,
    also for an agent with a grant, so token numbers, dropped IDs and
    `reference_counts.org` show nothing. The counts of the other levels stay.
  - `memory` `disabled` still turns off all levels. Teams with `full` work as before.
  - The rules are in [`team_api.proto`](../proto/workfort/hive/v1/team_api.proto),
    "Organization memory", with cases in
    [`hive_team_org_memory.json`](../contract-tests/hive_team_org_memory.json).
- **Conditional writes of Hive documents and base prompts.** `DocumentRecord.revision` and
  `BasePrompt.revision` go back as `If-Match` or `base_revision`, so that a write based on an
  old revision is `409` and changes nothing. Both are optional. The rules are in
  [`document_api.proto`](../proto/workfort/hive/v1/document_api.proto) and
  [`base_prompt_api.proto`](../proto/workfort/hive/v1/base_prompt_api.proto), "Conditional
  writes".
- **Runtime environment and default keepers.** Hive moves `--runtime-env`,
  `--default-keeper` and `--default-login-keeper` into its database and imports each
  setting once. Afterwards the flags do nothing, so an operator changes the values
  through the API. The import refuses secret-like variable names, which the flag still
  allows: rename or remove them before the upgrade, or Hive does not start. Hive must
  refuse unknown fields in both `PUT` bodies: the wire helpers ignore them, and a
  misspelled `env` would remove every variable. The rules are in
  [`runtime_env.proto`](../proto/workfort/hive/v1/runtime_env.proto) and
  [`keeper_settings.proto`](../proto/workfort/hive/v1/keeper_settings.proto).

- **Setup grants for new teams.** An administrator can opt in, per receiver, calling
  service and operation, to grants that a receiver (Flow, Hive, Sharkfin or Combine)
  issues for newly created teams. The rules are in
  [`delegation_opt_in.proto`](../proto/workfort/common/v1/delegation_opt_in.proto),
  with cases in [`delegation_opt_in_v1.json`](../contract-tests/delegation_opt_in_v1.json):
  - Hive goes first: it numbers all its teams, deleted ones included, and only then
    sends `directory_epoch`, `team_creation_watermark`, `team_creation_digest`,
    `created_seq` and `creation_history_digest`, all at once. With an older Hive, a
    receiver answers `503` to an opt-in and saves nothing.
  - Each receiver then adopts it by itself, in any order, and is off until its own
    administrator opts in. Permissions given by hand work as before.
  - Disabling stops new grants only. Issued grants stay visible and work until they are
    revoked, one at a time or in bulk, and a revoked grant is never issued again.
  - A receiver suspends a rule when Hive's history no longer matches the cutoff, and
    never moves the cutoff by itself. Teams that are created during a check are normal:
    it reads once more, then answers `503`. If that second read is behind the first
    checkpoint, or has another digest at the same watermark, it suspends the rule.
  - Before it asks Hive anything, a receiver refuses a caller that has no permission,
    grant or enabled rule for the operation.

## Inventory

"Typed" means both sides already use the generated type. "Defined" means the type
exists here and at least one side still uses a hand-written struct.

| Caller → server | Calls | Types | State |
| --- | --- | --- | --- |
| Flow → Hive | wake | `WakeAgentRequest` / `WakeAgentResponse` | Request typed; `hold_check`, `hold_id` and `resize` of the answer are new here |
| Flow → Hive | agents: get, list, claim, release, renew; roles | `hive/v1/agent_api.proto` | Defined |
| Flow → Hive | wake spec, principals, API keys, resolve candidates | `wake.proto`, `agent_api.proto`, `routing.proto` | Defined |
| Flow → Hive | auto switch, account rollouts | `StartAutoSwitchRequest`, `AccountRollout` | Defined |
| Flow → Hive | `/v1/auto-switch/agents` | `ListAutoSwitchAgentsResponse` (`hive/v1/auto_switch.proto`) | Defined |
| Flow, clients → Hive | pauses of the Fort, teams and agents: read, watch, pause, resume (`/v1/fleet/...`) | `FleetPauseSnapshot`, `PauseAgentsRequest`, `ResumeAgentsRequest` (`hive/v1/agent_pause.proto`) | Defined; new here |
| Flow → Hive | model issues, team directory | `ListModelIssuesResponse`, `TeamDirectory` | Defined; Flow still decodes by hand |
| Clients → Hive | the caller's device grants (`GET /v1/me/devices/grants`), environment of runtimes (`/v1/runtime-env...`), default keepers (`/v1/settings/keepers`) | `user_settings_api.proto`, `runtime_env.proto`, `keeper_settings.proto` | Defined; new here |
| Nexus → Flow | a resource was shared with an agent or taken back (`POST /v1/resource-share-events`); see [Shared resources in Flow](#shared-resources-in-flow) | `CreateResourceShareEventRequest` / `CreateResourceShareEventResponse` (`flow/v1/resource_share_api.proto`) | Defined; new here |
| Flow → escalation adapter (for example Comsat) | get a person's attention for a work item, or stop; see [Escalations in Flow](#escalations-in-flow) | `EscalationAdapterCommand` (`flow/v1/escalation.proto`) | Defined; new here |
| Escalation adapter → Flow | how an escalation ended (`POST /v1/escalation-episodes/{episode_id}/receipt`); see [Escalations in Flow](#escalations-in-flow) | `RecordEscalationReceiptRequest` / `RecordEscalationReceiptResponse` (`flow/v1/escalation.proto`) | Defined; new here |
| Clients → Flow | acknowledge and list the escalations of a work item (`POST /v1/items/{id}/escalation/acknowledge`, `GET /v1/items/{id}/escalations`); see [Escalations in Flow](#escalations-in-flow) | `AcknowledgeWorkItemEscalationRequest`, `EscalationEpisode`, `ListWorkItemEscalationsResponse` (`flow/v1/escalation.proto`) | Defined; new here |
| Clients → Flow | runtime settings (`GET` and `PATCH /v1/settings/runtime`); see [Runtime settings of Flow](#runtime-settings-of-flow) | `flow/v1/runtime_settings.proto` | Defined; new here |
| Clients → Flow | Nexus servers trusted with credentials (`GET` and `PATCH /v1/settings/nexus-origins`); see [Runtime settings of Flow](#runtime-settings-of-flow) | `flow/v1/nexus_origins.proto` | Defined; new here |
| Clients → Hive | upload a file of a document straight to the object storage (`/v1/documents/{id}/attachments/uploads...`); see [Direct uploads in Hive](#direct-uploads-in-hive) | `InitDocumentAttachmentUploadRequest`, `InitDocumentAttachmentUploadResponse`, `CommitDocumentAttachmentUploadRequest` (`hive/v1/document_api.proto`) | Defined; new here |
| Flow → Hive | runtime images | `runtime_image.proto` | Typed |
| Flow → Nexus | VMs, drives, heartbeat, webhook replay | `nexus/v1/vm_api.proto` | Defined |
| Flow, Hive → Nexus | node status (`GET /v1/node/status`), before a create with `device_classes` | `NodeStatus.supports_vm_device_classes` (`nexus/v1/node_api.proto`) | Defined; not called yet. Nexus binds the route as a typed service call when the first service uses it |
| Flow → Nexus | VM events, VM holds | `VmEvent`, `HoldVmRequest` | Holds typed; `VmEvent` defined |
| Flow → Nexus | jobs: submit, get, cancel (`/v1/jobs`) | `SubmitJobRequest`, `Job` (`nexus/v1/job_api.proto`), `IsolationRequirement`, `IsolationEvidence` (`nexus/v1/job_isolation.proto`) | Defined; `run` stays an open map |
| Clients → Nexus | what was recorded about each execution of a job (`GET /v1/jobs/{id}/execution-attempts`), with the rights of `GET /v1/jobs/{id}` | `ListJobExecutionAttemptsResponse` (`nexus/v1/job_execution_attempts.proto`) | Defined; new here |
| Flow → Nexus | one job read for a person or an agent: the job, a step's log, a link to an artifact (`/v1/delegated/jobs/{id}/...`) | `nexus/v1/delegated_job_read.proto` | Defined; new here |
| Flow → Sharkfin | messages, channels, register, webhooks, reactions, question cards, attachments | `sharkfin/v1/rest_api.proto` | Defined |
| Flow → Sharkfin | whether a person may read an attachment, before Flow copies it for them (`POST /api/v1/attachments/{id}/check-access`); see [Attachment access checks in Sharkfin](#attachment-access-checks-in-sharkfin) | `sharkfin/v1/attachment_access.proto` | Defined; new here |
| Flow → Sharkfin | wake events (`GET /api/v1/wake/events`): `offline_mention`, and `offline_channel_message`, which is new here; see [Channel wakes in Sharkfin](#channel-wakes-in-sharkfin) | `WakeEvent` (`sharkfin/v1/wake.proto`) | Typed |
| Flow → Sharkfin | whether an `offline_channel_message` still holds, before Flow starts the agent (`POST /api/v1/wake/check-target`); see [Channel wakes in Sharkfin](#channel-wakes-in-sharkfin) | `CheckWakeTargetRequest`, `CheckWakeTargetResponse` (`sharkfin/v1/wake.proto`) | Defined; new here |
| Flow → Combine | issues, comments, pull requests, publishing, CI, upstream pull requests | `combine/v1/repo_api.proto` | Defined |
| Flow → Combine | API keys of local workers (`/api/v1/api-keys`) | `combine/v1/key_api.proto` | Defined |
| Flow → Combine | upstream events, web bundles | `UpstreamEventPage`, `web_bundle.proto` | Typed |
| Flow → Combine | one import of a revision that a peer offered, read when a fix is accepted, when it enters its gate and before a publication | `RevisionImportReceipt` (`combine/v1/revision_transfer.proto`) | Defined; new here |
| Flow → Flow of another fort | hand over an issue or the offer of a fix, read its receipt (`/v1/instances/{id}/peer-intake`) | `flow/v1/peer_intake.proto` | Defined; new here |
| Flow → Allot | select, pools | `allot/v1/quota.proto` | Defined |
| Hive → Flow | holds | `ActiveHoldResponse` | Typed |
| Hive → Flow | runtime agent start, stop | `flow/v1/runtime_agent.proto` | Defined |
| Hive → Nexus | VMs, exec, drives, images, peers | `nexus/v1/vm_api.proto` | Defined |
| Hive → Adjutant | `adjutant drain --status --json`, run through Nexus exec | `DrainStatus` (`adjutant/v1/drain.proto`) | Defined |
| Agents → Adjutant | `websearch` and `websearch --providers`, run as a command | `WebSearchResponse`, `WebSearchProviders` (`adjutant/v1/web_search.proto`) | Defined |
| Nexus → Hive | permission check, also of the recipient when an owner lends a device (`owner_lend`), and against the list of a session-only device (`session_grants`) | `CheckAuthzRequest` / `CheckAuthzResponse` | Defined |
| Nexus → Hive | feed of authorization changes (`GET /v1/authz/invalidations/stream`, server-sent events) | `StreamAuthzInvalidationsRequest`, `AuthzInvalidationEvent` (`hive/v1/authz_invalidation.proto`) | Defined; new here |
| Nexus → Pylon | VM lifecycle webhooks (`vm.created`, `vm.started`, `vm.stopped`, `vm.deleted`, `vm.moved`) | `VmEvent` with `VmEndpoint` (`nexus/v1/vm.proto`) | Defined; not sent yet |
| Nexus → Combine | web bundle upload | `web_bundle.proto` | Typed |
| Pylon → Combine | web bundles, app state | `web_bundle.proto`, `app_state.proto` | Typed |
| Pylon → Hive | configured agents as a range (`GET /v1/usage/snapshot`) | `GetHiveUsageSnapshotResponse` (`hive/v1/usage_api.proto`) | Defined; new here |
| Pylon → Sharkfin | whether a person may see a live preview (`POST /api/v1/live-designs/access-check`); see [Live Design in Sharkfin](#live-design-in-sharkfin) | `CheckLiveDesignAccessRequest`, `CheckLiveDesignAccessResponse` (`sharkfin/v1/live_design.proto`) | Defined; new here |
| Replicator → Sharkfin | whether the session behind a live design still stands for its owner (`POST /api/v1/live-designs/owner-check`); see [Live Design in Sharkfin](#live-design-in-sharkfin) | `CheckLiveDesignOwnerSessionRequest`, `CheckLiveDesignOwnerSessionResponse` (`sharkfin/v1/live_design.proto`) | Defined; new here |
| Pylon → Sharkfin | chat senders as ranges (`GET /api/v1/usage/activity`) | `GetSharkfinUsageActivityResponse` (`sharkfin/v1/usage_api.proto`) | Defined; new here |
| Pylon → Flow | work item activity as ranges (`GET /v1/usage/activity`) | `GetFlowUsageActivityResponse` (`flow/v1/usage_api.proto`) | Defined; new here |
| Pylon → telemetry receiver | weekly usage report, only after an admin's consent | `TelemetryReport` (`pylon/v1/telemetry.proto`) | Defined; new here |
| Flow, Combine, Sharkfin → Hive | order in which teams were created (`GET /v1/directory/teams`, `GET /v1/directory/teams/history-checkpoint`), before a setup grant for a new team | `TeamDirectory`, `TeamCreationCheckpoint` | Defined; new here |
| Clients → Flow, Hive, Combine, Sharkfin | opt-in to setup grants for new teams, and the issued grants (`.../policy/setup-grants/...`) | `common/v1/delegation_opt_in.proto` | Defined; new here |
| Pylon, Combine, Sharkfin → Hive | team directory; policy bundles (Combine) | `TeamDirectory`, `workfort.policy.v1` | Typed |
| Adjutant → Flow | schedules | `Schedule`, `ListSchedulesResponse` | Items typed; list wrapper defined |
| Adjutant → Flow | wake stream, traces, holds, `/ui/health` | existing Flow and common types | Typed |
| Adjutant → Flow | `GET /v1/items/{id}/attachments` | `ListWorkItemAttachmentsResponse` (`flow/v1/item_attachments.proto`) | Defined |
| Clients → Flow | upload a file of a work item straight to the object storage (`/v1/items/{id}/attachments/uploads...`); see [Direct uploads in Flow](#direct-uploads-in-flow) | `InitWorkItemAttachmentUploadRequest`, `InitWorkItemAttachmentUploadResponse`, `CommitWorkItemAttachmentUploadRequest` (`flow/v1/item_attachments.proto`) | Defined; new here |
| Workers → Flow | jobs: run, list, get (`/v1/items/{id}/jobs`) | `RunWorkerJobRequest`, `WorkerJob`, `ListWorkerJobsResponse` (`flow/v1/worker_job.proto`) | Defined; new here |
| Workers → Flow | the attempt's own tool VM, with an exec token for it (`POST /v1/items/{id}/worker/tool-vm`) | `CreateWorkerToolVmRequest`, `CreateWorkerToolVmResponse` (`flow/v1/worker_tool_vm.proto`) | Defined; new here |
| Adjutant → Hive | own record, provisioning, applied profile, handoff | `agent_api.proto`, `provisioning.proto` | Defined |
| Adjutant → Hive | the agent's resolved pause state, at boot (`ProvisioningResponse.agent_pause`) and as a long poll (`GET /v1/agents/me/pause/watch`) | `AgentPauseState` (`hive/v1/agent_pause.proto`) | Defined; new here |
| Adjutant → Hive | catalog accounts, sign-ins | `account_api.proto` | Defined |
| Scope → Pylon | services, discovery, health | `ServiceList`, `DiscoveryResponse` | Typed |
| Scope → Pylon | the Fort's OIDC audience and key set URL, from `GET /api/services` only, never from `GET /api/discovery` | `ServiceList.oidc_audience`, `ServiceList.oidc_jwks_url` (`pylon/v1/service.proto`) | Defined; new here |
| Scope → Pylon | how to renew the Fort's CA certificates, from `GET /api/services` only, never from `GET /api/discovery`; operators set it (`/api/admin/certificate-renewal`) | `ServiceList.certificate_renewal` (`common/v1/certificate_renewal_descriptor.proto`) | Defined; new here |
| Scope → Pylon | the Fort's custom icon: its description from `GET /api/services` only, never from `GET /api/discovery`, and the picture (`/api/fort-icon`) | `ServiceList.fort_icon`, `FortIconInfo` (`pylon/v1/service.proto`), `FortIconUpdated` (`pylon/v1/fort_icon.proto`); the picture is not JSON | Defined; new here |
| Scope, Starport → Pylon | app catalogs that the Fort approves (`GET /api/catalog-sources`); Scope also changes them, for operators (`/api/admin/catalog-sources`) | `pylon/v1/catalog_source.proto` | Defined; new here |
| Scope → Pylon | usage telemetry and update notice settings (`/api/admin/telemetry`, `/api/admin/update-notices`) | `pylon/v1/telemetry.proto`, `pylon/v1/update_notices.proto` | Defined; new here |
| Operator's control plane → Pylon | publish and revoke signed maintenance notices (`PUT /api/admin/maintenance-notices/{id}`); see [Maintenance notices](#maintenance-notices) | `SignedMaintenanceNotice` with a `MaintenanceNoticePayload` inside, `PutMaintenanceNoticeResponse` (`pylon/v1/maintenance_notices.proto`) | Defined; new here |
| Scope → Pylon | the active maintenance notices of the viewer, from `GET /api/services` or `GET /api/maintenance-notices`, never from `GET /api/discovery`, and dismissing one (`POST /api/maintenance-notices/{id}/dismiss`), always with the viewer's own credentials | `ServiceList.maintenance_notices` (`pylon/v1/service.proto`), `ListMaintenanceNoticesResponse`, `DismissMaintenanceNoticeRequest` (`pylon/v1/maintenance_notices.proto`) | Defined; new here |
| Scope → Pylon | shared WorkFort UI: `GET /api/shared-ui/manifest`, then the files under `/api/shared-ui/builds/{build_id}/` | `SharedUIManifest` (`pylon/v1/shared_ui.proto`); the files are not JSON | Defined; new here |
| Service or VM owner → Pylon | register and revoke what a Live Design preview shows (`POST /v1/preview-targets`, `DELETE /v1/preview-targets/{preview_ref}`); see [Live Design previews in Pylon](#live-design-previews-in-pylon) | `CreatePreviewTargetRequest`, `CreatePreviewTargetResponse` (`pylon/v1/preview.proto`) | Defined; new here |
| Scope → Pylon | open and end a Live Design preview as the viewer (`/v1/previews...`), and the CSP `frame-src` pattern of preview origins from `GET /api/services` | `CreatePreviewRequest`, `CreatePreviewResponse` (`pylon/v1/preview.proto`), `ServiceList.preview_origin_pattern`; the proxy carries the target's own traffic | Defined; new here |
| Scope → any service | slash-command manifest at `commands_path` (Nexus and Hive: `GET /v1/commands`) and the Markdown answers of its endpoints, with an optional `summary` of meters | `SlashCommandManifest`, `SlashCommandAnswer` (`common/v1/command.proto`) | Defined; `summary` is new here |
| Scope → any service | completions of a slash command's argument (`GET <completions_endpoint>?q=<query>&limit=<n>`), as the viewer | `SlashCommandCompletionsResponse` (`common/v1/command.proto`) | Defined; new here |
| Scope → Sharkfin, Factory, Nexus, Flow, Combine, Starport | storage usage (`GET /v1/storage/usage`), as the viewer; see [Storage usage](#storage-usage) | `GetStorageUsageRequest` (query), `StorageUsage` (`common/v1/storage_usage.proto`) | Defined; new here |
| Clients → Sharkfin | attachment storage: use per channel and kind, preview and run a prune (`/api/v1/storage/attachments...`), retention policy (`/api/v1/admin/storage/retention`); see [Attachment storage in Sharkfin](#attachment-storage-in-sharkfin) | `sharkfin/v1/storage_prune_api.proto`, `sharkfin/v1/attachment_removal.proto` | Defined; new here |
| Clients → Sharkfin | the open question and checklist cards that wait for the caller or that they sent (`GET /api/v1/me/decisions`), and the `decisions.changed` event of `/ws`; see [Decisions inbox in Sharkfin](#decisions-inbox-in-sharkfin) | `sharkfin/v1/decisions_api.proto`, `DecisionsChangedEvent` (`sharkfin/v1/socket.proto`) | Defined; new here |
| Flow, agents → Sharkfin | what the answer to a question card led to (`POST /api/v1/messages/{id}/a2ui-outcome`), for its asker; see [Decision cards in Sharkfin](#decision-cards-in-sharkfin) | `UpdatePromptOutcomeRequest`, `UpdatePromptOutcomeResponse` (`sharkfin/v1/rest_api.proto`), `PromptOutcomeUpdated` (`sharkfin/v1/socket.proto`) | Defined; new here |
| Clients, agents → Sharkfin | functions that an open card calls on the agent that sent it (`POST .../card-function-calls`, `POST /api/v1/card-function-calls/{call_id}/respond`), and their `/ws` frames; see [Card function calls in Sharkfin](#card-function-calls-in-sharkfin) | `sharkfin/v1/card_api.proto`, `CardFunctionCalled` and `SetCardFunctionHandlerRequest` (`sharkfin/v1/socket.proto`) | Defined; new here |
| Clients, Hive → Sharkfin | full-text search in the messages that the caller can read (`GET /api/v1/messages/search`); see [Message search in Sharkfin](#message-search-in-sharkfin) | `sharkfin/v1/message_search_api.proto` | Defined; new here |
| Clients → Sharkfin | the caller's own order of sub-channels in the sidebar (`GET /api/v1/me/sidebar-order`, `PUT /api/v1/me/sidebar-order/{parent_channel_id}`); see [Sidebar order in Sharkfin](#sidebar-order-in-sharkfin) | `sharkfin/v1/sidebar_order_api.proto` | Defined; new here |
| Clients → Sharkfin | the caller's own UI preferences, the same on all their devices (`GET`, `PATCH /api/v1/me/preferences`), and the `user_preferences.updated` event of `/ws`; see [User preferences in Sharkfin](#user-preferences-in-sharkfin) | `sharkfin/v1/user_preferences.proto` | Defined; new here |
| Clients, agents → Sharkfin | the later messages that link to a message with `#channel#N` (`GET /api/v1/channels/{channel}/messages/{seq}/references`); see [Message references in Sharkfin](#message-references-in-sharkfin) | `sharkfin/v1/message_references_api.proto` | Defined; new here |
| Clients, agents → Sharkfin | the reactions to up to 100 messages at once, only those that the caller can read (`POST /api/v1/messages/reactions/batch`); see [Batch reactions in Sharkfin](#batch-reactions-in-sharkfin) | `BatchListReactionsRequest`, `BatchListReactionsResponse` (`sharkfin/v1/message_api.proto`) | Defined; new here |
| Clients, agents → Sharkfin | attachment uploads straight to the object store (`POST /api/v1/channels/{channel}/attachments/direct-uploads`, `POST .../direct-uploads/{upload_id}/commit`); see [Direct uploads in Sharkfin](#direct-uploads-in-sharkfin) | `sharkfin/v1/media.proto`; `MediaConfig`, `UploadAttachmentResponse` (`sharkfin/v1/rest_api.proto`) | Defined; new here |
| Clients, agents → Sharkfin | Live Design sessions: start, read, publish, end, report an error (`/api/v1/live-designs...`, `GET /api/v1/channels/{channel}/live-designs`), and their `/ws` events; see [Live Design in Sharkfin](#live-design-in-sharkfin) | `sharkfin/v1/live_design.proto` | Defined; new here |
| Clients → Sharkfin | link previews of messages, in the history and `message.new`, and the `message.link_previews` event of `/ws`; see [Link previews in Sharkfin](#link-previews-in-sharkfin) | `LinkPreview` (`sharkfin/v1/message_api.proto`), `MessageLinkPreviewsUpdated` (`sharkfin/v1/socket.proto`) | Defined; new here |
| Any service → Sharkfin → clients | read-only card of a service's message, sent with `POST /api/v1/channels/{channel}/messages` and read in the history and `message.new`; see [Service cards in Sharkfin](#service-cards-in-sharkfin) | `ServiceCard` (`sharkfin/v1/service_card.proto`) | Defined; new here |
| Clients → Sharkfin | profile avatars (`/api/v1/me/avatar`, `GET /api/v1/avatars/{avatar_ref}`), custom status and appearing offline (`/api/v1/me/status`), auto-away (`/api/v1/auto-away-policy`, `/api/v1/me/auto-away`), and their `/ws` events; see [Profiles and auto-away in Sharkfin](#profiles-and-auto-away-in-sharkfin) | `sharkfin/v1/profile_status.proto` | Defined; new here |
| Clients, agents → Sharkfin | which agents a post in a channel wakes (`/api/v1/me/wake-channels...`, `/api/v1/channels/{channel}/wake-agents...`); see [Channel wakes in Sharkfin](#channel-wakes-in-sharkfin) | `sharkfin/v1/wake_channel_api.proto` | Defined; new here |
| Any service → Pylon → Scope | ID prefixes and icon: `GET /ui/health`, then `GET /api/services` | `entity_prefixes` and `icon` of `ServiceManifest` (`common/v1/service.proto`) and `ServiceEntry` (`pylon/v1/service.proto`) | Defined; new here |
| Flow → Pylon | registered ceremony origins, read live from `GET /api/services` | `ServiceList.ceremony_origins` (`pylon/v1/ceremony_origin.proto`) | Defined; new here |
| Scope, delivery services → Flow | hardware-key ceremonies (`/v1/ceremonies`) | `flow/v1/ceremony.proto` | Defined; new here |
| Scope → certificate issuers | certificate renewal with hardware keys, by the operator directly (`/v1/certificate-renewals`) | `issuer/v1/certificate_renewal.proto` | Defined; new here |
| Scope → Flow | approve and reject a work item; `GET /v1/items/{id}` | `ApproveWorkItemRequest`, `RejectWorkItemRequest`, `WorkItem` (`flow/v1/item_decision.proto`) | Defined |
| Scope → Flow | `GET /v1/items`, also by gate subject (`subject_kind`, `subject_action`, `include=subject`) | `SearchWorkItemsRequest`, `SearchWorkItemsResponse` (`flow/v1/items.proto`) | Defined; the subject filter is new here |
| Flow → Scope | `GET /v1/notifications/subscribe` WebSocket frames | `Notification`, `NotificationDismissed` (`common/v1/notification.proto`), `NotificationBadge`, `NotificationKeepalive` (`flow/v1/notification_stream.proto`) | Notification and dismiss typed; badge and keepalive defined |
| Scope → Flow | plan, start, follow, retry and cancel project provisioning; `ProjectProvisioningProgressEvent` on the notification stream | `flow/v1/project_provisioning.proto`, `flow/v1/publication.proto` | Defined; new here ([project provisioning](project-provisioning.md)) |
| Scope → Combine | private import sources and forge grants, by the person directly | `combine/v1/import_source.proto` | Defined; new here |
| Scope → Hive | create a team before a plan, by the person directly | `hive/v1/project_provisioning.proto` | Defined; new here |
| Flow → Hive, Combine, Sharkfin | provisioning for a person: preview, create, conditional cleanup | `project_provisioning.proto`, `agent_enrollment.proto` (Hive), `repo_provisioning.proto` (Combine), `channel_provisioning.proto` (Sharkfin) | Defined; new here |
| Flow → Combine | publish, open and update upstream pull requests, merge | `combine/v1/workflow_action.proto` | Defined; new here |
| Hive → Nexus | drives and VMs with an idempotency key, credentials on a drive | `nexus/v1/keyed_create_api.proto`, `nexus/v1/drive_credential_api.proto` | Defined; new here |
| Starport → Nexus | credentials for the TLS server of an app on a drive, with an `issuer_profile` that the node must advertise in `CsrIssuerCapability.issuer_profiles` | `nexus/v1/drive_credential_api.proto` | Defined; new here |
| Nexus → Starport | certificate signing and renewal for the TLS server of an app, with a node's own enrollment certificate (`/api/v1/internal/upstream-tls/enrollments/{enrollment_id}/...`) | `starport/v1/upstream_tls.proto` | Defined; new here |
| Nexus → Hive | certificate signing and renewal, with a node's own enrollment certificate | `hive/v1/agent_enrollment.proto` | Defined; new here |
| Flow → Hive | certificates of ephemeral workers: begin, status, retire (`/v1/worker-enrollments...`) | `hive/v1/worker_enrollment.proto` | Defined; new here |
| Hive → Flow | lease of a worker attempt, before a certificate is signed (`GET /v1/worker-attempts/{attempt_id}/lease`) | `WorkerAttemptLease` (`flow/v1/worker_lease.proto`) | Defined; new here |
| Clients → Hive | whether an agent is in the worker pool (`/v1/agents/{agent_id}/worker-pool-eligibility`) | `WorkerPoolEligibility` (`hive/v1/worker_enrollment.proto`) | Defined; new here |
| Clients → Nexus | run a command in a VM with binary stdin, stdout and stderr (`GET /v1/vms/{id}/exec/stream`, WebSocket); see [Exec stream in Nexus](#exec-stream-in-nexus) | `ExecStreamClientMessage`, `ExecStreamServerMessage` (`nexus/v1/vm_api.proto`) | Defined; new here |
| Flow and other clients → Nexus | exec tokens for one VM: mint with a keyed create or `POST /v1/vms/{id}/exec-tokens`, revoke one or all (`DELETE`); see [Exec tokens in Nexus](#exec-tokens-in-nexus) | `CreateExecTokenRequest`, `ExecTokenGrant` (`nexus/v1/vm_api.proto`), `CreateVmResponse.exec_token` (`nexus/v1/keyed_create_api.proto`) | Defined; new here |
| Scope → Nexus | remote devices: list, lend (`POST /v1/remote-devices/{id}/lease`), extend (`PATCH`, new); who may use a session-only device (`GET` and `PUT /v1/remote-devices/{id}/session-grants`, new) | `RemoteDeviceList`, `LeaseRemoteDeviceRequest`, `ExtendRemoteDeviceLeaseRequest`, `RemoteDeviceLease`, `PutRemoteDeviceSessionGrantsRequest`, `RemoteDeviceSessionGrants` (`nexus/v1/vm_api.proto`) | Defined |
| Scope ↔ Nexus | `GET /v1/remote-devices/connect` WebSocket control frames | `RegisterRemoteDevicesFrame`, `RemoteDevicesRegisteredFrame`, `RemoteDeviceLeaseUpdatedFrame`, `RemoteDeviceStreamOpenFrame`, `RemoteDeviceStreamReadyFrame`, `RemoteDeviceStreamCloseFrame`, `RemoteDeviceTunnelErrorFrame` (`nexus/v1/remote_device_tunnel.proto`) | Defined; an ended lease is `"lease": null` today and left out by the wire helpers |
| Nexus ↔ Nexus (nodes of one cluster) | remote devices of another node: local query, lease, session grants, attach to a VM or job that is being created, VM resolution, bridges, lease confirmation (reserved or committed) and end, stream handshake; ownership of devices, recorded by quorum: claim, renew, release, lease projection, cutover coverage (`/v1/peer/remote-devices/...`) | `nexus/v1/remote_device_peer.proto` | Defined; new here |
| Nexus ↔ Nexus (nodes of one cluster) | placement of a job with isolation: list capabilities, admit, resolve or fence, cancel (`/v1/cluster/placements/v2/isolated...`); both sides refuse unknown fields and enum values | `nexus/v1/isolated_placement.proto` | Defined; new here |
| Nexus → Adjutant (in a VM) | file `/run/nexus/remote-devices/endpoints.json`, read-only in the VM: the devices currently leased to it | `RemoteDeviceEndpointSnapshot` (`nexus/v1/remote_device_endpoints.proto`) | Defined; new here |
| Scope ↔ Scope's root service | local Unix socket for sudo approvals (Linux), one JSON object per line | `SudoApprovalRequestFrame`, `SudoApprovalAnswerFrame`, `SudoApprovalResolvedFrame`, `SudoApprovalFinishedFrame`, `SudoApprovalFinishedAckFrame`, `SudoApprovalDeviceKeyFrame`, `SudoApprovalSignFrame`, `SudoApprovalSignJobOffFrame`, `SudoApprovalSignedFrame`, `SudoApprovalErrorFrame` (`scope/v1/sudo_approval.proto`) | Defined; new here |
| Scope's root service ↔ Scope (desktop, phone) | remote sudo approvals, carried by Flow as an item attachment (request) and as `ApprovalSignature.statement` | `RemoteApprovalRequest`, `RemoteApprovalStatement` (`scope/v1/remote_approval.proto`) | Defined; new here |
| Scope's root service ↔ Scope (desktop, phone) | fixed jobs of another machine, carried by Flow: the state of each job, recent runs, and the signed statement that switches a job off | `FixedJobState`, `FixedJobRun`, `RemoteJobDisableStatement` (`scope/v1/remote_job.proto`) | Defined; new here |
| Scope's root service → Flow | `GET /v1/instances/{id}/events` (server-sent events); `GET /v1/items/{id}/approvals` with signatures | `InstanceItemEvent` (`flow/v1/instance_event.proto`), `WorkItemApproval` with `ApprovalSignature` | Defined; new here |
| Scope → Sharkfin | `/api/v1/auth/session` | `CreateSessionResponse`, `GetSessionResponse` | Defined |
| Scope → Armory | `GET /catalog.json` | `Catalog` (`armory/v1/catalog.proto`) | Defined; new here |
| Scope, Starport, Flow → Armory | `GET /advisories.json`, without credentials: known problems in everything that was published, to match locally; see [Security advisories](#security-advisories) | `AdvisoryFeed` (`armory/v1/advisory.proto`) | Defined; new here |
| Clients → Armory | public read API (`/api/v1/apps`, `/api/v1/categories`), session (`/api/v1/me`), submissions of apps (`/api/v1/submissions`) and workflows (`/api/v1/workflow-submissions`), icon upload (`/api/v1/icons`), the caller's watchlist (`/api/v1/watchlist`), administration (`/api/v1/admin/...`), `/health` | `armory/v1/api.proto` | Defined; new here |
| Clients → Flow | a template as a bundle to share, with what was left out and text to look at (`POST /v1/templates/{id}/export`), `Cache-Control: no-store` | `ExportTemplateRequest`, `ExportTemplateResponse` (`flow/v1/template_export.proto`) | Defined; new here |
| Clients → Armory | a bundle on its way to the submission form, without credentials (`POST /api/v1/workflow-handoffs`); Armory's own page takes it once, as the signed-in user (`POST /api/v1/workflow-handoffs/claim`). The token is never in a path, query or log | `CreateWorkflowHandoffRequest`, `CreateWorkflowHandoffResponse`, `ClaimWorkflowHandoffRequest`, `ClaimWorkflowHandoffResponse` (`armory/v1/api.proto`) | Defined; new here |
| Agent's browser client ↔ Scope | control of one browser tab over a leased remote-device stream of kind `browser`: binary Protobuf frames with a 4-byte big-endian length; see [Browser control](#browser-control) | `BrowserBridgeHello`, `BrowserBridgeRequest`, `BrowserBridgeResponse` (`scope/v1/browser_bridge.proto`) | Defined; new here |
| Agent's shell client ↔ Scope | commands in one shell, and requests for commands as root, over a leased remote-device stream of kind `shell`: binary Protobuf frames with a 4-byte big-endian length; see [Shell commands](#shell-commands) | `ShellBridgeHello`, `ShellBridgeRequest`, `ShellBridgeResponse` (`scope/v1/shell_bridge.proto`) | Defined; new here |
| Flow → Scope's verifier, and back | one attempt to verify a microfrontend: the request goes into an offline job without credentials, the report comes out as a file | `MicrofrontendVerificationRequest`, `MicrofrontendVerificationReport` (`scope/v1/microfrontend_verification.proto`) | Defined; new here |
| Clients → Armory | verification results, for the owner and admins: `GET /api/v1/submissions/{id}/verifications`, `GET /api/v1/admin/submissions/{id}/verifications`, `GET /api/v1/verifications/{id}`, `POST /api/v1/verifications/{id}/evidence/{evidence_id}/url`; for admins `GET /api/v1/admin/verifications/regressions`; see [Reading verification results](#reading-verification-results) | `ListVerificationsRequest`, `ListVerificationsResponse`, `GetVerificationRequest`, `GetVerificationResponse`, `CreateEvidenceDownloadUrlRequest`, `EvidenceDownloadUrlResponse` (`armory/v1/verification.proto`), `ListCandidateRegressionsRequest`, `ListCandidateRegressionsResponse` (`armory/v1/api.proto`) | Defined; new here |
| Flow → Armory | `POST /api/v1/verifications`: the report for one submission revision | `IngestVerificationRequest`, `IngestVerificationResponse` (`armory/v1/verification.proto`) | Defined; new here |
| Scan coordinator → Armory | `POST /api/v1/security-scans`: the security report for one submission revision; see [Security scans](#security-scans) | `IngestSecurityScanRequest`, `IngestSecurityScanResponse`, `SecurityScanReport` (`armory/v1/security_scan.proto`) | Defined; new here |
| Clients → Factory | container registry control API: namespaces, image repositories, images, pins, tag policy, retention policy with preview and apply, repository storage, garbage collection (`/api/v1/...`); `/v2/` is standard OCI and needs no type here | `factory/v1/registry.proto`, `factory/v1/retention.proto` | Defined; new here |
| Clients → Starport | hosted apps: installations, revisions, rollouts, database backup and restore, one-shot jobs, operations (`/api/v1/projects/{project_id}/installations...`); requests are read strictly. Creating and rolling out copy images from an Armory catalog to Factory only for the entries in `artifact_imports` (`CatalogArtifactImportIntent`), never because of a `catalog_source`; the catalog must be one that the Fort approves in Pylon | `starport/v1/starport.proto` | Defined; new here |
| Clients → Uplink | mail: providers, domains, sender identities, suppressions, mailboxes, quotas, send authorizations of agents and quarantine; the import of a whole IMAP or POP3 inbox into one mailbox; deliveries, drafts and submissions; change events (`/v1/events`, WebSocket `/v1/events/stream`); a user's own preferences (`/v1/preferences`); requests are read strictly; see [Mail in Uplink](#mail-in-uplink) | `uplink/v1/admin.proto`, `uplink/v1/inbox_import.proto`, `uplink/v1/mail.proto`, `uplink/v1/events.proto`, `uplink/v1/preferences.proto` | Defined; new here |
| Mail providers → Uplink | signed webhooks: inbound mail (`POST /v1/webhooks/inbound/{connection_id}`), and delivery, bounce and complaint events (`POST /v1/webhooks/delivery/{connection_id}`) | None: the bodies are the provider's own. The rules are in `uplink/v1/events.proto` | No type needed |
| Uplink → Hive | principals with `agent_access_state`, teams, shared bundles | `PrincipalDirectory`, `TeamDirectory` (Hive), `ListBundlesResponse` (`policy/v1/policy.proto`) | Defined |
| Clients → Replicator | read-only status of 3D printers: list (`GET /v1/printers`) and status of one (`GET /v1/printers/{printer_id}/status`); see [Printer status in Replicator](#printer-status-in-replicator) | `ListPrintersRequest` (query), `ListPrintersResponse`, `PrinterStatusResponse` (`replicator/v1/status.proto`) | Defined; new here |
| Clients → Replicator | stored files: list, upload, read and delete (`/v1/artifacts`, `/v1/artifacts/{artifact_id}`), and short-lived links to download them directly from the storage (`POST /v1/artifacts/{artifact_id}/download-link`); see [Stored files in Replicator](#stored-files-in-replicator) | `ListArtifactsRequest` (query), `ListArtifactsResponse`, `ArtifactResponse`, `CreateDownloadLinkRequest`, `DownloadLinkResponse` (`replicator/v1/artifact.proto`); the upload is multipart | Defined; new here |
| Clients → Replicator | print queue: list and add jobs (`/v1/printers/{printer_id}/jobs`), read, reorder, confirmation by a person before each start, control, emergency stop, and reconciliation of a start with an unknown outcome; requests are read strictly; see [Print queue in Replicator](#print-queue-in-replicator) | `replicator/v1/queue.proto` | Defined; new here. Not cleared for driving a printer |
| Scope Desktop ↔ Replicator | bridge to a printer on the user's own network, over one WebSocket per printer; see [Printer bridge in Replicator](#printer-bridge-in-replicator) | `BridgeClientFrame`, `BridgeServerFrame` (`replicator/v1/bridge.proto`) | Defined; new here. Not cleared for driving a printer |
| Clients → Replicator | change the access code of a printer that Replicator connects to itself, write-only (`POST /v1/printers/{printer_id}/credentials`); see [Printer credentials in Replicator](#printer-credentials-in-replicator) | `UpdatePrinterCredentialsRequest`, `UpdatePrinterCredentialsResponse` (`replicator/v1/credentials.proto`) | Defined; new here |
| Clients → Replicator | statistics of a printer (`GET /v1/printers/{printer_id}/stats`) and marking a maintenance task as done (`POST /v1/printers/{printer_id}/maintenance/{task_id}/done`); see [Printer statistics and maintenance in Replicator](#printer-statistics-and-maintenance-in-replicator) | `GetPrinterStatsRequest` (path and query), `PrinterStatsResponse`, `MarkMaintenanceDoneRequest`, `MarkMaintenanceDoneResponse` (`replicator/v1/stats.proto`) | Defined; new here |
| Scope → Sharkfin | mobile push: sender key (`/api/v1/push/sender-info`), registrations (`/api/v1/me/push-registrations`), one-shot notifications (`/api/v1/me/notifications`) | `sharkfin/v1/push_api.proto` | Defined; new here |
| Scope → Flow | mobile push: sender key (`/v1/push/sender-info`), registrations (`/v1/me/push-registrations`), one-shot notifications (`/v1/me/notifications`); see [Mobile push from Flow](#mobile-push-from-flow) | `flow/v1/push_api.proto` | Defined; new here |
| Scope → push relay | enrollment, token rotation, registrations, revocation (`/v1/enrollments`, `/v1/token-rotations`, `/v1/registrations`, `/v1/device/revoke`) | `pushrelay/v1/relay.proto` | Defined; new here |
| Sharkfin → push relay | wake (`POST /v1/wake`), with DPoP | `WakeRequest` (`pushrelay/v1/relay.proto`) | Defined; new here |
| Flow → push relay | wake (`POST /v1/wake`), with DPoP and Flow's own sender key | `WakeRequest` (`pushrelay/v1/relay.proto`) | Defined; new here |
| Push relay → Scope | device payloads through FCM or APNs | `ChallengeEnvelope`, `WakeEnvelope` (`pushrelay/v1/relay.proto`) | Defined; new here |
| Clients → Combine | verified build receipts of a repository: verify, list, get (`/api/v1/repos/{repo}/build-receipts...`) | `combine/v1/build_receipt.proto` | Defined; new here |
| Clients → Combine | exact-revision transfer between Forts: offer and revoke (`/api/v1/repos/{repo}/revision-offers`, `/api/v1/revision-offers/{offer_id}...`), import, read and promote (`/api/v1/repos/{repo}/revision-imports...`); requests are read strictly | `combine/v1/revision_transfer.proto`; the bundle is not JSON | Defined; new here |
| Combine → Combine (of another Fort) | confirmation of an offer by the target, as its own configured identity (`GET /api/v1/revision-offers/{offer_id}`) | `RevisionOffer` (`combine/v1/revision_transfer.proto`) | Defined; new here |
| Clients → Combine | reading one exact revision: resolve a ref, list a directory, read a window of a file, search for text (`/api/v1/repos/{repo}/revisions/...`); requests are read strictly; see [Reading a revision from Combine](#reading-a-revision-from-combine) | `combine/v1/revision_read.proto`; refusals are `ApiError` | Defined; new here |
| Clients → Combine | finding a file by its path in the whole repository (`GET /api/v1/repos/{repo}/paths`, with `ref`, `q` and `limit`) | `ListRepoPathsResponse` (`combine/v1/browse.proto`) | Defined; new here |
| Clients → Combine | the caller's own unfinished review of a pull request: viewed files and unsent comments (`GET` and `PUT /api/v1/repos/{repo}/pulls/{number}/review-state`); see [Review state in Combine](#review-state-in-combine) | `PullRequestReviewState`, `ReviewDraftComment` (`combine/v1/review.proto`) | Defined; new here |
| Allot clients → Allot hub | ingest, status, budget, health | `IngestRequest` / `IngestResponse`, `AccountReport`, `CheckBudgetResponse`, `HubHealthResponse` (`allot/v1/hub_api.proto`) | Defined |
| Report clients → Allot hub | detailed usage reports (`GET /v1/reports/usage`) | `UsageReportRequest` / `UsageReportResponse` (`allot/v1/usage_report.proto`) | Defined; new here |
| Supply Depot UI → Allot hub | the caller's own display preferences (`GET` and `PUT /v1/preferences`); the monthly target is only shown, never enforced | `GetUserPreferencesResponse`, `UpdateUserPreferencesRequest` / `UpdateUserPreferencesResponse` (`allot/v1/preferences.proto`) | Defined; new here |
| Clients → Comsat | phone: provider connections and their tokens, phone numbers, schedules, people and ring groups, call flows, calls, escalation policies and episodes, and a user's own preferences; requests are read strictly; see [Phone calls in Comsat](#phone-calls-in-comsat) | `comsat/v1/*.proto` | Defined; new here |
| Flow → Comsat | start, acknowledge and cancel the calls of an escalation (`/v1/escalation-episodes/...`) | `TriggerEscalationRequest`, `AcknowledgeEscalationRequest`, `CancelEscalationRequest` and their responses (`comsat/v1/escalation.proto`) | Defined; new here |
| Comsat → Flow | how an escalation ended | None yet: the receipt is Flow's own contract | Missing |
| Telephony providers → Comsat | signed webhooks of a call (`/v1/webhooks/voice/{connection_id}/...`) | None: the bodies are the provider's own. The rules are in `comsat/v1/connection.proto` | No type needed |
| Comsat → Flow | one ticket per call, with an `idempotency_key` | `CreateWorkItemRequest` (`flow/v1/item_api.proto`) | Defined |
| Anvil, Voidable | none found | | |

Git over HTTP, log text and artifact files are not JSON and need no type.

### Discovery metadata and slash commands

All of it is additive: `SlashCommandManifest.version` stays 1, readers from
before the fields ignore them, and commands and services without them work as
before.

- **ID prefixes.** A fort-wide service lists the prefixes it resolves in
  `ServiceManifest.entity_prefixes`. Pylon checks the syntax, drops duplicates,
  keeps at most 32 and drops all prefixes of a project's service. Scope asks the
  one service that claims a prefix, within the active Fort and account. When two
  claim it, Scope asks neither, also while one of them is disconnected. It
  forgets its answers when discovery changes.
- **Icon.** `ServiceManifest.icon` is a key such as `git-branch`, never markup or
  a URL. Pylon drops an invalid key with a warning; Scope shows a generic grid
  for a key it doesn't know.
- **Completions.** The service answers as the signed-in viewer and only with what
  that viewer may see, the exact match first, at most 15 items. `id` is what gets
  inserted, `label` what is shown. Running a `navigate` command without selecting
  a suggestion takes the first item from the same endpoint; without one, nothing
  opens. Results are never reused for another account or Fort.
- **Meters.** `SlashCommandAnswer.summary` repeats the Markdown `body` as groups
  of meters. The body stays required, the 32 KiB limit covers both, and the
  sharing rules don't change. The service computes every value and text. Percent
  values are finite and from 0 to 100, and an explicit `0` differs from an absent
  value. A summary with anything invalid is ignored, and the reader shows the
  Markdown.

Cases: `contract-tests/service_discovery_metadata.json` and
`contract-tests/command_completions_and_summary.json`.

### Storage usage

Every service that stores objects answers `GET /v1/storage/usage`, and Scope adds the
answers up for the Fort. The path is the same everywhere, also on services whose other
routes are under `/api/v1`. The rules, all in
[`storage_usage.proto`](../proto/workfort/common/v1/storage_usage.proto), with cases in
[`storage_usage.json`](../contract-tests/storage_usage.json):

- **Four separate counts.** `live_bytes` counts toward the quota.
  `estimated_reclaimable_bytes` is the part of it that cleanup could probably make
  unreferenced. `pending_gc_bytes` is no longer live but not freed yet, and
  `locked_backup_bytes` stays until its retention ends. They are never added together,
  and removing a reference to a shared object can free nothing.
- **One owner.** A service reports only what it owns, each object once in `fort_totals`:
  Nexus reports a job artifact that Flow links to, and Flow only its own attachments.
- **Incomplete, never zero.** An absent count is unknown, and `0` is sent. A service that
  is unreachable, too old for the route or invalid makes the Fort's sums incomplete, and
  Scope names it.
- **Each sum on its own.** A service can know its live bytes and not its backups, in an
  answer that isn't `incomplete`. The Fort's live sum is then complete and its backup sum
  isn't. Sums can be more than an `int64` holds: add in a wider type or check for overflow.
- **Totals don't depend on the viewer.** `fort_totals` is for quota and billing, and goes
  only to callers who may read Fort-wide totals; others get `fort_totals_withheld`.
- **Drill-downs do.** `buckets` and `visible_live_bytes` are made only from what the
  caller may see, and nothing shows that a bucket was left out. `visible_live_bytes` may be
  absent, also in a complete answer with rows.
- **Reclaimable bytes per bucket need two permissions.** The caller may clean the bucket up,
  and may learn the effect of references from buckets that they can't read. Otherwise the
  count is absent, whether or not there is such a reference.
- **Rows can overlap.** Buckets that share an object each count it, because leaving it
  out would show that another, perhaps private, bucket has it. So rows are never added
  up; `visible_live_bytes`, when sent, has each object once.

### Attachment storage in Sharkfin

Sharkfin shows what attachments use, removes them without touching the messages, and
can do so by a policy. This is Sharkfin's own detail; its `StorageUsage` stays as it is.
The rules, all in
[`storage_prune_api.proto`](../proto/workfort/sharkfin/v1/storage_prune_api.proto) and
[`attachment_removal.proto`](../proto/workfort/sharkfin/v1/attachment_removal.proto),
with cases in
[`sharkfin_storage_prune.json`](../contract-tests/sharkfin_storage_prune.json):

- **Access comes first.** Channels and DMs that the caller can't read are left out before
  anything is grouped, counted or paged, and nothing shows it.
- **Totals come from the server.** The list has totals for all channels that the caller can
  read, or for the one asked for, whatever the kind filter and page. Each file counts once.
  Rows and kinds can share files, so clients never add them up.
- **The list says what applies.** `can_prune_fort`, `fort_effective_retention` and each
  channel's `effective_retention` are for everyone who may list. The policies themselves and
  their revisions stay with policy admins.
- **The scope is always explicit.** A prune names the Fort or a channel by UUID. Leaving it
  out is an error. For the Fort it covers the channels that the caller can read and clean up.
- **Requests are read strictly.** An unknown filter is refused, never ignored: ignoring it
  would remove more. ProtoJSON decoders keep unknown enum numbers, so the server checks
  every enum value itself.
- **Preview, then execute.** The preview's token stands for the exact set of attachments.
  Executing needs `confirm` and an idempotency key, checks permissions and protections
  again, and removes the whole set or, with `409`, nothing. It never adds to the set.
  Repeating it returns the recorded result only while the caller can still read and clean
  up every channel that it touched.
- **Protected attachments stay.** Pinned, held and publicly shared attachments are excluded
  and counted. Another message with the same file protects only the file.
- **Reclaimable bytes need two permissions,** as in [Storage usage](#storage-usage). They
  are an estimate, and never quota credit.
- **Removed attachments stay as tombstones.** `removal` marks them in place, in history,
  cards, events and webhooks. The server gives them no URL, preview or public link, and
  checks access to the message before it says that something was removed. Signed URLs given
  out before can work until they expire.
- **Retention is off by default.** The Fort and each channel have a policy (`INHERIT`,
  `DISABLED` or `TTL`, up to 100 years), written with `expected_revision`. Switching a
  channel to `INHERIT` also needs `expected_fort_revision`, since it puts the Fort's policy
  in force; reading a channel's policy returns the Fort's too. The Fort's policy reaches
  every channel that inherits it, including DMs that the admin can't read.

### Direct uploads in Sharkfin

A client can send an attachment straight to the object store, so that the file never goes
through Sharkfin. The steps are in
[`media.proto`](../proto/workfort/sharkfin/v1/media.proto), with cases in
[`sharkfin_direct_upload.json`](../contract-tests/sharkfin_direct_upload.json):

- **`MediaConfig.direct_upload` decides.** When it is false or missing, the client sends the
  file to Sharkfin, as before.
- **Init, upload, commit.** Init gives a signed, short-lived `upload_url` for a staging key.
  Only the commit makes the file an attachment, and its answer is the same
  `UploadAttachmentResponse`.
- **The upload has exactly the signed `headers`,** and no credentials (`credentials: "omit"`).
  Browsers set `Content-Length` themselves, from the body.
- **`sha256` is the client's claim.** Sharkfin never calls it verified unless the object store
  proved it.

### Attachment access checks in Sharkfin

A service that copies an attachment for a person first asks Sharkfin whether that person
may read it; that the service itself can read it isn't enough. The rules are in
[`attachment_access.proto`](../proto/workfort/sharkfin/v1/attachment_access.proto), with
cases in
[`sharkfin_attachment_check_access.json`](../contract-tests/sharkfin_attachment_check_access.json):

- **Only services with the grant ask.** The capability `sharkfin:attachments:check_access`
  is privileged, off by default and granted by name. Sharkfin also checks that the caller is
  a service of the Fort, whatever the grants say. Everyone else gets `403`.
- **The person is the exact verified `iss` and `sub`.** Never a username, an ID with a
  service's prefix, or a `created_by`. Without the verified claims the service doesn't ask,
  and the answer is no.
- **It is about the bytes.** The person needs `history` and access to the channel, or for an
  attachment not posted yet must be its uploader. A removed attachment is always a no. In a
  private channel only members count, without the exception that super admins otherwise have.
- **What isn't certain is a no.** An unknown or deactivated person, an ambiguous identity, and
  a stale team directory or a group of the person's own token that could change the answer all
  give the same `allowed` false as an unknown attachment, with no reason.
- **A group in the policy proves who is in it, not who isn't.** The person's token could add
  the same group. A rule that allows a group counts for the people the policy lists in it; a
  rule that denies a group denies everyone here.
- **Only `200` with `allowed` true is a yes.** An error, no answer or an older Sharkfin's
  `404` is a no. The answer is never cached, and lets nobody fetch the file. Sharkfin
  records every decision in its audit log.

### Decisions inbox in Sharkfin

`GET /api/v1/me/decisions` lists the open question and checklist cards that wait for the
caller, or that the caller sent. The rules are in
[`decisions_api.proto`](../proto/workfort/sharkfin/v1/decisions_api.proto), with cases in
[`sharkfin_decisions.json`](../contract-tests/sharkfin_decisions.json):

- **Only the caller's own list.** No parameter names another user. The answer is
  `Cache-Control: private, no-store`, and listing marks nothing as read.
- **Three scopes.** `for_me` (the default) has the cards that name the caller, in every channel
  and DM they can read, joined or not. `untargeted` has the cards that name nobody, in the
  channels they joined; only people can answer those. `sent` has the cards that the caller
  posted. An unknown scope or order, a limit below 0 or above 200 and a cursor of another
  caller, scope or order are `400`.
- **`sent` goes by who posted the card,** not by whom it is for. People, agents and services
  find each of their open cards there once, also those in DMs, in public channels that they
  can read but didn't join, and with only names that can't be resolved.
- **`open_count` is always about `for_me`,** whatever the scope, order, limit or page. Sending a
  card doesn't raise it, unless the card names its sender; then it counts once.
- **Being listed gives no rights.** A withdrawal (`ResolveQuestionRequest`) checks write
  access again: a sender who can only read the channel gets `403`. The first response stands,
  and a later or simultaneous withdrawal gets `409`.
- **Any response closes a card for everyone:** an answer, a silent resolution or a withdrawal.
  A checklist also needs an unticked item to be open.
- **Cards belong to identities, not to names.** A rename keeps them. A name that can't be
  resolved is nobody, and never makes a card untargeted. The sender is an identity too.
- **Access comes first.** Policy, membership and archiving are applied as they are now, before
  counting and paging, on every page.
- **Two orders, by `(sent_at, id)`.** `order=asc` (the default) is oldest first, `order=desc`
  its exact reverse: the first page has the newest cards of the whole list, and each next page
  has older ones. A page starts strictly after the last card of the page before, also when that
  card was closed since. Every page of a list needs the same order, but the limit may change. A
  cursor from before `order` existed is one of `asc`.
- **`decisions.changed` carries nothing.** It goes to every session of each affected user,
  also when they aren't a member of the channel or have just lost access to it. The client reads the
  list again, and also does so after every connect and reconnect. When a card is posted or
  closed, the affected users are those it is for and its sender, each once and only if they
  can read the channel.

### Exec stream in Nexus

`GET /v1/vms/{id}/exec/stream` upgrades to a WebSocket and runs one command in a VM, with raw
bytes in both directions. The rules are in
[`vm_api.proto`](../proto/workfort/nexus/v1/vm_api.proto), "Exec stream", with cases in
[`nexus_exec_stream.json`](../contract-tests/nexus_exec_stream.json):

- **The POST calls don't change.** `POST /v1/vms/{id}/exec` and `POST /v1/vms/{id}/exec/stream`
  (server-sent events with text) stay as they are.
- **`vm:exec` on this VM, before the upgrade,** by the caller's own rights or by an
  [exec token](#exec-tokens-in-nexus) of the VM. The right to read the VM or its console isn't
  enough, and browser origins that Nexus doesn't trust are refused.
- **One Protobuf message per WebSocket binary message,** in the binary encoding, so the JSON
  wire helpers don't apply. WebSocket may split a message into frames; the reader puts them
  together first.
- **The caller sends `start` once and first,** then `stdin` and `stdin_eof`. `stdin_eof` closes
  only stdin: output goes on until the exit. A caller without stdin sets `stdin_eof` in `start`.
  A second `stdin_eof`, `stdin_eof` or `cancel` with `false` as its own message, and a message
  without a payload are a `protocol_error`; `stdin_eof` `false` in `start` is normal.
- **`stdout` and `stderr` are never mixed** and may have any bytes, also ones that aren't UTF-8.
- **Exactly one terminal message,** `exit` or `error`, when the command completes, is cancelled,
  or Nexus rejects the stream.
- **`cancel` ends the input and wins.** Any message from the caller after it is a
  `protocol_error`. Nexus still sends one terminal message if the connection can be written to,
  of either kind. The call is cancelled even if that is an `exit` with `exit_code` 0 that was
  already on its way.
- **Success** is only an `exit` with `exit_code` 0 and neither `timed_out` nor `truncated`, in a
  call that wasn't cancelled. A missing terminal message, an `error`, or any other `exit` is a
  partial or failed result: never use its output as a complete artifact or bundle. The caller may
  still show or log that output, bounded, to explain the failure, such as compiler or test errors.
- **Limits.** Too much stdin is rejected with `input_limit_exceeded`. Output over the limit is
  read and dropped, and the exit has `truncated`. `max_output_bytes` in `start` can lower
  the limit, never raise it; 0 uses the daemon's. More than the daemon's, a negative one and a
  negative `timeout_sec` are an `invalid_argument`.
- **The daemon's limits are in its database,** as `ExecConfig` in
  [`config_api.proto`](../proto/workfort/nexus/v1/config_api.proto) (`GET` and
  `PUT /v1/config/exec`, and `exec` in `GET /v1/config` and `POST /v1/config/import`). A limit
  that is absent has its default. One that is present must be greater than 0: a 0 or a negative
  one refuses the whole `PUT` or import. The fields are `optional int64`, so a 0 stays different
  from an absent limit. A change applies at once to new calls, without a restart; calls that
  already run keep their limits.

  | Setting | For | Default |
  |---|---|---|
  | `max_input_bytes` | all stdin of a call | 1 GiB (1073741824) |
  | `max_output_bytes` | stdout and stderr of a call together | 1 GiB (1073741824) |
  | `max_message_bytes` | one binary message | 4 MiB (4194304) |

- **Nothing keeps running.** A timeout, `cancel` or a lost connection kills the command with its
  process tree.
- **Error codes:** `invalid_argument`, `not_found`, `failed_precondition`,
  `input_limit_exceeded`, `message_too_large`, `protocol_error` and `internal`. A reader treats
  any other code as `internal`, never as success.

### Exec tokens in Nexus

An exec token is a short-lived credential that allows exec in one VM and nothing else. The rules
are in [`vm_api.proto`](../proto/workfort/nexus/v1/vm_api.proto), "Exec tokens", and
[`keyed_create_api.proto`](../proto/workfort/nexus/v1/keyed_create_api.proto), "Exec token", with
cases in [`nexus_exec_tokens.json`](../contract-tests/nexus_exec_tokens.json):

| Call | Body | Answer |
|---|---|---|
| `POST /v1/keyed/vms` | `CreateVmRequest` with `exec_token`, optional `exec_token_ttl_sec` | 201 `CreateVmResponse`, with `exec_token` only the first time |
| `POST /v1/vms/{id}/exec-tokens` | `CreateExecTokenRequest` | 201 `ExecTokenGrant` |
| `DELETE /v1/vms/{id}/exec-tokens/{token_id}` | none | 204, revokes one |
| `DELETE /v1/vms/{id}/exec-tokens` | none | 204, revokes all of the VM |

- **`{id}` is the immutable VM ID** on the `exec-tokens` routes, never a name.
- **An unkeyed create mints nothing.** `POST /v1/vms` still answers a bare `Vm`, which never has a
  token, and refuses `exec_token` and `exec_token_ttl_sec` with 400. Its caller mints with the ID
  of the new VM.
- **A replay has no token.** A replay of a keyed create is a 201 too, with the same VM and revision,
  and never mints again. `exec_token` and the presence and value of `exec_token_ttl_sec` are part of
  the stored request, so a replay that differs in them is an `IDEMPOTENCY_CONFLICT`. The token is
  never part of it.
- **No token, no exec.** A caller that asked for a token and got none, from a replay or an older
  Nexus, never uses other rights instead, such as those of the runner it is in. After a lost answer
  it revokes all tokens of the VM and mints a new one.
- **TTL.** A TTL that is present must be greater than 0, and `exec_token_ttl_sec` needs `exec_token`
  true; otherwise 400. The fields are `optional int32`, so a 0 stays different from an absent one.
  Absent means up to the VM's deadline, or the default in Nexus's database for a VM without a limit.
- **The lifetime starts at the mint,** also before the VM's first start, and no token outlives the
  VM's deadline: a longer TTL is cut, and `expires_at` says what applies. For a running VM the
  deadline is the start of this run plus the effective `max_duration_sec`; if it has passed, the mint
  is a 409. For a VM that isn't running it is the mint plus the effective `max_duration_sec`, and
  the start doesn't move `expires_at`.
- **Only the creator mints.** It must be the authenticated creator of the VM, have `vm:launch` and
  `vm:exec` with a scope that covers the VM and its present owner, and not be the identity that runs
  in the VM (`runs_as`). `vm:launch` alone can't delegate `vm:exec`. Another launcher with the same
  owner or project isn't the creator and is refused. A create checks its caller the same way before
  any side effect, so a refused one makes no VM.
- **Only the creator revokes,** one or all, under the same rules but without `vm:exec`: it may still
  revoke after it lost that right, as long as it has `vm:launch` for the VM. Revoking is idempotent.
  Revoking all is serialized with minting and ends every token minted before.
- **Only the three exec routes** of exactly that VM: `POST /v1/vms/{id}/exec`,
  `POST /v1/vms/{id}/exec/stream` and `GET /v1/vms/{id}/exec/stream`. No heartbeat, console, MCP or
  token management, and no reading, stopping or deleting of the VM.
- **`Authorization: Bearer <token>` only,** also in the WebSocket upgrade request, never in a URL. The
  prefix `nxe_` is reserved for exec tokens, and Nexus looks for it before any other way to
  authenticate.
- **401 or 403, before the upgrade.** 401: the token is unknown, malformed, expired, revoked or has
  ended. 403: it is valid, but for another VM or another call. Nexus never falls back to other rights
  of the caller, the connection or the forwarding node, and a peer that gets a forwarded call applies
  the same limits. Repeating a refused call with the same token doesn't help.
- **One run of the VM.** A token ends for good when it expires or is revoked, when the VM is deleted
  or gets another owner, and when the VM's process exits: a stop, or a crash, also when the VM then
  restarts automatically. A restart of only the daemon keeps a valid token if the same run survived
  it. Every node refuses an ended token, its open exec streams are closed, and no restart brings it
  back.
- **Secret.** Nexus stores only a hash. The token is in the answer that minted it, never in
  `GET /v1/vms`, `GET /v1/vms/{id}`, a replay, a log or an audit payload. Nexus accepts only tokens it
  minted itself, never a credential of another service.

### Reading a revision from Combine

For callers that read code, such as an agent's file tools. It is apart from
`browse.proto`, which follows refs, shows lines and replaces text that isn't valid
UTF-8. The rules are in
[`revision_read.proto`](../proto/workfort/combine/v1/revision_read.proto), with cases in
[`combine_revision_read.json`](../contract-tests/combine_revision_read.json).

- **Pin first.** Resolve a ref once and keep `repo_id` and `commit_sha`. Listing,
  reading and searching take only these. A branch that moves changes nothing. A repository that was
  made again with the same name is `404 not_found`, and a commit that is no longer
  reachable is `404 revision_not_found`, the same as one that never existed.
- **Access on every call.** Neither a commit ID, a `page_token` nor an answer in a cache
  gives access. Every answer has `Cache-Control: private, no-store`.
- **Exact names.** Use `path_bytes` and `name_bytes` as keys and to ask again, never the
  display text. A backslash is part of a name. In a query, `path_bytes` is base64url
  without padding, and a plus sign in `path` is `%2B`.
- **Windows of bytes.** 64 KiB by default and at most 256 KiB. An offset at the end gives
  empty content with `eof`; beyond it is `400`. A window can cut a character in two, so
  the caller joins or trims text itself.
- **Limits on work** also count what is skipped. A far offset in a huge file is
  `413 limit_exceeded`, also for one byte. A huge directory ends with `truncated`: the
  entries that are missing are on no page, so never take that listing as complete.
- **Search for literal text** (`GET .../revisions/{commit_sha}/search`, with `repo_id`, `query`,
  `path_prefix`, `case_sensitive`, `limit` and `page_token`). A page with `truncated` stopped at a
  limit on work. No matches mean that there are none only if no page was `truncated` and the
  last one has no `next_page_token`. A token only works with the same revision, query and options.
- **Routes.** Combine registers these before its greedy `/repos/{repo}` routes, also for
  names with slashes.

### Review state in Combine

Each user can mark the files of a pull request as viewed and write comments before sending
the review, and finds both again on every device. The rules are in
[`review.proto`](../proto/workfort/combine/v1/review.proto), with cases in
[`combine_review_state.json`](../contract-tests/combine_review_state.json).

- **Only the caller's own state.** Combine takes the user from the authentication. Nothing in
  the messages names a user, and no call returns the state of another one.
- **Kept in Combine's database.** Clients keep none of it in browser storage.
- **`GET` always answers a state.** It is empty when none is saved. When the head of the pull
  request has moved from the saved `head_sha`, `viewed_files` is left out and `drafts` stay.
- **`PUT` replaces the whole state** and answers what was saved. An empty list clears that
  list.
- **Sending the review clears the drafts.** `POST .../reviews` takes the comments as
  `NewReviewComment`, with the same `path`, `line`, `side` (`left` or `right`) and `body`.
  The `id` of a draft is the client's own and isn't sent.

### Decision cards in Sharkfin

A question card can say what it is about, take a note with a choice, and show what the
answer led to. The rules are in
[`rest_api.proto`](../proto/workfort/sharkfin/v1/rest_api.proto), with cases in
[`sharkfin_decision_cards.json`](../contract-tests/sharkfin_decision_cards.json):

- **Header and steps are generic.** `PromptHeader` and `PromptStep` name a subject, a link and
  steps (`done`, `current`, `upcoming`), no work items. Everything is plain text, and
  `action_url` is `https://` or a path in the Fort.
- **Several pictures** go in `attachment_ids`: the first is large, the others are thumbnails.
  `media` stays one attachment.
- **A note is not a free-text answer.** `note` goes with a chosen option that has `allow_note`
  or `requires_note`. A service that resolves the card sends the note it took in
  `ResolveQuestionRequest.note`. `other_text` keeps its rules, and a single-choice question still refuses it
  with a choice. A reader must never treat one as the other.
- **The outcome is for display only.** `PromptOutcome` has a verb, a sentence and the new steps.
  Who answered is `responder`, which Sharkfin verified.
- **Two ways to set the outcome.** A service that resolves the card sends it with
  `ResolveQuestionRequest`. When the card was answered in Sharkfin, the asker sends
  `POST /api/v1/messages/{id}/a2ui-outcome`, with the `response_id` from `a2ui.responded`.
  Only the asker may (`403`), and only for an answered card (`409`).
- **The answer never changes.** An outcome update leaves choices, note, responder and time as
  they are, posts nothing and doesn't send `a2ui.responded` again. Repeating it is harmless.
- **Open clients follow.** A changed outcome sends `a2ui.outcome_updated`
  (`PromptOutcomeUpdated`) on `/ws` only, never as a webhook. It has the whole answer, so a
  client replaces the one it shows.

### Message search in Sharkfin

`GET /api/v1/messages/search` finds messages by the words in them. The rules are in
[`message_search_api.proto`](../proto/workfort/sharkfin/v1/message_search_api.proto), with
cases in [`sharkfin_message_search.json`](../contract-tests/sharkfin_message_search.json):

- **Only what the caller can read now.** It needs the `history` permission (`403` without).
  Policy and membership are applied on every page, before the limit and the look for a next
  page. The answer is `Cache-Control: private, no-store`, has no total, and marks nothing as
  read. `q` and `cursor` stay out of request logs.
- **A hidden channel looks like none.** A `channel` that doesn't exist and one that the caller
  can't read both give `200` with `"results": []` and no `next_cursor`, and so does an unknown
  `from`.
- **Plain words, no operators.** All tokens of `q` must be in the body, in any order, as whole
  words. Case doesn't count, accents do. SQLite and Postgres cut text into tokens differently,
  so their index may only preselect: the rules in the file decide.
- **Only punctuation finds nothing.** `q=?!` is an empty `200`. A missing or blank `q`, and one
  of more than 256 code points after NFC, is `400`.
- **Only the body that this viewer gets is searched,** and `snippet` comes from the same text.
  Metadata, names and text that was edited away or redacted never match. The snippet is plain
  text of at most 240 code points: clients never render it as HTML.
- **Newest first, by the stored `(created_at, id)`,** not by `sent_at`, which has whole seconds
  only. `after` and `before` leave out their own instant, are written in UTC with `Z`, and are
  `400` when `after` isn't the earlier one.
- **The cursor is authenticated,** for example with an HMAC, and bound to the caller and the
  filters. A changed cursor, or one of another caller or search, is `400`. The limit (25 by
  default, at most 100) may change between pages.
- **An empty list is left out** by the wire helpers. Sharkfin writes `"results": []`, and
  readers take a missing `results` as empty.

### Card function calls in Sharkfin

An open card can ask the agent that sent it for a value, for example to look something up,
without being submitted. These are `callAgentFunction` and `agentFunctionResponse` of A2UI 1.0,
passed on key for key. The rules are in
[`card_api.proto`](../proto/workfort/sharkfin/v1/card_api.proto) and
[`socket.proto`](../proto/workfort/sharkfin/v1/socket.proto), with cases in
[`sharkfin_card_function_calls.json`](../contract-tests/sharkfin_card_function_calls.json):

- **The viewer waits for one answer.** `POST .../card-function-calls`, or `card_function_call`
  on `/ws`, returns the agent's response to that request only. It ends within the renderer's
  30 seconds. A socket answers other requests meanwhile, so match replies by `ref`.
- **The agent must register.** `card_function_handler` with `registered` true makes a connection
  take calls until it closes; being online isn't enough. One registered connection gets
  `card.function_call`, the channel never does. Without one the viewer gets `AGENT_OFFLINE` at
  once.
- **The agent responds once,** with `POST /api/v1/card-function-calls/{call_id}/respond` or
  `card_function_respond`, not with `card-updates`. `accepted` false means that no call with this
  ID waits for this agent, whatever the reason.
- **Two IDs.** `call_id` is Sharkfin's. `functionCallId` is the renderer's, is repeated exactly,
  and may be the same in two tabs.
- **A `request_id` works once.** Within one viewer, session and card, Sharkfin remembers it until
  the call's original deadline. Another request with it is `409` with `CardFunctionCallConflict`,
  whose `code` is `call_pending`, `call_finished` or `request_id_reused`. The agent isn't asked
  again and the result isn't sent again. To ask again, send a new one.
- **`null` is a value.** A `void` function answers `"value": null`. A response has exactly one of
  `value` and `error`: test which one is set, not whether the value is null.
- **A failed call is a normal answer** with `error`, so the card stays usable. A changed or closed
  card is `409` with `StaleCardError`, which has no `code`.
- **Empty isn't missing.** `surfaceId`, `functionCallId` and the `code` and `message` of an error
  must be there but can be empty, as in A2UI. They are `optional` fields, so test whether they are
  set. `request_id`, `call_id`, `catalogId` and the function name can't be empty.
- **Only the resolved arguments leave the form.** Unknown fields are refused, over REST and on
  `/ws`. The wire helpers ignore them, so check the JSON text first. Nothing is posted or stored, and arguments and results are never logged.
- **`callFunction` is a `Struct`,** because the wire helpers write field names and none can be
  `@call`. `catalogId` is required in it, and a name that starts with `@` is refused.

### Sidebar order in Sharkfin

Each user can sort the sub-channels of a channel by hand, and sees the same order on every
device. The rules are in
[`sidebar_order_api.proto`](../proto/workfort/sharkfin/v1/sidebar_order_api.proto), with cases
in [`sharkfin_sidebar_order.json`](../contract-tests/sharkfin_sidebar_order.json):

- **Only the caller's own order.** Nothing names another user. The answers are
  `Cache-Control: private, no-store`.
- **`GET` returns the order to show.** For each parent it has every child that the caller can
  see now: first the ones they sorted, then all others alphabetically. `sorted_count` says
  where the second part starts. Unread messages never change the order, and whether a parent
  is collapsed stays on the device.
- **`PUT` replaces the order of one parent.** Children that aren't listed follow
  alphabetically, and an empty list clears the order. `expected_revision` is required, also
  when it is 0; if it isn't the parent's revision, the answer is `409` and the client reads
  again.
- **Hidden channels stay hidden.** Reads leave them out without a sign. A write that lists
  anything but a visible direct child gets the same `400`, and one for a parent that isn't
  visible the same `404`, whatever the reason.

### User preferences in Sharkfin

Each user's UI preferences are stored in Sharkfin, so they are the same on every device. The
rules are in
[`user_preferences.proto`](../proto/workfort/sharkfin/v1/user_preferences.proto), with cases in
[`sharkfin_user_preferences.json`](../contract-tests/sharkfin_user_preferences.json):

- **Sharkfin fills in the defaults.** `decisions_newest_first` is true until the user saves
  another value. Sharkfin writes every field, also when it is false.
- **`PATCH` changes only the fields that are set.** False is a value; absent keeps what is
  there. The answer has all preferences.
- **Other sessions follow.** `user_preferences.updated` goes only to the user's own other
  sessions and has all preferences. Read them again after a reconnect.
- **In TypeScript the names have a prefix:** `SharkfinUserPreferences` and
  `SharkfinUpdateUserPreferencesRequest`. In `@workfort/proto` the plain `UserPreferences` is
  Flow's, and the plain `UpdateUserPreferencesRequest` is Uplink's.

### Live Design in Sharkfin

An agent or a person shows a design in a channel while they work on it. The rules are in
[`live_design.proto`](../proto/workfort/sharkfin/v1/live_design.proto), with cases in
[`sharkfin_live_design.json`](../contract-tests/sharkfin_live_design.json):

- **The owner is who started it.** Sharkfin takes `owner_identity_id` from the authenticated
  caller; the username and type are for display. Only the owner publishes. The owner or an
  admin of the channel or Fort ends the session.
- **One source, matching the kind.** `attachment_id` for `artifact`, `preview_ref` for
  `web_preview` and `cad_live`. Both together are `400`. Neither is a signed URL, an upstream
  address or a credential.
- **Revisions only grow.** A publish whose `revision` isn't higher than the current one is
  `409`. Clients ignore older revisions too, and read the current state after a reconnect.
- **The end is final.** A publish to an ended session is `409`. An ended `web_preview` or
  `cad_live` can keep a last still image in `ended_snapshot_attachment_id`.
- **`can_write` is for one caller.** Only `GET /api/v1/live-designs/{id}` sets it: true when
  the session is live, its channel isn't archived and the caller may write to the channel.
  Absent is a no. Lists, events and other answers with a session never have it.
- **Two events.** `live_design.changed` carries the whole session to those who may read the
  channel. `live_design.error` goes only to the owner.
- **Preview access is asked per person.** A service of the Fort with the explicit capability
  `sharkfin:live_designs:check_access` sends the `preview_ref` and the person's exact verified
  `iss` and `sub`. Only `200` with `allowed` true is a yes, and only then are `status` and
  `session_id` set. Answers are `Cache-Control: private, no-store`.
- **A service can check a session's owner.** With the same capability, over mTLS,
  `POST /api/v1/live-designs/owner-check` takes the `session_id`, the `channel_id` and an
  optional `preview_ref`, and checks the owner that Sharkfin stored. An optional
  `expected_owner_auth_id` that isn't that owner's `auth_id` makes the answer `inactive`. The
  `outcome` is `live`, `inactive` or `indeterminate`. Only `inactive` lets the service end its
  own design, and only `live` grants anything and sets `status` and `session_id`. `can_write`
  is true only when the outcome is `live` and the owner may write to the channel now; absent
  is a no, for example in a read-only or archived channel. A failed call counts as
  `indeterminate`. Answers are `Cache-Control: private, no-store`.

### Link previews in Sharkfin

A message can show cards for the links in it. The types are in
[`message_api.proto`](../proto/workfort/sharkfin/v1/message_api.proto) and
[`socket.proto`](../proto/workfort/sharkfin/v1/socket.proto), with cases in
[`sharkfin_link_previews.json`](../contract-tests/sharkfin_link_previews.json):

- **Clients load nothing from the linked site.** `image_url` and `icon_url` are paths that
  Sharkfin serves, never a third-party URL, and an icon is never a raw SVG. `image_width` and
  `image_height` are those of the decoded image that is served.
- **The texts are untrusted.** They come from the linked page, so show them as plain text.
  `theme_color` is `#` and six hex digits, or empty.
- **Previews can come later.** With `link_previews_pending` true, the `message.link_previews`
  event follows. Its `link_previews`, `link_previews_pending` and `link_previews_removed` replace
  those of the message, also when they are absent.
- **`link_previews_removed`** means that the previews were removed from the message: show none.

### Service cards in Sharkfin

A service can send a message with a card that clients show instead of the text. The types and
rules are in [`service_card.proto`](../proto/workfort/sharkfin/v1/service_card.proto), with cases
in [`sharkfin_service_card.json`](../contract-tests/sharkfin_service_card.json):

- **Three layouts.** `layout` is `full`, `comment` or `slim` (one line). `tone` and `icon` are
  generic keys, and nothing in the card is specific to the service that sends it.
- **Read-only.** A card has links and nothing that answers, calls back or changes state. It can't
  be sent together with `a2ui` or a question card (`a2ui_prompt`).
- **`body` is always required** and says the same in plain text, for the CLI, MCP, search and push
  notifications.
- **Links** are `https://` or a path on the Fort that starts with a single `/`.
- **The texts are untrusted.** Show them as plain text, except `markdown`, and never as HTML.
- **Many items.** Clients show the first 3 `items`, then `<N> more` with a link to `action.url`.
  A sender can send all items, or only some and the number of the others in
  `items_overflow_count`.
- **An absent `service_card`** is an ordinary message.

### Profiles and auto-away in Sharkfin

People have an avatar and a custom status, can appear offline, and go away automatically. The
rules are in [`profile_status.proto`](../proto/workfort/sharkfin/v1/profile_status.proto), with
cases in [`sharkfin_profile_status.json`](../contract-tests/sharkfin_profile_status.json):

- **`avatar_ref` is stable, never a signed URL.** A new upload gets a new one.
  `GET /api/v1/avatars/{avatar_ref}` authorizes every read, then answers `302` with a fresh
  presigned URL straight to the object storage. Only with local storage does Sharkfin send the
  bytes itself.
- **Only the caller sees `appear_offline`.** It is in `MyStatus` and nowhere else: `UserStatus`,
  `UserProfileUpdated`, `ChatUser` and `UserPresence` have no such field.
- **A status never shows a user who appears offline.** In `PUT /api/v1/me/status` an absent
  `appear_offline` stays as it is; `false` turns it off. `DELETE` and a passed `expires_at` clear
  the text, the emoji and the expiry, and keep `appear_offline`.
- **One emoji.** `emoji` and `custom_emoji_id` together are refused.
- **Auto-away is separate from `presence_timeout`.** `0` is never. An absent preference is the
  policy's default, 300 seconds until an admin changes it.
- **A locked policy applies to everyone.** `PUT /api/v1/me/auto-away` is then `403`, also for
  admins. All members read the policy; `admin` and `super_admin` change it.
- **`ui_activity` says only that there was input.** Clients send it on `/ws` for genuine input
  in the foreground, throttled, with nothing in it.

### Message references in Sharkfin

`GET /api/v1/channels/{channel}/messages/{seq}/references` lists the later messages that link
to a message with `#channel#N` or `#channel/N`. The rules are in
[`message_references_api.proto`](../proto/workfort/sharkfin/v1/message_references_api.proto),
with cases in
[`sharkfin_message_references.json`](../contract-tests/sharkfin_message_references.json):

- **Needs the `history` permission.** The answer is `Cache-Control: private, no-store`, and
  listing moves no read cursor.
- **One `404` for the target.** Missing, deleted, redacted and unreadable are the same, on
  every page: a target that goes away between two pages is `404` on the next.
- **Later messages only, each once.** Later is by the stored `(created_at, id)`, with the
  global ID between equal times. A message never references itself, and an older one that is
  edited to link to the target isn't listed.
- **`N` is the whole number in the channel,** never a global ID, and `#general#12` isn't
  `#general#120`. Inline code and fenced code blocks are ignored.
- **References keep what they resolved to.** Sharkfin stores the channel's UUID and the seq when
  the message is posted, or when an edit adds the reference. Renames, edits of other text and
  restores change nothing, and a channel that takes an old name doesn't get its references. For
  older messages, only references that are beyond doubt are filled in.
- **Hidden messages leave no sign.** Access is applied as it is now, on every page, before the
  limit. There are no totals, and `next_cursor` is there only when the caller can read another
  message.
- **The cursor is authenticated** and bound to the caller, the target's channel UUID and seq,
  and the order. A changed one, or one of another list, is `400`. The limit may change between
  pages.

### Batch reactions in Sharkfin

`POST /api/v1/messages/reactions/batch` reads the reactions to several messages as the signed-in
caller. The types are in [`message_api.proto`](../proto/workfort/sharkfin/v1/message_api.proto),
with cases in
[`sharkfin_batch_list_reactions.json`](../contract-tests/sharkfin_batch_list_reactions.json):

- **Read-only.** It is a `POST` only to carry the IDs. The answer is
  `Cache-Control: private, no-store`.
- **At most 100 global message IDs,** counted as sent. More, or an ID that isn't positive, is
  `400` for the whole request. A duplicate is answered once.
- **Hidden messages leave no sign.** A message that is missing or that the caller can't read is
  left out of a `200`, without an error or a count.
- **Readable messages are always there,** also without reactions. Match the entries by
  `message_id`; their order isn't promised.

### Channel wakes in Sharkfin

A person's post in a channel can start agents that are offline, if they are opted in for
that channel. The rules are in [`wake.proto`](../proto/workfort/sharkfin/v1/wake.proto) (the
stream) and [`wake_channel_api.proto`](../proto/workfort/sharkfin/v1/wake_channel_api.proto)
(the opt-ins), with cases in
[`sharkfin_channel_wake_v1.json`](../contract-tests/sharkfin_channel_wake_v1.json):

- **A second event on the same stream.** `offline_channel_message` is a `WakeEvent` like
  `offline_mention`, which stays as it is. `body` and `resolved_handle` are always empty:
  subscribers don't get the text. A frame that breaks the rules is dropped.
- **Only people cause it.** The sender is an active, internal person whom the policy lets
  trigger wakes. Posts of agents, services and external accounts never do, so agents can't
  wake each other in a loop. DMs and archived channels don't count, and without an active
  policy nothing is sent.
- **Only agents are woken.** The target is an active, internal agent that is offline, opted
  in, able to read the channel and allowed by the policy. It is never an ephemeral worker: a
  post must not run a past job again.
- **One start per `(message_id, target_id)`,** across both events. A mention wins. The
  username is only for routing.
- **Live only.** Events that a subscriber misses while it is away aren't sent again, and the
  SSE id is no cursor. An event starts the agent and doesn't deliver the message: the agent
  reads that from Sharkfin with its own rights and cursor.
- **A check before every start.** An `offline_channel_message` has an opaque `target_proof`,
  made for one subscriber; without it the frame is dropped. Before each start, also a deferred
  one, the subscriber sends it with the event's `channel_uuid`, `target_id`, `target` and
  `message_id` to `POST /api/v1/wake/check-target`. Only a `200` with `"eligible": true`
  allows the start. A renamed target, a username that someone else has now, an opt-out (also
  with a new opt-in after it) and a bad proof all give the same `"eligible": false`, which is
  always written out. The check uses nothing up and gives no access. Mentions have neither
  proof nor check, and the proof is never logged or shown.
- **Opt-ins are off by default** and belong to a channel UUID and an identity ID. They are
  separate from watches, and `PUT` and `DELETE` are idempotent.
- **An agent opts itself in** for channels that it can read. It can always opt out by UUID,
  also after it has lost access.
- **An operator** needs to read the channel and to hold `sharkfin:policy:delegate`
  (`manage_roles`). They can remove agents that are no longer eligible without giving them
  access. Lists are filtered before paging.
- **Every change is in the audit log,** with who made it.

### Shared UI from Pylon

Pylon delivers the shared WorkFort UI, first the access editor, as one bundle
packaged into its own build. The rules, all in
[`shared_ui.proto`](../proto/workfort/pylon/v1/shared_ui.proto), with cases in
[`pylon_shared_ui_manifest.json`](../contract-tests/pylon_shared_ui_manifest.json):

- **No remotes.** Nothing a project, service or operator supplies adds a bundle or a
  URL. `asset_base_path` is always `/api/shared-ui/builds/{build_id}/` on the same
  Pylon, `entry_path` stays inside it, and `export_path` names an export, not a URL.
- **Signed-in routes.** Both routes need the caller's sign-in and are refused on the
  host names of hosted apps and for local apps. The manifest is `no-store`, and `404`
  when there is no bundle. Files are `private, max-age=31536000, immutable` with
  `nosniff`.
- **Strict builds.** An unknown or superseded `build_id` is `404`, after an upgrade as
  after a rollback. Pylon never answers with a file of another build, resolves no `..`
  and has no fallback page.
- **Checks before any code.** Before it fetches or runs code of the bundle, Scope checks
  the whole manifest, the interface version and the versions it has really loaded. For
  `@voidable/ui` and `@voidable/theme`, each on its own, it requires
  `compatibleSince <= built_with <= loaded`, or the exact same version while there is no
  trustworthy lower bound. Unknown and malformed versions are incompatible.
- **Interface version.** Scope uses the highest version that both sides support and that
  is at least the module's `min_shell_interface_version`. Without one, it doesn't load
  that module.
- **One build per session.** Scope pins one compatible `build_id` per Fort session, lazy
  chunks included, and clears it when the user switches Forts. It never reloads by itself
  over unsaved edits.
- **Nothing else breaks.** With a missing manifest, an offline Pylon or an incompatible
  bundle, sign-in, local bootstrap, recovery and all other apps keep working.

### Maintenance notices

The operator of a Fort tells its people about a planned rollout, a security patch or an
incident. The rules are in
[`maintenance_notices.proto`](../proto/workfort/pylon/v1/maintenance_notices.proto), with cases in
[`pylon_maintenance_notices_v1.json`](../contract-tests/pylon_maintenance_notices_v1.json):

- **Passive plain text.** A notice has no action, link or private Fort data. Clients show `title`
  and `body` as text only.
- **Always signed.** Publishing and revoking are the same call,
  `PUT /api/admin/maintenance-notices/{id}`, with an Ed25519 signature over
  `"workfort-maintenance-notice-v1\n"` and the exact `payload` bytes as they arrived. There is no
  unsigned fallback, also not for operators, and no `DELETE`.
- **Verify, then decode strictly.** `payload` holds the ProtoJSON of a `MaintenanceNoticePayload`.
  Pylon verifies and hashes the bytes as they arrived, never written again, and only then decodes
  them with `protojson.UnmarshalOptions{DiscardUnknown: false}`. It refuses unknown fields,
  unknown enum values, an `UNSPECIFIED` `action`, and a publication with an `UNSPECIFIED` `kind` or
  `severity`; a revocation leaves the content out. `wire.Unmarshal` ignores unknown fields, so don't
  use it for the payload.
- **The sender can only send.** The role `maintenance_notice` allows nothing but that `PUT`.
- **Old notices don't come back.** Revoking takes a higher `revision`. Pylon keeps the highest one
  for each issuer and ID, also after the notice was revoked or expired. A lower one is refused
  with `409`, and so is the same one with another payload.
- **Who sees it.** Every other signed-in caller, in `GET /api/services` and
  `GET /api/maintenance-notices`, also before `starts_at`. `GET /api/discovery` has none.
- **Dismissing** (`POST /api/maintenance-notices/{id}/dismiss`) hides exactly the active revision
  from the caller, on every device, and from nobody else. Pylon keeps it in its database, never the
  browser, and takes the viewer's identity only from the credentials; `issuer` in the request is the
  notice's. A higher revision shows again.

### Live Design previews in Pylon

A preview shows a running HTTP and WebSocket server to one signed-in viewer. The
rules are in [`preview.proto`](../proto/workfort/pylon/v1/preview.proto):

- **The owner registers, the viewer only refers.** The authorized owner of a service or VM
  registers the target and gets an opaque `preview_ref`. `CreatePreviewRequest` has no
  target field, so a viewer can't point Pylon at another VM or endpoint.
- **Sharkfin decides who sees it.** Pylon resolves `preview_ref` in its own store and asks
  Sharkfin (`POST /api/v1/live-designs/access-check`) for the signed-in viewer.
- **Relay-only mode,** without `parent_origin`: works without an `app_domain`. `origin` and
  `launch_url` are empty, and the client reads `/v1/previews/{id}/proxy`.
- **Web mode,** with `parent_origin`, which must be the Fort's configured origin: an isolated
  origin per preview under `app_domain`; `409` with `AppAccessError` without one.
- **The proxy is for the viewer who created the preview,** with their Fort session. Pylon
  removes every `Cookie` and `Authorization` header before it forwards a request.
- **Ending is immediate.** Deleting the preview or its target, or losing access in Sharkfin,
  also ends open HTTP requests and WebSockets.
- **Secrets.** `launch_url` and `ticket` are marked `debug_redact`. Never log them or store
  them in Sharkfin's history. The answers that carry or redeem them are `private, no-store`.
- **Frames.** `ServiceList.preview_origin_pattern` is what Scope puts in `frame-src`. It comes
  from Pylon's own configuration, and is absent when previews are unavailable.

### Certificate renewal without a pin file

`ServiceList.certificate_renewal` tells a client how to renew the Fort's CA certificates with a
hardware key, so nobody has to download or import a file.
[`certificate_renewal_descriptor.proto`](../proto/workfort/common/v1/certificate_renewal_descriptor.proto)
has the full rules; the renewal itself is
[`certificate_renewal.proto`](../proto/workfort/issuer/v1/certificate_renewal.proto).

- **Source.** An operator sets the descriptor with `PUT /api/admin/certificate-renewal`, and Pylon
  keeps it in its database. It never comes from a service's `/ui/health`.
- **Who sees it.** Every signed-in caller, in `GET /api/services`. `GET /api/discovery` doesn't
  have it. The field is absent when nothing is configured.
- **No trust anchor.** Every certificate in it must verify up to the root CA that the client
  already trusts for the selected Fort. A root that only the descriptor supplies is refused.
- **Check first.** `fort` and `identity_issuer` must match the selected Fort, `redirect_uri` is
  loopback only, `audience` isn't empty or the `client_id`, and `scopes` has no `openid` or
  `offline_access`. The plugged-in key must match a signing key by serial number and by the
  public point of its slot. All of this comes before the client asks for a renewal token, calls
  Prepare or asks for a PIN or touch.
- **Pins come from `current_cert_der`,** never from Prepare: the same subject, public key and
  name constraints, and no larger path length or longer validity. `max_validity_secs` can only
  shorten the validity; without it the current certificate's validity is the limit.
- **Other changes,** such as a new key, still need imported pins.

### Microfrontend verification

Scope's verifier tests an app in the production shell before it is published. The rules
are in [`microfrontend_verification.proto`](../proto/workfort/scope/v1/microfrontend_verification.proto)
and [`armory/v1/verification.proto`](../proto/workfort/armory/v1/verification.proto), with
cases in [`scope_microfrontend_verification.json`](../contract-tests/scope_microfrontend_verification.json):

- **Who owns what.** Scope owns the verifier and the report, Flow coordinates runs, and
  Armory decides about publication. `armory.v1` doesn't import the report: the ingest
  request has its type name, its digest and its exact bytes.
- **Digests, not versions.** The report names what was measured: the image's index and
  the platform manifest that ran, the manifest, the shell, the suite, and the journeys
  and fixtures inside the artifact.
- **Fail closed.** The receiver works the outcome out again and refuses a report that
  claims another. A mandatory case or its evidence that is missing is never a pass, and
  what wasn't tested, such as the source of an image, is always said.
- **The trusted suite is the measure.** Flow and Armory each keep the
  `MicrofrontendVerificationSuite` of every suite digest that they trust, as Scope
  published it. They compare a report's mandatory cases with it, never with the report's
  own list, and a listed shared package without a measurement is never a pass. A measured
  package that the page didn't load is there with nothing in `loaded`.
- **Findings.** Only a repeatable failure fails a case. Visual suggestions, version
  warnings and component diagnostics are kept apart from it.
- **One revision, one attempt.** A result counts only for the revision it names. An
  identical retry gives the same record, a different one is `409`, a late result for an
  older revision is `409`, and a rerun adds a record.
- **Evidence.** The report names objects in private storage, never content or a URL.
  The service that has the report issues short-lived signed links after an access check.
- **No authority.** A pass doesn't approve a submission or change what Scope trusts.

### Bound evidence

A report only claims where its evidence is. `IngestVerificationRequest.bound_evidence` is
what Flow checked itself, and Armory signs evidence links only with it. The rules are in
[`verification.proto`](../proto/workfort/armory/v1/verification.proto), with cases in
[`armory_verification_bound_evidence_v1.json`](../contract-tests/armory_verification_bound_evidence_v1.json):

- **Flow measures.** It reads each immutable object at the storage location agreed for the
  exact attempt and works out `digest`, `size_bytes` and `media_type` from the object, never
  from the report or from code of the app. It hands on the report's bytes as Scope wrote
  them.
- **All or nothing.** Absent or empty means unbound: the result is stored, and its evidence
  links are `409` (`evidence_unavailable`). Otherwise there is exactly one entry for each
  piece of evidence in the report, matched by `evidence_id`, with all five other fields
  equal. A duplicate, an extra, a missing or a different entry is `422`
  (`evidence_mismatch`), and nothing is stored. If Flow can't confirm every object, it
  sends none.
- **Retries.** For the same `(run_id, attempt_id)`, entries are compared by `evidence_id` in
  any order. The same ones give the same record with `200`. Any change is `409`
  (`conflicting_retry`), also bindings for a record that has none: they are never added
  later.
- **Two size limits.** The decoded report still has at most 1 MiB (`422`). The whole HTTP
  body has its own limit of 4 MiB (`413`, `too_large`), because a report of 1 MiB in base64
  with its bindings can be more than 2 MiB.
- **Receiver first.** An Armory that doesn't know the field refuses the request. So Armory is
  updated before Flow sends it, and a caller never repeats a request without its
  `bound_evidence` to get it accepted.

### Reading verification results

Armory shows stored results to the owner of a submission and to admins, and a few facts to
everyone. The rules are in
[`verification.proto`](../proto/workfort/armory/v1/verification.proto),
[`api.proto`](../proto/workfort/armory/v1/api.proto) and
[`catalog.proto`](../proto/workfort/armory/v1/catalog.proto), with cases in
[`armory_verification_read_v1.json`](../contract-tests/armory_verification_read_v1.json):

- **Who may read.** For an approved submission, the current owner of the app, so a transfer
  moves the results too; for any other, who submitted it; and admins. The same check
  decides about `Submission.verifications` in every response. For anyone else the answer
  is the same `404` as for an ID that doesn't exist.
- **The report is bytes.** `GetVerificationResponse.report` is what was handed in, never
  written again. `armory.v1` doesn't import Scope's type: the reader checks `report_type`
  and `report_digest`, and then parses strictly. A stored report that is damaged is an
  error, never left out.
- **Evidence.** A `POST` without a body gives a signed link for 5 minutes, directly to the
  storage. Armory first checks the stored report's digest, and a damaged report gives no
  link. It signs only if the trusted coordinator bound exactly this object (store, key,
  digest, size and media type) to the same attempt and evidence ID, so a key in a report
  isn't enough; otherwise it is `409` (`evidence_unavailable`). The bindings come with the
  report, see [Bound evidence](#bound-evidence). Links are
  neither stored nor logged. Someone who loses access gets no new link, but an old one
  works until it expires.
- **Comparisons.** A candidate result is compared only with a stable one of the same
  revision, platform manifest, suite, journeys and fixtures. Without one it is
  `not_compared`, which is never a clean result. `passed_to_failed` and
  `passed_to_inconclusive` are different. All of it is private advice: it stops no approval
  and delists nothing.
- **Public facts.** `CatalogApp.verification` comes only from stable results of the exact
  published revision, one entry per platform, without text from the report, IDs, keys or
  evidence. Absent means unknown, never passed, and a platform without an entry has no
  publishable result, which doesn't say that it wasn't tested. It changes neither what Scope trusts nor
  what it installs, and a reader that doesn't know it reads the catalog as before.
- **Not in the manifest.** Armory refuses a manifest with the key `verification`, also if
  it is `null`, and never stores it in one, so no manifest digest changes. The version
  behind the catalog's `ETag` rises in the same transaction as the record, and only if the
  public facts change.

### Security scans

Armory decides about publication with security scans too. They are apart from the tests
above: neither result stands in for the other. The rules are in
[`security_scan.proto`](../proto/workfort/armory/v1/security_scan.proto) and
`CatalogSecurityScan` in [`catalog.proto`](../proto/workfort/armory/v1/catalog.proto), with
cases in [`armory_security_scan_v1.json`](../contract-tests/armory_security_scan_v1.json):

- **Only the coordinator hands in.** The scan runs in an isolated job without a credential.
  Publishers have no field for a result, and a manifest with the key `security_scan` is
  refused (`422`, `invalid_manifest`).
- **Bound to the bytes.** A report names the submission revision, its `entry_digest`, and
  the digests of every platform of an image or of a workflow's bundle and pictures. Armory
  compares them with what it has (`subject_mismatch`).
- **Fail closed.** Armory works the status out again with the policy that it trusts itself. A
  check that the policy needs is either completed or in `missing_coverage`, and then the
  result is no pass. Critical and high findings are always in the report.
- **Newer versions win, not later arrivals.** The current record is the one with the newest
  policy, scanner and data, and then the latest scan. An old result that comes late replaces
  nothing, and a failure replaces a pass.
- **Redacted.** A finding says what kind of secret is where, never the secret, and what can
  be done about it (`remediation`). Findings are public. Reports and evidence are only for
  the owner and admins.
- **Public summary.** `security_scan` of an app or workflow has the status, versions, time,
  counts, the first 50 findings and what wasn't checked. Absent means unscanned, never
  passed. A waiver is shown with its reason and leaves the status "failed". It is in no
  `entry_digest`, so a new scan changes the `ETag` but not what an installation is pinned
  to. It uninstalls nothing.
- **Review.** `security_scan` of a submission and of its review is the same summary for the
  latest revision, for the owner and admins. An admin who publishes a revision with the
  status "failed" gives `security_waiver_reason` in `ApproveSubmissionRequest`, apart from
  `note`. It is public, is in the audit log and counts only for that `entry_digest`.
- **Paused installs.** `installs_paused` is true while a published entry has a critical
  finding without a waiver. Then installers start no new install and show a warning, with
  `advisory_id` and `advisory_summary` if they are set. What is installed keeps running.

### Security advisories

`security_scan` is only about the release that is published now. Advisories are about all
releases, also older and delisted ones. The rules are in
[`advisory.proto`](../proto/workfort/armory/v1/advisory.proto), with cases in
[`armory_advisories_v1.json`](../contract-tests/armory_advisories_v1.json):

- **No telemetry.** `GET /advisories.json` is one public file for everyone, with its own
  `ETag`. A Fort fetches all of it and compares it with its installations itself. It sends no
  ID, digest or number of what is installed.
- **Matched by digest.** An installation is affected if an advisory has its `entry_digest` or
  the digest of its content. Versions are never compared. Without a known digest the
  installation is unknown, never safe, so installers store the source, `entry_id`,
  `entry_digest` and content digests.
- **Only "withdrawn" ends a warning.** "Resolved" says that there is a fixed release, and
  "waived" that an admin of the Armory accepted the problem. What is affected stays so.
- **Newer versions win.** `advisory_version` only grows, and an advisory is never removed. A
  reader ignores a smaller version, and a failed request changes nothing.
- **Readers ignore unknown values.** With the `wire` helpers, an enum value that is added
  later reads as unspecified. A strict reader would lose the whole feed.
- **It stops nothing.** Installs are paused only by `installs_paused`, which is asked for
  right before an install. What is installed keeps running.
- **Watchlists are voluntary.** A signed-in user chooses the entries to get mail about.
  Armory adds none itself, and only that user can read the list.

### Release artifact delivery

An installer, such as Starport, gets the image of a published release as public files from
Armory's storage, also when the publisher's registry is offline. There is no API call for
it. The rules are in `ReleaseArtifactBinding` in
[`catalog.proto`](../proto/workfort/armory/v1/catalog.proto), with cases in
[`armory_release_delivery_v1.json`](../contract-tests/armory_release_delivery_v1.json):

- **Pin first.** `CatalogApp.release_artifacts` has the release ID, the base URL and, for
  each platform, the exact digests of the manifest and config. Only Armory writes it, it
  isn't in `entry_digest`, and a manifest that has it is refused (`422`,
  `invalid_manifest`).
- **Fixed paths.** `<artifact_base_url>/manifests/sha256/<hex>` for a manifest and
  `<artifact_base_url>/blobs/sha256/<hex>` for a config or layer. The files are public and
  never change (`Cache-Control: public, immutable`), and no Armory server passes them on.
- **Three digests.** `entry_digest` is of the catalog entry, `source_index_digest` of the
  source image's index (absent if it has none) and `platform_manifest_digest` of the
  manifest that is installed. None can stand in for another.
- **Check before use.** The installer checks the size and digest of the manifest, config
  and layers, starting from the pinned `platform_manifest_digest`, and that the config is
  for the platform. It skips blobs that its registry already has, and pushes the manifest
  last. Any mismatch fails the install.
- **Delisting** removes the release from the catalog, deletes its manifests and purges the
  edge cache, so a new install fails with a `404`. Objects that another published release
  also has stay.

### Browser control

A user lends one browser tab to an agent. The rules are in
[`browser_bridge.proto`](../proto/workfort/scope/v1/browser_bridge.proto), with cases in
[`scope_browser_bridge_v1.json`](../contract-tests/scope_browser_bridge_v1.json):

- **Frames.** A 4-byte big-endian length and then binary Protobuf, whatever the chunks of
  the tunnel are. The length is checked before anything is allocated: at most 16 KiB for
  the hello, 256 KiB for a request and 1 MiB for a response. The hello can only lower that.
- **One stream, one session.** The hello has the `session_generation`. Any other one is
  refused, and nothing is replayed after a reconnect.
- **The user picks the tab,** in Scope. No message names a tab, a debugger command or a
  path of the user's machine. When the tab closes, the session ends, the grant stays, and
  Scope takes no other tab instead.
- **One terminal response per request.** A cancel has its own answer, which says whether
  the request was still waiting, was interrupted or had already completed.
- **Effects not known.** After an interrupted action or a lost answer, nobody sends the
  action again automatically.
- **Bounded queue.** Actions run one at a time, and Scope chooses how many may wait. One
  more gets `QUEUE_FULL` and never touches the page. The accepted ones stay, and `cancel`
  and Stop still work.
- **Iframes have their own origin.** The user's approval of a page doesn't cover them. A
  file goes only into a document whose own origin the file is approved for, checked right
  before attaching. Screenshots leave out iframes that aren't approved, or are refused.
- **Approved files.** With the capability for uploads, `list_approved_files` gives the
  files that the user shares now, in pages that fit in one frame: opaque ID, size, and a
  relative path only for display. A cursor is good only in its session. The content of a
  file never goes over the stream.
- **All files or none.** An upload names its files by `file_id` or by `file_ids`, never
  both. Scope checks the approval and origin of all of them before it attaches any.
- **Orders.** Placing orders unattended is a separate authorization. Guidance to stop at
  the cart doesn't block a payment.

### Shell commands

A user lends one shell of their machine to an agent. The rules are in
[`shell_bridge.proto`](../proto/workfort/scope/v1/shell_bridge.proto), with cases in
[`scope_shell_bridge_v1.json`](../contract-tests/scope_shell_bridge_v1.json):

- **Frames and sessions** are as in [Browser control](#browser-control), with the same
  limits: 16 KiB for the hello, 256 KiB for a request and 1 MiB for a response.
- **Only Scope binds the shell.** The hello says which dialect to write commands in:
  `posix`, `wsl:<distro>` or `powershell`. No message chooses or reports an account, a way
  of isolation or an approver, and none opens a port or a tunnel. When the user changes
  the target or the isolation, the session ends.
- **Pipes, no terminal.** Each command gets a new shell with empty standard input. Output
  comes as raw bytes while the command runs, and none is left out: a client that doesn't
  read makes the command wait.
- **How a command ends.** One that started ends with `exec_result`, also when it timed out
  or was cancelled. An error says that it never started, or that Scope can't say how it
  ended. It succeeded only with an `exit_code` of 0 that is there.
- **No timeout unless the client sets one.** `cancel`, Stop and the end of the stream end
  the whole managed job. This is no sandbox and undoes nothing.
- **No other way instead.** When the isolation that the user chose isn't possible, the
  command is refused and never runs in another way.
- **Bounded queue, nothing replayed,** as for the browser.

Version 2 adds requests for commands that run as root, with cases in
[`scope_shell_bridge_v2.json`](../contract-tests/scope_shell_bridge_v2.json):

- **Two rights, `EXEC` and `SUDO`,** each on its own or both. The hello has only what the
  agent may do, and Scope checks it again for every request (`CAPABILITY_DENIED`). With only
  `SUDO` there is no shell: `dialect` is empty and `max_command_bytes` is 0. Version 1 never
  has `SUDO`.
- **Short requests.** `sudo_submit` returns an ID at once; `sudo_status`, `sudo_output` and
  `sudo_cancel` use it, also in later sessions. No stream waits for people, and the end of a
  stream cancels nothing.
- **Nobody says who asks.** There is no field for a requester, a Fort, an agent to wake or
  another account. Scope takes them from its connection and from Nexus's `stream_open`, and
  another agent's request looks like none (`SUDO_NOT_FOUND`).
- **Typed, never a shell line.** `argv` and an optional `script`; `reason` is only for the
  admin to read. Scope never looks for `sudo` in the text of an `exec`.
- **No approval here.** Admins decide with [`sudo_approval.proto`](../proto/workfort/scope/v1/sudo_approval.proto)
  or [`remote_approval.proto`](../proto/workfort/scope/v1/remote_approval.proto), which show
  the verified Fort and agent in `fort_requester` and always require Review for them. A
  `RemoteApprovalRequest` with it has `version` 2, so older approvers refuse it
  ([cases](../contract-tests/scope_remote_approval_v2.json)).
- **Taking the right back** cancels what hasn't started, also when it was approved. A command
  that has started runs to its end.
- **Larger requests:** 1.25 MiB instead of 256 KiB, for a script of up to 1 MiB.

### Mobile push from Flow

Flow and Sharkfin each wake mobile devices through the push relay, with contracts of
the same form in their own packages. The rules for Flow, all in
[`push_api.proto`](../proto/workfort/flow/v1/push_api.proto), with cases in
[`flow_push_api.json`](../contract-tests/flow_push_api.json):

- **Independent sender.** Flow has its own Ed25519 key for its DPoP proofs, its own
  registrations and its own replay cursor, never shared with Sharkfin, and wakes
  devices also when Sharkfin is down. A device enrolls at the relay once, and creates
  a separate grant, bound to one sender key and with its own opaque route, for each
  Fort, account and service.
- **Zero-content wakes.** The device gets only `{"v":1,"route":"<opaque>"}`: no
  approval data and no authority.
- **Coalesced wakes.** Flow wakes because of the recipient's stored notifications, not
  because of a WebSocket callback. Wakes can be merged, repeated, late or lost, so one
  covers **all** pending requests: the device reads `GET /v1/me/notifications` until
  `has_more` is false, and also when the app is resumed.
- **Authenticated pull.** Flow checks again at the time of the request what the caller
  may see and what is still pending. Requests that were decided or have expired are
  left out, and `dismissals` takes them off devices that already show them. Approving
  and rejecting stay as they are, with an `ApprovalSignature` where the gate requires
  one.
- **One cursor for WebSocket and push.** `since` and the notification IDs are those of
  `GET /v1/notifications/subscribe?since=<id>`, so the device shows what comes over
  both only once.
- **Secrets.** `wake_token` and `endpoint_url` are marked `debug_redact` and are in no
  answer, log or UI.

### Shared resources in Flow

The service that owns a live resource tells Flow when it was shared with an agent or taken
back, and Flow wakes that agent. The rules are in
[`resource_share_api.proto`](../proto/workfort/flow/v1/resource_share_api.proto), with cases
in [`flow_resource_share_events.json`](../contract-tests/flow_resource_share_events.json):

- **Flow knows the source and writes the notice.** `source_service` comes from the caller's
  credentials, and the text from a fixed template. There is no prompt, and no tab title, URL,
  serial, IP address, access code or endpoint in any field.
- **A notice is neither an instruction nor access.** The owner of the resource still checks
  every use. If Flow is missing or fails, sharing and revoking work as before.
- **One notice per `(source_service, resource_id, recipient_agent_id, version)`.** Retries
  are coalesced, and `revoked` cancels a `shared` notice that is still undelivered.
- **A revocation never wakes a dormant VM.** Callers send `online_only` with it, and Flow
  applies it to every `revoked` event.
- **Session-only devices are quiet by default.** With `notify_direct` in
  `PutRemoteDeviceSessionGrantsRequest`, Nexus notifies the agents that the request adds
  directly: never teams, never agents that were in the list, and nobody if it adds more than 5.
  An older Nexus ignores the field and stays quiet.

### Escalations in Flow

When a work item needs a person's attention, Flow opens an episode and asks an adapter, another
service of the same Fort, to reach someone. Flow doesn't know how or whom. The rules are in
[`escalation.proto`](../proto/workfort/flow/v1/escalation.proto), with cases in
[`flow_escalation_v1.json`](../contract-tests/flow_escalation_v1.json):

- **Commands go only to a registered adapter.** An admin registers it, and Flow finds it through
  Pylon. `adapter_service` is a service ID, never a URL. Flow's durable outbox delivers the
  commands of an episode in order and at least once.
- **Stop wins.** `ACKNOWLEDGE` and `CANCEL` stop their generation for good, even when they arrive
  before its `TRIGGER`.
- **A receipt is all an adapter can send.** It counts for one `(episode_id, episode_generation)`,
  and only from the service that the episode names (`403` otherwise). It gives no
  `work_item:transition` and no other right on items or comments.
- **Each receipt is recorded once.** A retry with the same `idempotency_key` answers
  `duplicate`. An old generation, or the same key with another request, is `409`: don't retry.
- **The first close wins.** A receipt for a generation that is already closed is recorded, but
  doesn't change the episode's state.
- **Acknowledging never resolves the work item.** It only stops the paging.
- **People acknowledge through Flow's own authorization**, never by text in a chat. Names in
  `acknowledged_by` and `responder_label` are labels: they prove nothing.
- **`summary` is the only text an adapter may show or read out.** It has no item text, secret or
  URL.

### Direct uploads in Flow

When Flow keeps its files in an object storage, clients send the bytes of a work item's file
straight there. The rules are in
[`item_attachments.proto`](../proto/workfort/flow/v1/item_attachments.proto), with cases in
[`flow_attachment_uploads.json`](../contract-tests/flow_attachment_uploads.json):

- **Init, `PUT`, commit.** Init gives an `upload_id` and a presigned `upload_url`. The client
  sends the bytes there, then commits the upload and gets the `WorkItemAttachment`. Flow checks
  the caller's rights at init and again at commit.
- **Send `headers` exactly as they are**, without Flow's credentials (`credentials: 'omit'`).
  Scripts in a browser can't set `Content-Length`; the browser sets it from the body, so the
  body must have exactly `size_bytes`.
- **The declared type and hash are claims.** `content_type` never makes a file show inline;
  only a check of the stored bytes does. `sha256` doesn't prove what is stored.
- **Commit is idempotent.** After a lost answer, send it again: it is the same attachment.
- **`upload_url`, `url` and `download_url` are secrets while they work.** `debug_redact` marks
  them, but not every logger honors it: never log these messages whole.
- **`url` and `download_url` have two forms.** Relative to Flow's base URL, which can redirect
  to the storage, or an absolute `https://` URL of the storage. Readers accept both.
- **The old upload stays.** Without an object storage, and on an older Flow, clients use
  `POST /v1/items/{id}/attachments`.

### Direct uploads in Hive

When Hive keeps its attachments in an object storage, clients send the bytes of a document's
file straight there. The rules are in
[`document_api.proto`](../proto/workfort/hive/v1/document_api.proto), "Direct uploads", with
cases in [`hive_attachment_uploads.json`](../contract-tests/hive_attachment_uploads.json):

- **Init, `PUT`, commit.** Init gives an `upload_id` and a presigned `upload_url`. The client
  sends the bytes there, then commits the upload and gets the `DocumentAttachment`. Hive checks
  the caller's rights at init and again at commit.
- **Send `headers` exactly as they are**, without Hive's credentials (`credentials: 'omit'`).
  Scripts in a browser can't set `Content-Length`; the browser sets it from the body, so the
  body must have exactly `size_bytes`.
- **The declared type is a claim.** `content_type` never makes a file show inline; only a check
  of the stored bytes does.
- **`DocumentAttachment.sha256` can be empty.** Hive fills it only when the hash was verified
  against the stored bytes, never from the hash that the client declared or from an ETag.
  Readers that compare hashes must treat an empty one as unknown.
- **Commit is idempotent.** After a lost answer, send it again: it is the same attachment.
- **`upload_url` is a secret while it works.** `debug_redact` marks it, but not every logger
  honors it: never log the answer of init whole.
- **The old upload stays.** Without an object storage, and on an older Hive, clients use
  `POST /v1/documents/{id}/attachments`.

### Runtime settings of Flow

Flow keeps its operational toggles in its database: auto switch, the wake controller and
whether it advertises its notification path. The defaults of workers on Nexus and Flow's
connections to Nexus are there too. The rules are in
[`runtime_settings.proto`](../proto/workfort/flow/v1/runtime_settings.proto), with cases in
[`flow_runtime_settings_v1.json`](../contract-tests/flow_runtime_settings_v1.json):

- **Global rights.** `GET /v1/settings/runtime` needs `settings:read`. `PATCH` needs both
  `settings:read` and `settings:write`, because it answers with all settings. Only a rule
  with the project `*` that isn't limited to instances gives them. Such a rule with
  `policy:operate`, `policy:super_admin` or `*` gives both, without naming them. A rule for
  a project or an instance never does, whatever it holds, and neither does a project role or
  being a WorkFort service: a service identity needs a global grant too.
- **Admins give these rights.** `policy:operate` may change who has them: with a rule that
  gives them, or with the members of a group that has them. A global rule for `*` also gives
  `policy:super_admin`, so only `policy:super_admin` may change such a rule or its groups.
- **One seed.** The flags and the environment are read once, at the first start, and stored
  as revision 1 with a durable mark. After that they do nothing, also when every setting is
  `false` or off.
- **Required revision.** `expected_revision` is the `saved_revision` the caller read.
  Missing or not the latest is `409` (`stale_revision`), and nothing changes.
- **Presence.** A setting left out of a `PATCH` is unchanged; an explicit `false` or
  `AUTO_SWITCH_MODE_OFF` is stored. Flow refuses unknown fields and modes (`422`).
- **Saved is not applied.** A `200` means saved. While `applied_revision` is behind
  `saved_revision`, `apply_error` says why, and a client shows the change as pending.
- **Dry run has effects.** In `AUTO_SWITCH_MODE_DRY_RUN`, `pool_reset` rules can still fire.
  A client that offers the mode says so.
- **Health.** Flow's health says only that it is degraded. `apply_error`, the settings and
  the revisions need `settings:read`.
- **Safe reload.** Flow applies one revision at a time, so a late older one never undoes a
  newer one. Toggling never leaves two of a loop running.
- **Wakes.** `wake_controller` off suspends only automatic starts, also those for schedules
  and retries. Wakes can still be acknowledged, and they expire as usual. Turned on again,
  Flow starts agents only for wakes that are still waiting, valid and needed, under the usual
  hold rules, and never twice for the same wakes.
- **Not here.** The projects of worker resources stay in `/v1/worker-resources`, and there
  are no forge credentials.

For the worker timeout of the Fort, `worker_timeout_seconds`:

- **`0` is unlimited.** The default is `7200` (2 hours), and there is no upper limit: every
  `uint32` is valid. The field is `optional`, so a `GET` has an explicit `0`. If it is
  missing, Flow is older and doesn't know the setting; a client never shows that as unlimited.
- **Presence.** Left out of a `PATCH`, the stored value is unchanged. `0` sets unlimited, and
  any other value sets that time in seconds.
- **Seeded once.** It has a durable mark of its own, so a database that was seeded before the
  setting existed gets it too, as the next revision. Without the flag that is `7200`; an
  explicit `0` stays `0`. After that the flag does nothing.
- **New workers only.** Running workers keep the timeout they started with.
- **An instance goes first.** Its `runtime.max_duration_sec`, if set, is used instead, also if
  it is `0` (unlimited).
- **On Nexus.** Flow adds its buffer for wrapping up to a timeout that isn't `0`, and sends at
  most `2147483647`, because `max_duration_sec` there is an `int32`. The setting stays as stored.

For workers and jobs on Nexus:

- **Imported once.** A Flow that was seeded before these settings existed stores their flags
  at the first start that knows them, as the next revision, with a durable mark of their own.
  Without URLs in the flags it takes the servers of an explicit `--nexus-config-dir`. After
  that an empty value stays empty, and servers are never looked up again. One bad value stops
  that start and stores nothing.
- **Presence of lists.** Each list has a message of its own in a `PATCH`. Left out, the list
  is unchanged; present, it is replaced as a whole, and `{}` clears it. `""` clears a string.
  So a client that knows only the first settings leaves these as they are.
- **Trusted Nexus destinations.** Every Nexus URL (`nexus_urls`, `default_nexus_jobs_url`,
  `scoped_nexus_jobs_urls[].url`) is an explicit trusted `http` or `https` origin. Flow
  refuses (`422`) userinfo, a path, a query, a fragment or a host that is neither a valid name
  nor a real IP address, and follows no redirect to another origin.
- **An admin (`policy:operate`) trusts a server.** They approve an origin for one credential and
  one purpose (workers, jobs or webhook replays) with `PATCH /v1/settings/nexus-origins`; the
  rules are in [`nexus_origins.proto`](../proto/workfort/flow/v1/nexus_origins.proto).
  `settings:write` only chooses among approved servers, else `422` (`untrusted_origin`). Flow
  checks before every use, also for a credential it falls back to and for replays, and sends
  nothing if one of the credentials isn't approved. The first approvals come once from the
  operator's configuration, with the credentials really in use, also the service token for
  workers or jobs; no flag adds one later. An approval is for the slot of a credential, so a
  key rotated in the same slot keeps it; another slot or purpose needs its own.
- **Revoking works at once.** An admin can remove an approval also while runs, jobs
  or configs use the server; that is never `in_use`. They stay pinned to it and are blocked:
  Flow sends nothing more for them, not even a cancellation, never moves them to another
  server or credential, and never counts them as done. That holds over a restart, until the
  approval is added again. `blocked` in the answer has each such server and purpose, also the
  servers whose missed webhook events are unavailable. To end all contact, remove all
  approvals of the server together.
- **No secrets or host paths.** Neither the settings, the answers, the audit events nor
  `apply_error` have secrets, tokens or paths on the host, and a `422` never repeats the
  refused value. Webhook secrets, the jobs token and TLS files stay in the operator's files
  and environment. A subscription is only its ID (`wh_...`), which the secret is bound to.
- **Default and scoped job destinations.** `default_nexus_jobs_url` takes the jobs of every
  project and never comes from a position in a list. If it is empty, a job that names no URL
  is refused. A URL in `scoped_nexus_jobs_urls` takes only jobs of the `prj_...` and
  `ins_...` IDs in its `scopes`, of which it needs at least one. Reordering never widens
  access.
- **Worker resources stay authoritative.** `nexus_worker_shares` assigns nothing. Flow checks
  the shares that workers would really get, after the overrides of instances and routing
  (also `--nexus-routing-shares`), against the owners in `/v1/worker-resources`, in the
  `PATCH` (`422`), when they change and at every start of a worker. For `<parent>/<folder>` the
  records with that name and with `<parent>/*` count, and an owner in either is enough; one for
  the bare parent doesn't count. A record without owners allows nobody.
- **Pinned runs and references.** Runs and Nexus jobs stay with the node URL and the webhook
  subscription they started with, also while Flow reconciles. Flow refuses (`422`, `in_use`)
  to remove a URL, a scope or a subscription from the settings that an active run or the config
  of an instance still refers to, even if another URL remains. That check is serialized with new
  runs, jobs and configs, so neither can overtake the other.
- **Local workers.** `--worker-runtime=local` needs none of these settings, and changing them
  never switches the runtime or touches local workers.

### Mail in Uplink

Uplink isn't running yet, so its routes are here and not in the counts of
[Endpoints per service](#endpoints-per-service). The rules, all in
[`admin.proto`](../proto/workfort/uplink/v1/admin.proto),
[`inbox_import.proto`](../proto/workfort/uplink/v1/inbox_import.proto),
[`mail.proto`](../proto/workfort/uplink/v1/mail.proto),
[`events.proto`](../proto/workfort/uplink/v1/events.proto) and
[`preferences.proto`](../proto/workfort/uplink/v1/preferences.proto), with cases in
[`uplink_v1.json`](../contract-tests/uplink_v1.json) and
[`uplink_inbox_import_v1.json`](../contract-tests/uplink_inbox_import_v1.json):

- **Requests are read strictly.** An unknown field, parameter or enum value is a `400`, also
  an enum sent as a number. No request names a Fort or an actor. Refusals are `Problem`.
- **Every change of a resource with a `revision` needs `expected_revision`,** also a `DELETE`
  (in the query). A stale one is a
  `409`. In a `PATCH`, left out means unchanged; lists and caps are inside a message, and `{}`
  clears them.
- **Administration never gives content.** A sensitive mailbox opens only with a direct grant
  that names the person, the permission and that one mailbox, on every route that shows
  something of it.
- **An agent gets into a mailbox only by its own grant.** That is the `AGENT` mailbox that it
  is assigned to, or a `HUMAN` one whose owner lets it in, sensitive or not. Both take a
  direct grant that names the agent, the permission and that one mailbox, and a fresh Hive
  directory that says `ACTIVE`. Bundles, teams, roles and wildcards don't count for it, so by
  default a `HUMAN` mailbox is closed to agents.
- **Seeing a draft isn't changing it.** Drafts, their events and the links of their
  finalized files need the right to read the mailbox, and `draft` or `approve_send`. Changing
  one needs `draft`.
- **What an agent wrote needs approval, unless a person authorized it to send.** An agent
  changes only drafts that it created, and such a draft needs review and `approve_send` also
  after a user edited it. An author of an unknown kind counts as an agent. Only users call
  `submit`; a session proves which user calls, not that a person is there.
- **People decide what an agent may send alone.** An `AgentSendAuthorization` is for one agent,
  one mailbox that it may read by its own grant (`HUMAN` or `AGENT`), one sender and one
  Reply-To. Only a person with a direct
  `uplink:mailbox:authorize_send` makes, changes or revokes one; no permission given to an
  agent stands for it. The person chooses anyone (`ANY`) or a list of exact addresses
  (`ALLOWLIST`), and no limit (`UNLIMITED`) or given limits (`LIMITED`). Uplink adds no ceiling
  of its own. A missing mode, an empty list and a `0` are refused, never read as "anyone" or
  "no limit". It stays until someone changes or revokes it, also when the person who chose it
  loses their rights.
- **An address has one form.** Uplink puts the addresses of drafts, senders, Reply-To and
  allowlists in lowercase ASCII, also before the `@`. Plus-tags, aliases and subdomains are
  other addresses. A submission has each recipient once, in the order `To`, `Cc`, `Bcc`; that
  one set is what is checked, counted, reserved, released and reported. Without a recipient
  nothing can be submitted.
- **An agent submits on its own route.** `submit-authorized` takes the draft's revision and
  `snapshot_hash`, the authorization and its revision, and an idempotency key. One recipient
  that isn't allowed stops the whole message, also in replies and forwards. Limits are
  reserved in the transaction that queues it.
- **A limit never goes away by leaving it out.** An update with `LIMITED` keeps each limit that
  it doesn't name. Removing one takes its `clear_` field, and removing all takes `UNLIMITED`.
- **Revoking stops what is queued.** A submission is bound to one revision of the
  authorization. If that was revoked or changed before the provider was ever called, nothing is
  sent: `REVOKED_BEFORE_DISPATCH` with `AUTHORIZATION_REVOKED`, and the reserved recipients are
  given back once.
- **Revoking doesn't settle what is unknown.** If the provider may have the message
  (`AMBIGUOUS_RECONCILING`), a revocation or change sends nothing more and leaves the rest: the
  outcome stays unknown, accepted recipients stay accepted, and all stay reserved. Uplink may
  still ask the provider what it took. It is never shown as `REVOKED_BEFORE_DISPATCH`.
- **An authorization isn't an approval.** `Submission.agent_authorization` says who let the
  agent send, and is never there together with `approved_by`, the person who approved that
  very draft.
- **Writers can look up their senders.** `GET /v1/sender-identities?mailbox_id=` works without
  `uplink:provider:manage` for a caller who may read that mailbox and draft or send in it. It
  also works for a person who may read it and has a direct
  `uplink:mailbox:authorize_send`, to choose the sender of an `AgentSendAuthorization`; that
  gives no other right. It lists only the verified and enabled identities of that mailbox. The
  full list and every change stay with `uplink:provider:manage`.
- **A mailbox can't be opened by editing it.** `mailbox_class` and `assigned_agent_id` never
  change, `sensitive` never goes back to `false`, and an address can't be taken from another
  mailbox.
- **Each direction of a domain is verified alone.** The proof is Uplink's own and bound to
  domain, connection and `binding_revision`; a new connection invalidates it. Receiving also
  needs evidence of the real envelope recipients, which DNS records and signed webhooks
  aren't.
- **A Fort admin decides about quarantined mail.** With `uplink:quarantine:manage` a person sees
  the claimed sender, recipients and subject in the list, and the text and the names of the
  attachments in `GET /v1/quarantine/{quarantine_id}`. Reprocessing without `target_mailbox_id`
  takes only a destination that Uplink can prove; with it, the mail is released into that
  mailbox. A release proves nothing about the mail, and doesn't let the admin read the mailbox.
- **A whole inbox can go to one mailbox, when a person says so.** A sign-in to an IMAP or POP3
  account doesn't prove who its mail was sent to, so without an import it goes to quarantine.
  A connection has at most one `ACTIVE` `InboxImportBinding`, for exactly one mailbox. One
  `PUT` with `mailbox_id` and `import_mode` starts it; `import_mode` says whether old mail comes
  too, and is never guessed. A preview is optional. It shows everyone who can read that mailbox,
  in pages, and that forwards, aliases and Bcc mail come along. The `PUT` may send back what the
  person saw: the revisions, the `account_fingerprint` and a `consent_digest` over all of it,
  with every reader. If something that it sends has changed, it is a `409` and nothing happens.
  `confirm` and `acknowledges_whole_inbox` are ignored, and stay for older clients.
  Preview, `PUT` and revoke are for people who may manage both the connection and the mailbox.
- **A `consent_digest` works once.** The digest and the page tokens also cover the connection's
  last import revision, even of a revoked binding. A `PUT` with a digest that is sent again
  after a revocation is a `409`.
- **The readers are complete, or there is no preview and no import.** A sensitive mailbox has only
  the people and agents with a direct `uplink:mailbox:read_sensitive`. If Uplink can't read the whole directory, the
  answer is `503` `directory_unavailable`. The consent doesn't freeze access: whoever may read
  the mailbox later can read imported mail too, and clients say so.
- **`NEW_ONLY` starts in the `PUT`.** Uplink stores what the inbox has at that moment with the
  binding, so mail that arrives before the first poll is imported. If the inbox can't be read,
  the answer is `503` `provider_unavailable` and nothing changes.
- **An import proves nothing.** It verifies no domain, lets nobody send, and gives nobody the
  right to read. `inbound_provenance` says whether a delivery came by a proven envelope
  (`ENVELOPE_VERIFIED`) or by an import (`INBOX_IMPORT`); unknown counts as not verified.
  Another account behind the same connection ends the import, and so does another folder of the
  same account. Uplink checks both again when it stores a message. After a revocation nothing
  more comes in, and what was imported stays. No message has a password or `credential_ref`.
- **No HTML in mail that came in.** Texts are plain Unicode that the client escapes; formatting
  comes as typed `body_blocks` with `http`, `https` and `mailto` links only.
- **A draft may have rich text.** `body_html` is optional beside `body_text`; absent or empty
  means plain text only. Uplink sanitizes it when it sends, and makes a message with a
  `text/html` and a `text/plain` part. The `snapshot_hash` covers it. A client that shows it
  sanitizes it too, because an agent may have written it.
- **Important is a flag of the mailbox.** Uplink sets `is_important` from fixed signals, and a
  `PATCH` with `is_important` marks a delivery as important or not; left out, it stays as it is.
  `important_only` lists only those, together with the other filters. The flag proves nothing
  about the sender.
- **Deliveries don't know of each other.** `bcc` is only in the mailbox that sent the message.
- **Files go straight to and from storage.** `finalize` checks the stored bytes and pins that
  version, so a later `PUT` changes nothing. Only the caller of the upload intent can
  finalize it, also when repeating the call. Clients call `upload_url` over `https` with
  `credentials: 'omit'`, and the bucket's CORS rules allow `PUT` and `required_headers` from
  `*`, because desktop and Android shells have local origins.
- **What was reviewed is what is sent.** `submit` takes the revision, the `snapshot_hash`
  and an idempotency key; `confirm` is optional and ignored. The same request
  returns the recorded submission after the rights were checked again; anything else for a submitted draft is a `409`. Dispatch
  checks the rights once more.
- **Each recipient has its own outcome.** An event changes only the recipients that it names,
  and only queued and deferred ones are tried again.
- **Events are IDs only.** Uplink checks the right to the resource before each one, on an open
  stream too.
- **Preferences are the caller's own.** `/v1/preferences` is for users only and needs no
  permission; no request names a user. `folded_priority_sections` are the folded sections of
  the Priority Inbox, empty when nothing was ever saved. A `PUT` replaces the whole list
  without a revision; a repeated section counts once, and `UNSPECIFIED` is a `400`.

Webhooks from providers have two routes, for inbound mail and for delivery, deferral, bounce
and complaint events. A provider with only one webhook may use either for both. Both check
the signature over the raw body and the signed timestamp, then store the event durably and
once by its event ID, and only then answer `200`.

| Method | Path | Type, or why none |
| --- | --- | --- |
| GET | `/ui/health` | `ServiceManifest`, with `ui_hash` |
| GET | `/v1/storage/usage` | `StorageUsage` |
| any | `/v1/policy/shared/...` | `PolicyService` ([policy](policy-v1.md)) |
| GET | `/v1/providers` | `ListProviderConnectionsRequest` (query) → `ListProviderConnectionsResponse` |
| POST | `/v1/providers` | `CreateProviderConnectionRequest` → `ProviderConnection` |
| GET | `/v1/providers/{connection_id}` | `ProviderConnection` |
| PATCH | `/v1/providers/{connection_id}` | `UpdateProviderConnectionRequest` → `ProviderConnection` |
| DELETE | `/v1/providers/{connection_id}` | `DeleteProviderConnectionRequest` (query) |
| GET | `/v1/providers/{connection_id}/quota` | `ProviderQuotaStatus` |
| GET | `/v1/providers/{connection_id}/inbox-import` | `GetInboxImportResponse` |
| POST | `/v1/providers/{connection_id}/inbox-import/preview` | `PreviewInboxImportRequest` → `PreviewInboxImportResponse` |
| PUT | `/v1/providers/{connection_id}/inbox-import` | `SetInboxImportRequest` → `InboxImportBinding` |
| POST | `/v1/providers/{connection_id}/inbox-import/revoke` | `RevokeInboxImportRequest` → `InboxImportBinding` |
| GET | `/v1/domains` | `ListDomainsRequest` (query) → `ListDomainsResponse` |
| POST | `/v1/domains` | `CreateDomainRequest` → `Domain` |
| GET | `/v1/domains/{domain_id}` | `Domain` |
| PATCH | `/v1/domains/{domain_id}` | `UpdateDomainRequest` → `Domain` |
| DELETE | `/v1/domains/{domain_id}` | `DeleteDomainRequest` (query) |
| POST | `/v1/domains/{domain_id}/verify` | `VerifyDomainRequest` → `Domain` |
| GET | `/v1/sender-identities` | `ListSenderIdentitiesRequest` (query) → `ListSenderIdentitiesResponse` |
| POST | `/v1/sender-identities` | `CreateSenderIdentityRequest` → `SenderIdentity` |
| PATCH | `/v1/sender-identities/{sender_id}` | `UpdateSenderIdentityRequest` → `SenderIdentity` |
| DELETE | `/v1/sender-identities/{sender_id}` | `DeleteSenderIdentityRequest` (query) |
| GET | `/v1/suppressions` | `ListSuppressionsRequest` (query) → `ListSuppressionsResponse` |
| POST | `/v1/suppressions` | `CreateSuppressionRequest` → `SuppressionEntry` |
| DELETE | `/v1/suppressions/{suppression_id}` | None: no JSON body |
| GET | `/v1/mailboxes` | `ListMailboxesRequest` (query) → `ListMailboxesResponse` |
| POST | `/v1/mailboxes` | `CreateMailboxRequest` → `Mailbox` |
| GET | `/v1/mailboxes/{mailbox_id}` | `Mailbox` |
| PATCH | `/v1/mailboxes/{mailbox_id}` | `UpdateMailboxRequest` → `Mailbox` |
| GET | `/v1/mailboxes/{mailbox_id}/quota` | `MailboxQuotaStatus` |
| GET | `/v1/mailboxes/{mailbox_id}/send-authorizations` | `ListAgentSendAuthorizationsRequest` (query) → `ListAgentSendAuthorizationsResponse` |
| POST | `/v1/mailboxes/{mailbox_id}/send-authorizations` | `CreateAgentSendAuthorizationRequest` → `AgentSendAuthorization` |
| GET | `/v1/mailboxes/{mailbox_id}/send-authorizations/{authorization_id}` | `AgentSendAuthorization` |
| PUT | `/v1/mailboxes/{mailbox_id}/send-authorizations/{authorization_id}` | `UpdateAgentSendAuthorizationRequest` → `AgentSendAuthorization` |
| POST | `/v1/mailboxes/{mailbox_id}/send-authorizations/{authorization_id}/revoke` | `RevokeAgentSendAuthorizationRequest` → `AgentSendAuthorization` |
| GET | `/v1/mailboxes/{mailbox_id}/send-authorizations/{authorization_id}/usage` | `AgentSendAuthorizationUsage` |
| GET | `/v1/quarantine` | `ListQuarantinedItemsRequest` (query) → `ListQuarantinedItemsResponse` |
| GET | `/v1/quarantine/{quarantine_id}` | `QuarantinedMessage` |
| POST | `/v1/quarantine/{quarantine_id}/discard` | `DiscardQuarantinedRequest` |
| POST | `/v1/quarantine/{quarantine_id}/reprocess` | `ReprocessQuarantinedRequest` → `ReprocessQuarantinedResponse` |
| GET | `/v1/mailboxes/{mailbox_id}/deliveries` | `ListDeliveriesRequest` (query) → `ListDeliveriesResponse` |
| GET | `/v1/mailboxes/{mailbox_id}/deliveries/{delivery_id}` | `Delivery` |
| PATCH | `/v1/mailboxes/{mailbox_id}/deliveries/{delivery_id}` | `UpdateDeliveryRequest` → `Delivery` |
| POST | `/v1/mailboxes/{mailbox_id}/deliveries/{delivery_id}/attachments/{attachment_id}/download-link` | `AttachmentDownloadLink` |
| GET | `/v1/mailboxes/{mailbox_id}/drafts` | `ListDraftsRequest` (query) → `ListDraftsResponse` |
| POST | `/v1/mailboxes/{mailbox_id}/drafts` | `CreateDraftRequest` → `Draft` |
| GET | `/v1/mailboxes/{mailbox_id}/drafts/{draft_id}` | `Draft` |
| PUT | `/v1/mailboxes/{mailbox_id}/drafts/{draft_id}` | `UpdateDraftRequest` → `Draft` |
| DELETE | `/v1/mailboxes/{mailbox_id}/drafts/{draft_id}` | `DeleteDraftRequest` (query) |
| POST | `/v1/mailboxes/{mailbox_id}/drafts/{draft_id}/attachments/upload-intent` | `CreateDraftAttachmentUploadIntentRequest` → `DraftAttachmentUploadIntent` |
| POST | `/v1/mailboxes/{mailbox_id}/drafts/{draft_id}/attachments/{attachment_id}/finalize` | `FinalizeDraftAttachmentRequest` → `Draft` |
| DELETE | `/v1/mailboxes/{mailbox_id}/drafts/{draft_id}/attachments/{attachment_id}` | `DeleteDraftAttachmentRequest` (query) → `Draft` |
| POST | `/v1/mailboxes/{mailbox_id}/drafts/{draft_id}/attachments/{attachment_id}/download-link` | `AttachmentDownloadLink` |
| POST | `/v1/mailboxes/{mailbox_id}/drafts/{draft_id}/request-review` | `RequestDraftReviewRequest` → `Draft` |
| POST | `/v1/mailboxes/{mailbox_id}/drafts/{draft_id}/submit` | `SubmitDraftRequest` → `Submission` (`202`) |
| POST | `/v1/mailboxes/{mailbox_id}/drafts/{draft_id}/submit-authorized` | `SubmitAuthorizedDraftRequest` → `Submission` (`202`) |
| GET | `/v1/mailboxes/{mailbox_id}/submissions` | `ListSubmissionsRequest` (query) → `ListSubmissionsResponse` |
| GET | `/v1/mailboxes/{mailbox_id}/submissions/{submission_id}` | `Submission` |
| GET | `/v1/events` | `ListMailboxEventsRequest` (query) → `ListMailboxEventsResponse` |
| GET | `/v1/events/stream` | `StreamMailboxEventsRequest` (query); each WebSocket text frame is a `MailboxEvent` |
| GET | `/v1/preferences` | `GetUserPreferencesRequest` (no parameters) → `UserPreferences` |
| PUT | `/v1/preferences` | `UpdateUserPreferencesRequest` → `UserPreferences` |
| POST | `/v1/webhooks/inbound/{connection_id}` | None: the provider's own body |
| POST | `/v1/webhooks/delivery/{connection_id}` | None: the provider's own body |

### Printer status in Replicator

Replicator isn't running in a Fort yet, so its routes are here and not in the counts of
[Endpoints per service](#endpoints-per-service). The rules are in
[`status.proto`](../proto/workfort/replicator/v1/status.proto), with cases in
[`replicator_status_v1.json`](../contract-tests/replicator_status_v1.json):

- **Status only.** There is no control, write, camera or artifact here. The permission to read
  status is given per printer and is separate from those for the others.
- **What the caller may not read doesn't show.** The list leaves such printers out, and their
  status is the same `404` as that of an unknown printer. No answer has a credential, serial
  number or address.
- **Only link `UP` with `FRESH` is current.** A disconnect sets the link to `DOWN`, the state to
  `OFFLINE`, and the freshness to `STALE`, or `UNAVAILABLE` when nothing was observed. After a
  reconnect only a new observation is fresh.
- **Completed doesn't mean that the bed is clear.** Neither does Elegoo's sub-status `2077`, nor
  idle.
- **Unknown stays unknown.** An enum value that the reader doesn't know counts as
  `UNSPECIFIED`, and an absent temperature or progress number is never 0.
- **Control is offered only for `PRINTER_CONTROL_AVAILABILITY_AVAILABLE`.** Every other
  `control_availability`, also an unknown one, means watch only. It gives no permission, and its
  reason is never in `LinkState.reason`, which stays empty while the link is up.

| Method | Path | Type |
| --- | --- | --- |
| GET | `/v1/printers` | `ListPrintersRequest` (query) → `ListPrintersResponse` |
| GET | `/v1/printers/{printer_id}/status` | `GetPrinterStatusRequest` (path) → `PrinterStatusResponse` |

### Stored files in Replicator

Models, G-code, saved timelapses and stored snapshots. These routes aren't in the counts of
[Endpoints per service](#endpoints-per-service) either. The rules are in
[`artifact.proto`](../proto/workfort/replicator/v1/artifact.proto), with cases in
[`replicator_artifact_v1.json`](../contract-tests/replicator_artifact_v1.json):

- **Bytes come directly from the storage.** No route answers with a file or redirects to one,
  and downloads never pass through Pylon, Scope or another gateway.
- **Access is checked for every link.** A new link is a new request, refused when the caller has
  lost the permission. A link that was already issued works until it expires, any number of
  times, for whoever has it: never log it or put it in a message.
- **A link is for one immutable object/version, reusable until expiry.** Its signature covers the
  method (`GET`), the disposition, the expiry and an immutable identifier of the object, a
  content-addressed key or a version, which binds the digest.
- **The entire URL is a secret.** It has the signed query fields that the storage provider
  requires, also `X-Amz-Security-Token`, but only as part of a complete provider-presigned
  request. It never has a bearer token, session, API key or secret key of its own, or a parameter
  forwarded from the caller.
- **`attachment` is the default, and `inline` is only for verified, inert media.** Replicator
  chooses the media type after checking the bytes, and never trusts the client's MIME type, the
  filename or the kind. Only `image/jpeg`, `image/png` and `video/mp4` can be inline; any other
  request for it is a `400` before anything is signed. A 3D preview fetches the bytes of an
  attachment link.
- **An upload needs its own permission** (`403`), and one for the printer that it names (the same
  `404` as an unknown printer). It has exactly one `kind`, at most one `printer_id`, not empty,
  and one `file` as the last part. A part that is there twice is a `400`.
- **What the caller may not read doesn't show.** The list is filtered before it is cut into
  pages, and such an artifact is the same `404` as an unknown one.
- **Live camera frames aren't here.** They have a separate route and permission, and are never
  mixed with stored snapshots.
- **Storage usage has no type of its own.** Replicator serves `GET /v1/storage/usage` with
  `StorageUsage` (`common/v1/storage_usage.proto`), like every service.

| Method | Path | Type |
| --- | --- | --- |
| GET | `/v1/artifacts` | `ListArtifactsRequest` (query) → `ListArtifactsResponse` |
| POST | `/v1/artifacts` | multipart/form-data → `ArtifactResponse` |
| GET | `/v1/artifacts/{artifact_id}` | `GetArtifactRequest` (path) → `ArtifactResponse` |
| DELETE | `/v1/artifacts/{artifact_id}` | `DeleteArtifactRequest` (path) → 204, no body |
| POST | `/v1/artifacts/{artifact_id}/download-link` | `CreateDownloadLinkRequest` → `DownloadLinkResponse` |
| GET | `/v1/storage/usage` | `GetStorageUsageRequest` (query) → `StorageUsage` |

Replicator's own answers have `Cache-Control: private, no-store`. The storage's answer to a link is
apart from them and must have these headers. A storage that can't guarantee all of them for
`inline` gets attachment links only:

| Header of the storage | `attachment` | `inline` |
| --- | --- | --- |
| `Content-Type` | `content_type` of the link | the same, one of the three types above |
| `Content-Disposition` | `attachment`, with the filename escaped | `inline`, with the filename escaped |
| `Cache-Control` | `private, no-store` | `private, no-store` |
| `X-Content-Type-Options` | `nosniff` when the storage can | `nosniff`, required |

### Print queue in Replicator

Adding, starting, controlling and stopping prints. **The contract alone clears nothing: no service
may drive a printer with it before its physical-controls review is signed off.** These routes
aren't in the counts of [Endpoints per service](#endpoints-per-service) either. The rules are in
[`queue.proto`](../proto/workfort/replicator/v1/queue.proto), with cases in
[`replicator_queue_v1.json`](../contract-tests/replicator_queue_v1.json):

- **A person confirms every start and resumes every pause.** Only a verified interactive human
  can ask for a challenge, confirm, reconcile or resume. Who that is comes from the authenticated Fort identity, never from the
  body. Agents, services, personal API keys and delegated tokens are `403`, also with the grant.
- **A confirmation is for one start.** It is bound to the person's issuer and subject, the
  printer, the job, `queue_version`, `connection_generation`, the digest of the exact bytes to
  print (not of the source model), `options_hash` and an expiry. A reconnect, a change of the
  queue or another printer state ends it for good.
- **The reservation is stored first.** Replicator checks access again, then consumes the token,
  writes the audit event and stores `DISPATCHING` in one transaction, before it writes anything
  to the printer. Immediately before motion it checks the reservation, the connection,
  readiness, and that nothing intervened. The job is `QUEUED` again only if it is certain that no
  start was sent, and the token stays used.
- **Readiness comes from the driver.** It has to recognize the exact state and sub-status as
  ready. `PrinterStatus.state` is for display: `STOPPED` also covers stopping, and `PAUSED` an
  interruption.
- **A resume is for one pause.** It needs the control permission and is bound to
  `pause_generation` and `connection_generation` of `PrintJob.pause`. The printer must report the
  same attempt, paused for a known cause, without a fault. Pause and cancel of a running print
  need the same attempt, too.
- **One conflicting identifier vetoes a match.** The same attempt means that at least one
  identifier matches and none conflicts. If the attempt identifier matches but the printer job
  UUID is another one, or the other way round, the fence stays, and pause, resume, cancel and a
  reconciliation as running are `409 attempt_mismatch` without a write.
- **Nothing but the person says that the bed is clear.** Not idle, not completed, not "not busy",
  and not Elegoo's sub-status `2077`.
- **An unknown start stays unknown.** `DISPATCH_UNKNOWN` fences the printer and its queue, also
  across restarts, until the printer reports exactly this attempt without a conflict or a person
  reconciles it. Idle, the same file name or another running job resolve nothing. It never
  becomes `FAILED` by itself, and a start is never sent again. A late answer doesn't end the
  fence, and a person can't overrule an identifier that is known to be of another attempt.
- **The emergency stop depends on nothing else.** It needs only its own permission. `204` means
  that it was sent; if it can't be sent now, it is a `503` and never sent later. Either way it
  ends the challenge, suppresses pending starts and resumes, and fences a job that is
  `DISPATCHING`. It never waits for an upload or a lock. Agents can have the permission.
- **Notifications in Sharkfin are only links.** Nothing in a chat moves a printer.

| Method | Path | Type |
| --- | --- | --- |
| GET | `/v1/printers/{printer_id}/jobs` | `ListJobsRequest` (path, query) → `ListJobsResponse` |
| POST | `/v1/printers/{printer_id}/jobs` | `EnqueueJobRequest` → `PrintJobResponse` (201) |
| GET | `/v1/jobs/{job_id}` | `GetJobRequest` (path) → `PrintJobResponse` |
| POST | `/v1/printers/{printer_id}/queue/reorder` | `ReorderQueueRequest` → `ListJobsResponse` |
| POST | `/v1/jobs/{job_id}/confirmation-challenge` | `CreateConfirmationChallengeRequest` → `ConfirmationChallengeResponse` |
| POST | `/v1/jobs/{job_id}/confirm-start` | `ConfirmStartRequest` → `ConfirmStartResponse` |
| POST | `/v1/jobs/{job_id}/reconcile-dispatch` | `ReconcileDispatchUnknownRequest` → `ReconcileDispatchUnknownResponse` |
| POST | `/v1/jobs/{job_id}/pause`, `/cancel` | `JobControlRequest` → `PrintJobResponse` |
| POST | `/v1/jobs/{job_id}/resume` | `ResumeJobRequest` → `PrintJobResponse` |
| POST | `/v1/printers/{printer_id}/emergency-stop` | `EmergencyStopRequest` → 204, no body |

TypeScript exports `ListJobsResponse` of Replicator as `ReplicatorListJobsResponse`: the plain name
is that of Nexus.

### Printer bridge in Replicator

Scope Desktop runs the driver of a printer on the user's own network and connects out to
Replicator, which keeps the queue, the permissions and the confirmation by a person. The endpoint
comes from the service list of the Fort, and the connection authenticates with a bearer token. The
rules are in [`bridge.proto`](../proto/workfort/replicator/v1/bridge.proto), with cases in
[`replicator_bridge_v1.json`](../contract-tests/replicator_bridge_v1.json):

- **Only the verbs of the print queue.** Upload, auto-refill, start, pause, resume, cancel and
  emergency stop. There is no generic command and no tunnel to the user's network.
- **Addresses and credentials stay on the user's machine.** No frame has an IP or MAC address,
  serial number, access code or text of an error.
- **Registration is never a confirmation that the bed is clear.** Neither is any observation.
- **Read-only until the user allows control.** Scope itself refuses every verb before that, also
  the emergency stop.
- **`control_availability` comes with the link update.** Until then it is `UNSPECIFIED`, and
  `AVAILABLE` counts only together with `allow_control`.
- **Both links count.** A command is for one `ws_session_id` and one `local_link_gen`. Replicator
  alone sets `connection_generation`, and increases it when either link changes.
- **`NOT_SENT` only when nothing was written to the printer.** Any uncertain outcome after that is
  `UNKNOWN`, and so is a missing reply. For a start that is `DISPATCH_UNKNOWN`. Nothing is sent
  again.
- **The file comes directly from the storage.** Scope sends no credential of the Fort with the
  download, connects only to public addresses or a storage that the user has trusted in Scope, and
  checks the size and digest before it writes to the printer.

| Direction | WebSocket text frame |
| --- | --- |
| Scope Desktop → Replicator | `BridgeClientFrame`, the first one with `hello` |
| Replicator → Scope Desktop | `BridgeServerFrame`, the first one with `welcome` |

### Printer credentials in Replicator

A signed-in person can change the access code that Replicator uses for a printer. The rules and the
closed error codes are in [`credentials.proto`](../proto/workfort/replicator/v1/credentials.proto),
with cases in [`replicator_credentials_v1.json`](../contract-tests/replicator_credentials_v1.json):

- **Write-only.** No answer, error or log line has an access code.
- **Only for `PRINTER_MANAGEMENT_MODE_DIRECT`.** A client reads `management_mode` of the printer
  before it asks for a code. The code of a `BRIDGED` printer stays in WorkFort Desktop, and
  `UNSPECIFIED` or an unknown value never counts as `DIRECT`.
- **Only a verified interactive human with `printer:configure` or `"*"`.** Everybody else gets the
  `404` of an unknown printer, also for a bridged one. `409` `managed_by_bridge` is only for a
  person who may configure the printer.
- **Checked on the printer before it is saved.** `force` gets past `unreachable` only, never past
  `auth_failed` or `serial_mismatch`. The request can't name an address or serial number.

| Method | Path | Type |
| --- | --- | --- |
| POST | `/v1/printers/{printer_id}/credentials` | `UpdatePrinterCredentialsRequest` → `UpdatePrinterCredentialsResponse` |

### Printer statistics and maintenance in Replicator

The rules are in [`stats.proto`](../proto/workfort/replicator/v1/stats.proto), with cases in
[`replicator_stats_v1.json`](../contract-tests/replicator_stats_v1.json):

- **`status:read` of the printer for the statistics.** Without it the answer is the `404` of an
  unknown printer. `top_users` also needs `queue:read`, and `credentials_updated_at` also needs
  `printer:configure` or `"*"` and a `DIRECT` printer. Otherwise they are absent.
- **Absent `top_users` isn't an empty one.** Absent: the caller may not read the queue. Empty: no
  print counts for a person yet.
- **Absent is not zero.** A number that isn't known is absent, and a day that isn't known is left out.
- **Every gram is in one bucket of `filament_efficiency`.** The efficiency is
  `part_g / (part_g + supports_g + failed_g + purge_g)`, and isn't known when all four are 0. Prints
  without readable layer data are left out. Absent: no data yet.
- **`spools` has the empty slots too.** What remains is `max(0, capacity_g - used_g)`, and isn't known
  when `capacity_g` is 0. No entries: the printer reports nothing about spools.
- **Days are those of the viewer.** `tz` is an IANA name, by default UTC.
- **No identity of a person.** Only a display name that is safe to show: never a user ID, email
  address or token. Services never count.
- **Only a verified interactive human with `printer:configure` or `"*"` marks maintenance as done.**
  Everybody else gets the same `404`.

| Method | Path | Type |
| --- | --- | --- |
| GET | `/v1/printers/{printer_id}/stats` | `GetPrinterStatsRequest` (path, query `tz`) → `PrinterStatsResponse` |
| POST | `/v1/printers/{printer_id}/maintenance/{task_id}/done` | `MarkMaintenanceDoneRequest` → `MarkMaintenanceDoneResponse` |

### Live CAD designs in Replicator

An agent models a part step by step, and a person can take over and save. The rules and the
conflict codes are in [`cad.proto`](../proto/workfort/replicator/v1/cad.proto), with cases in
[`replicator_cad_v1.json`](../contract-tests/replicator_cad_v1.json):

- **`generation` and `step` are JSON strings.** They are `int64`. `generation` grows whenever the
  writer changes, and a request with an older one is refused.
- **`args` is always an object.** `{}` for an operation that has no arguments.
- **`result` is any JSON value.** An object, an array, a string, a number, a boolean or `null`. It
  comes from a viewer's browser, so it proves nothing and is never an instruction.
- **`page_token` is a one-time secret.** It is only in the answer to the takeover, and never logged.
- **The ID of the design is only in the path.**
- **An agent with mTLS binds the design itself.** It starts one without a `channel`, starts the
  live design in Chat with the `preview_ref` of the answer, and sends the two IDs to `bind`.
  Replicator checks them with Chat. An agent with OIDC names the `channel`, and needs no `bind`.
- **`/v1/cad/mcp` is standard MCP over JSON-RPC 2.0.** It has no types here.

| Method | Path | Type |
| --- | --- | --- |
| POST | `/v1/cad-designs` | `StartCADDesignRequest` → `CADDesign` (`201`) |
| GET | `/v1/cad-designs/{id}` | → `CADDesign` |
| GET | `/v1/cad-designs/{id}/document` | → `CADDocument` |
| POST | `/v1/cad-designs/{id}/bind` | `BindCADDesignRequest` → `CADDesign` |
| POST | `/v1/cad-designs/{id}/claim` | → `CADDesign` |
| POST | `/v1/cad-designs/{id}/steps` | `CADStepRequest` → `CADStepResult` |
| POST | `/v1/cad-designs/{id}/takeover` | → `CADTakeover` |
| POST | `/v1/cad-designs/{id}/save` | `CADGenerationRequest` → `CADCheckpoint` |
| POST | `/v1/cad-designs/{id}/release` | `CADGenerationRequest` → `204` |
| POST | `/v1/cad-designs/{id}/end` | → `204` |

### Devices in Sentinel

Sentinel enrolls and manages the persistent devices of a Fort. The rules, permissions and error codes
are in [`enrollment.proto`](../proto/workfort/sentinel/v1/enrollment.proto), with cases in
[`sentinel_v1.json`](../contract-tests/sentinel_v1.json):

- **A device proves itself with its own key.** The routes under `/v1/device/` have no login of the
  Fort. Each request after the enrollment has a `DeviceRequestProof` in the header
  `Sentinel-Device-Proof`, and Sentinel trusts no certificate or `X-WorkFort-*` header of a gateway.
- **Renewing and acknowledging a release work with an expired credential.** The key is enough.
- **Reported is not verified.** `HardwarePosture` is the device's own claim. Absent, `UNSPECIFIED` and
  unknown never count as compliant.
- **Classes are entries of the Fort.** An absent `class_id` is "No type". A deleted class matches
  nothing, and never the devices without one.
- **A connected app is not a device.** `/v1/connected-clients` has the normal login of the Fort.
  Sentinel takes `user_id` from it and `last_seen_at` from its own clock, and refuses a report with
  either. An `UpdateCurrency` that is `UNSPECIFIED` is never shown as up to date.
- **An enrolled computer isn't listed twice.** A connected app is left out of the list while its
  `enrollment_binding` is also in the `DeviceFacts.enrollment_bindings` of a device that is enrolled
  in the same Fort now, for its current `enrollment_generation`. Never on `android`. Releasing the
  device brings the app back without a new report. This only filters what is shown: it proves
  nothing and gives no right.
- **Enrollment bindings are write-only.** No answer, error, event or log has one. `debug_redact` marks
  them, but not every logger honors it: never log a `ReportConnectedClientRequest` or a
  `CheckInRequest` whole.
- **`latest_known_version` needs `version_checked_at`**, from a check that worked. It is optional, also
  with `UPDATE_CURRENCY_UPDATE_AVAILABLE`: Google Play doesn't say which version it has.
- **The summary of connected apps is about all pages.** It counts exactly the apps that the caller's
  request lists, so nobody learns a number or version from apps that they may not read. The list is
  by currency (`UPDATE_AVAILABLE`, `UNSPECIFIED`, `UP_TO_DATE`), then `user_id`, then `client_id`.
- **Pins are the caller's own.** `customized: true` without `class_ids` means that the user wants none.
  With `customized: false`, `class_ids` has the first three classes of the Fort.
- **An operation ID belongs to one generation and one action.** The same ID with another digest is a
  `409`. An `UNCERTAIN` operation is reconciled and never retried.
- **A rollout can be paused, resumed and retried for one class.** An absent `class_id` means the whole
  rollout. `paused_class_ids` has the classes that are paused by themselves; `state` stays as it is.
- **Only `LOCAL_SIGN_IN_STATE_NOBODY` means that nobody is signed in.** A failed check is `UNKNOWN`, and
  `UNSPECIFIED` counts as that. An empty `local_active_sessions` says neither.
- **A restart is proven by `boot_id`.** An update that needs one is `SUCCEEDED` only with a
  `post_boot_id` that differs from `pre_boot_id`.
- **`enrollment_generation`, `sequence`, `policy_revision` and sizes in bytes are JSON strings.**

| Method | Path | Type |
| --- | --- | --- |
| POST | `/v1/enrollments` | `BeginEnrollmentRequest` → `BeginEnrollmentResponse` (201) |
| POST | `/v1/device/enrollment/claim` | `ClaimEnrollmentRequest` → `ClaimEnrollmentResponse` |
| POST | `/v1/device/enrollment/confirm` | `ConfirmEnrollmentRequest` → `ConfirmEnrollmentResponse` |
| POST | `/v1/devices/{device_id}/release` | `ReleaseDeviceRequest` → `ReleaseDeviceResponse` |
| POST | `/v1/device/credential/renew` | `RenewDeviceCredentialRequest` → `RenewDeviceCredentialResponse` |
| POST | `/v1/device/check-in` | `CheckInRequest` → `CheckInResponse` |
| POST | `/v1/device/actions/claim` | `ClaimActionRequest` → `ClaimActionResponse` |
| POST | `/v1/device/actions/result` | `ReportResultRequest` → `ReportResultResponse` |
| POST | `/v1/device/restart-decision` | `RestartDecisionRequest` → `RestartDecisionResponse` |
| POST | `/v1/device/release/ack` | `ReleaseAckRequest` → `ReleaseAckResponse` |
| GET | `/v1/devices` | query `ListDevicesRequest` → `ListDevicesResponse` |
| GET | `/v1/devices/{device_id}` | `GetDeviceRequest` (path) → `GetDeviceResponse` |
| PATCH | `/v1/devices/{device_id}` | `UpdateDeviceRequest` → `UpdateDeviceResponse` |
| PUT | `/v1/devices/{device_id}/class` | `AssignDeviceClassRequest` → `AssignDeviceClassResponse` |
| POST | `/v1/devices/assign-class` | `BulkAssignDeviceClassRequest` → `BulkAssignDeviceClassResponse` |
| GET | `/v1/device-classes` | → `ListDeviceClassesResponse` |
| POST | `/v1/device-classes` | `CreateDeviceClassRequest` → `CreateDeviceClassResponse` (201) |
| GET | `/v1/device-classes/{class_id}` | `GetDeviceClassRequest` (path) → `GetDeviceClassResponse` |
| PATCH | `/v1/device-classes/{class_id}` | `UpdateDeviceClassRequest` → `UpdateDeviceClassResponse` |
| DELETE | `/v1/device-classes/{class_id}` | `DeleteDeviceClassRequest` (path) → `DeleteDeviceClassResponse` |
| GET | `/v1/me/device-class-pins` | `GetDeviceClassPinsRequest` (empty) → `GetDeviceClassPinsResponse` |
| PUT | `/v1/me/device-class-pins` | `SetDeviceClassPinsRequest` → `SetDeviceClassPinsResponse` |
| POST | `/v1/connected-clients` | `ReportConnectedClientRequest` → `ReportConnectedClientResponse` |
| GET | `/v1/connected-clients` | query `ListConnectedClientsRequest` → `ListConnectedClientsResponse` |
| GET | `/v1/device-groups` | query `ListDeviceGroupsRequest` → `ListDeviceGroupsResponse` |
| POST | `/v1/device-groups` | `CreateDeviceGroupRequest` → `CreateDeviceGroupResponse` (201) |
| GET | `/v1/device-groups/{group_id}` | `GetDeviceGroupRequest` (path) → `GetDeviceGroupResponse` |
| PATCH | `/v1/device-groups/{group_id}` | `UpdateDeviceGroupRequest` → `UpdateDeviceGroupResponse` |
| DELETE | `/v1/device-groups/{group_id}` | `DeleteDeviceGroupRequest` (path) → `DeleteDeviceGroupResponse` |
| POST | `/v1/device-groups/{group_id}/members` | `ChangeDeviceGroupMembersRequest` → `ChangeDeviceGroupMembersResponse` |
| GET | `/v1/rollouts` | query `ListRolloutsRequest` → `ListRolloutsResponse` |
| POST | `/v1/rollouts` | `CreateRolloutRequest` → `CreateRolloutResponse` (201) |
| GET | `/v1/rollouts/{rollout_id}` | `GetRolloutRequest` (path) → `GetRolloutResponse` |
| POST | `/v1/rollouts/{rollout_id}/pause` | `PauseRolloutRequest` → `PauseRolloutResponse` |
| POST | `/v1/rollouts/{rollout_id}/resume` | `ResumeRolloutRequest` → `ResumeRolloutResponse` |
| POST | `/v1/rollouts/{rollout_id}/retry-failed` | `RetryFailedOperationsRequest` → `RetryFailedOperationsResponse` |
| GET | `/v1/operations` | query `ListDeviceOperationsRequest` → `ListDeviceOperationsResponse` |
| GET | `/v1/operations/{operation_id}` | `GetDeviceOperationRequest` (path) → `GetDeviceOperationResponse` |
| GET | `/v1/operations/{operation_id}/output` | query `GetOperationOutputRequest` → `GetOperationOutputResponse` |
| GET | `/v1/audit-events` | query `ListDeviceAuditEventsRequest` → `ListDeviceAuditEventsResponse` |

### Phone calls in Comsat

Comsat, which users see as Phone, isn't running yet, so its routes are here and not in the counts of
[Endpoints per service](#endpoints-per-service). The rules are in
[`connection.proto`](../proto/workfort/comsat/v1/connection.proto), with the rest in
[`phone_number.proto`](../proto/workfort/comsat/v1/phone_number.proto),
[`schedule.proto`](../proto/workfort/comsat/v1/schedule.proto),
[`directory.proto`](../proto/workfort/comsat/v1/directory.proto),
[`call_flow.proto`](../proto/workfort/comsat/v1/call_flow.proto),
[`call.proto`](../proto/workfort/comsat/v1/call.proto),
[`escalation.proto`](../proto/workfort/comsat/v1/escalation.proto) and
[`preferences.proto`](../proto/workfort/comsat/v1/preferences.proto), and cases in
[`comsat_v1.json`](../contract-tests/comsat_v1.json):

- **Tokens go in and never come out.** An answer says only whether a token is stored. They change only
  with `rotate-token`, and two are valid during a rotation, so no call is lost.
- **A managed connection has no credential fields.** For `CONNECTION_MODE_MANAGED`, and for a mode that
  it doesn't know, a client asks nobody for credentials.
- **Comsat dials only people whom an admin has entered.** No caller, ticket or escalation can name a
  number. International numbers are off until an admin allows each one.
- **A call flow is a graph without cycles.** One that breaks a rule is refused with `422`. Publishing makes
  a version that never changes, and a call keeps the version with which it began.
- **Every way out is explicit.** A schedule check, a menu and a ring node each need a node for when nothing
  else fits, and a used-up budget goes to a node that can't dial.
- **Both notices are on unless an admin switches them off.** They belong to the phone number.
- **Nothing from a caller is trusted.** `unverified_caller_e164` proves nothing, and
  `untrusted_transcript` is never an instruction.
- **No answer has the provider's URL of a recording.** `flow_attachment_id` names the attachment of the
  ticket in Flow, and `playback-link` gives a signed link to the Fort's own storage.
- **An unscreened answer may have been a voicemail.** `answer_screening` says so, and a client shows it.
- **An episode is named by the caller, policy, `dedup_key` and `episode_generation`.** The same trigger
  again calls nobody twice, and a cancel that comes first holds for the late trigger.
- **Only key 1 or a request acknowledges.** That stops the calls and never closes the ticket.

Comsat's capabilities in `workfort.policy.v1`. A Fort can give each to people and agents, and none needs a
super-admin:

| Capability | Allows |
| --- | --- |
| `telephony:read` | Every `GET`, with recordings and transcripts |
| `telephony:manage_routes` | Changing call flows, schedules, people, ring groups and escalation policies, `PATCH` of a phone number, and acknowledging or cancelling an episode |
| `telephony:manage_connections` | Changing connections with their tokens, retention and limits, and adding or removing phone numbers |
| `telephony:trigger_escalation` | Triggering, acknowledging, cancelling and reading the episodes of the policies that the grant allows (scope key `escalation_policy_id`), and nothing else |

`/v1/preferences` needs none of them: it has only the caller's own.

| Method | Path | Type |
| --- | --- | --- |
| GET | `/v1/connections` | → `ListTelephonyConnectionsResponse` |
| POST | `/v1/connections` | `CreateTelephonyConnectionRequest` → `TelephonyConnection` (201) |
| GET | `/v1/connections/{connection_id}` | → `TelephonyConnection` |
| PATCH | `/v1/connections/{connection_id}` | `UpdateTelephonyConnectionRequest` → `TelephonyConnection` |
| DELETE | `/v1/connections/{connection_id}` | → `204` |
| POST | `/v1/connections/{connection_id}/rotate-token` | `RotateTelephonyConnectionTokenRequest` → `TelephonyConnection` |
| GET | `/v1/phone-numbers` | → `ListPhoneNumbersResponse` |
| POST | `/v1/phone-numbers` | `CreatePhoneNumberRequest` → `PhoneNumber` (201) |
| GET | `/v1/phone-numbers/{phone_number_id}` | → `PhoneNumber` |
| PATCH | `/v1/phone-numbers/{phone_number_id}` | `UpdatePhoneNumberRequest` → `PhoneNumber` |
| DELETE | `/v1/phone-numbers/{phone_number_id}` | → `204` |
| GET | `/v1/schedules` | query `ListSchedulesRequest` → `ListSchedulesResponse` |
| POST | `/v1/schedules` | `CreateScheduleRequest` → `Schedule` (201) |
| GET | `/v1/schedules/{schedule_id}` | → `Schedule` |
| PUT | `/v1/schedules/{schedule_id}` | `UpdateScheduleRequest` → `Schedule` |
| DELETE | `/v1/schedules/{schedule_id}` | → `204` |
| PUT | `/v1/schedules/{schedule_id}/emergency-override` | `SetEmergencyOverrideRequest` → `Schedule` |
| GET | `/v1/people` | query `ListForwardingPeopleRequest` → `ListForwardingPeopleResponse` |
| POST | `/v1/people` | `CreateForwardingPersonRequest` → `ForwardingPerson` (201) |
| GET | `/v1/people/{person_id}` | → `ForwardingPerson` |
| PATCH | `/v1/people/{person_id}` | `UpdateForwardingPersonRequest` → `ForwardingPerson` |
| DELETE | `/v1/people/{person_id}` | → `204` |
| GET | `/v1/ring-groups` | query `ListRingGroupsRequest` → `ListRingGroupsResponse` |
| POST | `/v1/ring-groups` | `CreateRingGroupRequest` → `RingGroup` (201) |
| GET | `/v1/ring-groups/{ring_group_id}` | → `RingGroup` |
| PUT | `/v1/ring-groups/{ring_group_id}` | `UpdateRingGroupRequest` → `RingGroup` |
| DELETE | `/v1/ring-groups/{ring_group_id}` | → `204` |
| GET | `/v1/call-flows` | query `ListCallFlowsRequest` → `ListCallFlowsResponse` |
| POST | `/v1/call-flows` | `CreateCallFlowRequest` → `CallFlow` (201) |
| GET | `/v1/call-flows/{call_flow_id}` | → `CallFlow` |
| PUT | `/v1/call-flows/{call_flow_id}` | `UpdateCallFlowRequest` → `CallFlow` |
| DELETE | `/v1/call-flows/{call_flow_id}` | → `204` |
| POST | `/v1/call-flows/{call_flow_id}/publish` | `PublishCallFlowRequest` → `CallFlowVersion` |
| GET | `/v1/call-flows/{call_flow_id}/versions` | query `ListCallFlowVersionsRequest` → `ListCallFlowVersionsResponse` |
| GET | `/v1/call-flows/{call_flow_id}/versions/{call_flow_version_id}` | → `CallFlowVersion` |
| GET | `/v1/calls` | query `ListVoiceCallsRequest` → `ListVoiceCallsResponse` |
| GET | `/v1/calls/{call_id}` | → `GetVoiceCallResponse` |
| GET | `/v1/calls/{call_id}/voicemail/playback-link` | → `VoicemailPlaybackLink` |
| GET | `/v1/escalation-policies` | query `ListEscalationPoliciesRequest` → `ListEscalationPoliciesResponse` |
| POST | `/v1/escalation-policies` | `CreateEscalationPolicyRequest` → `EscalationPolicy` (201) |
| GET | `/v1/escalation-policies/{escalation_policy_id}` | → `EscalationPolicy` |
| PUT | `/v1/escalation-policies/{escalation_policy_id}` | `UpdateEscalationPolicyRequest` → `EscalationPolicy` |
| DELETE | `/v1/escalation-policies/{escalation_policy_id}` | → `204` |
| GET | `/v1/escalation-episodes` | query `ListEscalationEpisodesRequest` → `ListEscalationEpisodesResponse` |
| GET | `/v1/escalation-episodes/{episode_id}` | → `GetEscalationEpisodeResponse` |
| POST | `/v1/escalation-episodes/trigger` | `TriggerEscalationRequest` → `TriggerEscalationResponse` |
| POST | `/v1/escalation-episodes/acknowledge` | `AcknowledgeEscalationRequest` → `AcknowledgeEscalationResponse` |
| POST | `/v1/escalation-episodes/cancel` | `CancelEscalationRequest` → `CancelEscalationResponse` |
| GET | `/v1/preferences` | → `GetComsatUserPreferencesResponse` |
| PUT | `/v1/preferences` | `UpdateComsatUserPreferencesRequest` → `UpdateComsatUserPreferencesResponse` |

## Endpoints per service

Every registered route, read from the source on 2026-12-24: combine b8279bf, flow
b448145, hive 315d49a, nexus 267bcbc, pylon 76b6938, sharkfin d7fc007. Other
services' calls and the calls of web UIs and CLIs are listed together. Flow's
`/v1/items/{id}/jobs` routes, its `/v1/items/{id}/attachments/uploads...` routes, its `/v1/items/{id}/worker/tool-vm` route, its rule-run retry route, `/v1/instances/{id}/events`,
`/v1/instances/{id}/peer-intake...` and `/v1/instances/{id}/peer-intakes...`, `/v1/settings/runtime`,
`/v1/settings/nexus-origins` its `/v1/resource-share-events` route, its escalation routes (`/v1/escalation-episodes/{episode_id}/receipt`, `/v1/items/{id}/escalation/acknowledge`, `/v1/items/{id}/escalations`) and its mobile push routes (`/v1/push/sender-info`, `/v1/me/push-registrations...`, `/v1/me/notifications`),
Sharkfin's `/api/v1/custom-media`, `/api/v1/admin/custom-media`, `/api/v1/admin/external-identities/deactivate` and `.../reactions/custom/{custom_emoji_id}` routes and its `/api/v1/attachments/{id}/check-access` route,
the `/v1/storage/usage` route of Flow, Nexus, Combine and Sharkfin,
Sharkfin's `/api/v1/storage/attachments...` and `/api/v1/admin/storage/retention` routes, its `/api/v1/messages/search` route,
its `/api/v1/me/wake-channels...` and `/api/v1/channels/{channel}/wake-agents...` routes and its `/api/v1/wake/check-target` route,
its `/api/v1/channels/{channel}/messages/{seq}/references` route, its `.../card-function-calls` and `/api/v1/card-function-calls/{call_id}/respond` routes,
its `/api/v1/live-designs...` and `/api/v1/channels/{channel}/live-designs` routes,
its `/api/v1/messages/{id}/a2ui-outcome` route,
its `/api/v1/me/avatar`, `/api/v1/avatars/{avatar_ref}`, `/api/v1/me/status`, `/api/v1/auto-away-policy` and `/api/v1/me/auto-away` routes,
the `.../policy/setup-grants/...` routes of Flow, Hive, Combine and Sharkfin, Combine's `/api/v1/repos/{repo}/revisions/...` and `/api/v1/repos/{repo}/paths` routes,
Hive's `/v1/directory/teams/history-checkpoint`, `/v1/authz/invalidations/stream`, `/v1/agents/me/pause/watch`, `/v1/fleet/...`, `/v1/documents/{id}/attachments...`, `/v1/me/devices/grants`, `/v1/runtime-env...` and `/v1/settings/keepers` routes, Pylon's `/api/admin/maintenance-notices/{id}`, `/api/maintenance-notices...`, `/api/shared-ui/...`, `/v1/preview-targets...`, `/v1/previews...` and `/.well-known/workfort/preview-launch/redeem` routes, and Nexus's `PATCH /v1/remote-devices/{id}/lease`, `/v1/remote-devices/{id}/session-grants`,
`GET /v1/vms/{id}/exec/stream`, `/v1/vms/{id}/exec-tokens...`, `/v1/config/exec` and the `/v1/peer/remote-devices/...` and `/v1/delegated/jobs/{id}/...` routes, are newer: their types were added here first.

`A` → `B` is the request and the answer; a single type is the only JSON body. "Typed"
only means that the type exists here, not that the service uses it. Query parameters
are not bodies and mostly have no type. "Missing" names the work item that adds the
type; a few of these may turn out to have no JSON body. Error answers are not listed
per route, nor are the pages that the web frameworks add (`/docs`, `/openapi.json`).

| Service | Routes | Typed | No type needed | Missing |
| --- | --- | --- | --- | --- |
| Flow | 222 | 191 | 31 | 0 |
| Hive | 254 | 220 | 34 | 0 |
| Nexus | 294 | 237 | 57 | 0 |
| Combine | 179 | 166 | 13 | 0 |
| Sharkfin | 184 | 152 | 32 | 0 |
| Pylon | 74 | 55 | 19 | 0 |
| **All** | 1207 | 1021 | 186 | 0 |

### Flow

| Method | Path | Type, or why none |
| --- | --- | --- |
| any | `/mcp` | None: MCP protocol |
| GET | `/media/{att_id}` | None: file bytes |
| HEAD | `/media/{att_id}` | None: file bytes |
| any | `/ui/` | None: web assets |
| GET | `/ui/health` | `ServiceManifest` |
| POST | `/v1/_e2e/items/{id}/trace-capability` | None: only for Flow's own end-to-end tests |
| POST | `/v1/_e2e/prune-traces` | None: only for Flow's own end-to-end tests |
| PUT | `/v1/_e2e/trace-policy/{instance}` | None: only for Flow's own end-to-end tests |
| GET | `/v1/agent-network` | `AgentNetwork` |
| PUT | `/v1/agent-network` | `AgentNetwork` → `AgentNetwork` |
| GET | `/v1/agent-providers` | bare array of `AgentProvider` |
| POST | `/v1/agent-providers` | `AgentProviderRequest` → `AgentProvider` |
| PUT | `/v1/agent-providers/default` | `SetDefaultAgentProviderRequest` → `AgentProvider` |
| GET | `/v1/agent-providers/{id}` | `AgentProvider` |
| PATCH | `/v1/agent-providers/{id}` | `AgentProviderRequest` → `AgentProvider` |
| DELETE | `/v1/agent-providers/{id}` | None: no JSON body |
| POST | `/v1/agent-providers/{id}/signed-in` | `AgentProvider` |
| POST | `/v1/agent-providers/{id}/test` | `TestAgentProviderRequest` → `TestAgentProviderResponse` |
| GET | `/v1/agents` | `ListPoolAgentsResponse` |
| GET | `/v1/agents/me/wakes/stream` | `AgentWake` (server-sent events) |
| GET | `/v1/agents/{agent_id}/wakes/stream` | `AgentWake` (server-sent events) |
| GET | `/v1/audit` | `ListFlowAuditEventsResponse` |
| GET | `/v1/audit/_diag/by-workflow/{id}` | None: only for Flow's own end-to-end tests |
| GET | `/v1/boards` | bare array of `Board` |
| GET | `/v1/ceremonies` | `ListCeremoniesResponse` |
| POST | `/v1/ceremonies` | `CreateCeremonyRequest` → `CeremonyRequest`. Refusals of the ceremony calls: `CeremonyError` (403, 409), else `Problem` |
| GET | `/v1/ceremonies/{id}` | `CeremonyRequest` |
| POST | `/v1/ceremonies/{id}/cancel` | `CancelCeremonyRequest` → `CeremonyRequest` |
| POST | `/v1/ceremonies/{id}/claim` | `ClaimCeremonyRequest` → `CeremonyRequest` |
| POST | `/v1/ceremonies/{id}/receipt` | `RecordCeremonyReceiptRequest` → `CeremonyRequest` |
| POST | `/v1/config/deployed` | `MarkConfigDeployedRequest` → `MarkConfigDeployedResponse` |
| POST | `/v1/delegated/holds` | `CreateDelegatedHoldRequest` → `Hold`. Older Flows don't have it: `404` or `405`, never a retry on `/v1/holds` |
| POST | `/v1/delegated/holds/{id}/release` | `ReleaseDelegatedHoldRequest` → `Hold`, or `HoldConflict` (409). As above |
| POST | `/v1/escalation-episodes/{episode_id}/receipt` | `RecordEscalationReceiptRequest` → `RecordEscalationReceiptResponse` |
| GET | `/v1/health` | `FlowHealth` |
| GET | `/v1/holds` | `ActiveHoldResponse` |
| POST | `/v1/holds` | `CreateHoldRequest` → `Hold` |
| GET | `/v1/holds/{id}` | `Hold` |
| POST | `/v1/holds/{id}/release` | `ReleaseHoldRequest` → `Hold`, or `HoldConflict` (409) |
| POST | `/v1/holds/{id}/runner-status` | `RunnerControlStatus` |
| GET | `/v1/instances` | bare array of `WorkflowInstance` |
| POST | `/v1/instances` | `CreateWorkflowInstanceRequest` → `WorkflowInstance` |
| GET | `/v1/instances/{id}` | `WorkflowInstance` |
| PATCH | `/v1/instances/{id}` | `UpdateWorkflowInstanceRequest` → `WorkflowInstance` |
| DELETE | `/v1/instances/{id}` | None: no JSON body |
| POST | `/v1/instances/{id}/adopt-pr` | `AdoptPullRequestRequest` → `AdoptPullRequestResponse` |
| GET | `/v1/instances/{id}/events` | `InstanceItemEvent` (server-sent events) |
| GET | `/v1/instances/{id}/items` | bare array of `WorkItem` |
| POST | `/v1/instances/{id}/items` | `CreateWorkItemRequest` → `WorkItem` |
| POST | `/v1/instances/{id}/peer-intake` | `SubmitPeerIntakeRequest` → `PeerIntakeReceipt` |
| GET | `/v1/instances/{id}/peer-intake/{handoff_id}` | `PeerIntakeReceipt` |
| GET | `/v1/instances/{id}/peer-intakes` | `ListPeerIntakesResponse` (query: `ListPeerIntakesRequest`) |
| POST | `/v1/instances/{id}/peer-intakes/{intake_id}/accept` | `AcceptPeerIntakeRequest` → `AcceptPeerIntakeResponse` |
| POST | `/v1/instances/{id}/peer-intakes/{intake_id}/decline` | `DeclinePeerIntakeRequest` → `PeerIntakeRecord` |
| GET | `/v1/instances/{id}/rule-runs` | bare array of `RuleRun` |
| POST | `/v1/instances/{id}/rule-runs/{run_id}/retry` | None: no JSON body |
| GET | `/v1/items` | `SearchWorkItemsResponse` |
| GET | `/v1/items/{id}` | `WorkItem` |
| PATCH | `/v1/items/{id}` | `UpdateWorkItemRequest` → `WorkItem` |
| GET | `/v1/items/{id}/approvals` | bare array of `WorkItemApproval` |
| POST | `/v1/items/{id}/approve` | `ApproveWorkItemRequest` → `WorkItem` |
| GET | `/v1/items/{id}/attachments` | `ListWorkItemAttachmentsResponse` |
| POST | `/v1/items/{id}/attachments` | file bytes → `WorkItemAttachment` |
| POST | `/v1/items/{id}/attachments/uploads` | `InitWorkItemAttachmentUploadRequest` → `InitWorkItemAttachmentUploadResponse` |
| POST | `/v1/items/{id}/attachments/uploads/{upload_id}/commit` | `CommitWorkItemAttachmentUploadRequest` → `WorkItemAttachment` |
| POST | `/v1/items/{id}/attachments/urls` | `MintAttachmentUrlsRequest` → `MintAttachmentUrlsResponse` |
| GET | `/v1/items/{id}/attachments/{att_id}` | `WorkItemAttachment` |
| DELETE | `/v1/items/{id}/attachments/{att_id}` | None: no JSON body |
| GET | `/v1/items/{id}/attachments/{att_id}/url` | `WorkItemAttachmentUrl` |
| POST | `/v1/items/{id}/close-pr` | `CloseWorkItemPullRequestRequest` → `CloseWorkItemPullRequestResponse` |
| GET | `/v1/items/{id}/comments` | bare array of `WorkItemComment` |
| POST | `/v1/items/{id}/comments` | `CreateWorkItemCommentRequest` → `WorkItemComment` |
| PATCH | `/v1/items/{id}/comments/{cmt_id}` | `UpdateWorkItemCommentRequest` → `WorkItemComment` |
| DELETE | `/v1/items/{id}/comments/{cmt_id}` | `WorkItemComment` |
| POST | `/v1/items/{id}/escalation/acknowledge` | `AcknowledgeWorkItemEscalationRequest` → `EscalationEpisode` |
| GET | `/v1/items/{id}/escalations` | `ListWorkItemEscalationsResponse` |
| GET | `/v1/items/{id}/gate` | `ItemGate` |
| POST | `/v1/items/{id}/gate-card` | `CreateGateCardRequest` → `GateCard` |
| GET | `/v1/items/{id}/gate-cards` | bare array of `GateCard` |
| GET | `/v1/items/{id}/history` | bare array of `WorkItemHistoryEntry` |
| GET | `/v1/items/{id}/jobs` | `ListWorkerJobsResponse` |
| POST | `/v1/items/{id}/jobs` | `RunWorkerJobRequest` → `WorkerJob` |
| GET | `/v1/items/{id}/jobs/{job_id}` | `WorkerJob` |
| GET | `/v1/items/{id}/jobs/{job_id}/artifact` | None: not JSON (raw file bytes, header `X-Flow-Artifact-Sha256`) |
| GET | `/v1/items/{id}/jobs/{job_id}/log` | None: not JSON (`text/plain`, header `X-Output-Truncated`) |
| GET | `/v1/items/{id}/links` | bare array of `WorkItemExternalLink` |
| POST | `/v1/items/{id}/links` | `UpsertWorkItemLinkRequest` → `WorkItemExternalLink` |
| DELETE | `/v1/items/{id}/links` | None: no JSON body |
| POST | `/v1/items/{id}/reject` | `RejectWorkItemRequest` → `WorkItem` |
| POST | `/v1/items/{id}/sync` | `SyncWorkItemResponse` |
| GET | `/v1/items/{id}/traces` | `ListWorkerTraceResponse` |
| POST | `/v1/items/{id}/traces` | `AppendWorkerTraceRequest` → `AppendWorkerTraceResponse` |
| POST | `/v1/items/{id}/transition` | `TransitionWorkItemRequest` → `WorkItem` |
| POST | `/v1/items/{id}/update-pr` | `UpdateWorkItemPullRequestRequest` → `UpdateWorkItemPullRequestResponse` |
| GET | `/v1/items/{id}/worker` | `ItemWorker` |
| GET | `/v1/items/{id}/worker/logs` | None: log text |
| POST | `/v1/items/{id}/worker/restart` | `WorkerActionResponse` |
| POST | `/v1/items/{id}/worker/stop` | `WorkerActionResponse` |
| POST | `/v1/items/{id}/worker/tool-vm` | `CreateWorkerToolVmRequest` → `CreateWorkerToolVmResponse` |
| GET | `/v1/keys` | bare array of `FlowApiKey` |
| POST | `/v1/keys` | `CreateFlowApiKeyRequest` → `CreateFlowApiKeyResponse` |
| DELETE | `/v1/keys/{id}` | None: no JSON body |
| GET | `/v1/me/action-summary` | `ActionSummary` |
| GET | `/v1/me/notifications` | `GetNotificationsResponse` (query `surface=mobile`, `since`, `limit`; `Cache-Control: no-store`) |
| GET | `/v1/me/preferences` | `GetMyPreferencesResponse` |
| PATCH | `/v1/me/preferences` | `UpdateMyPreferencesRequest` → `UpdateMyPreferencesResponse` |
| GET | `/v1/me/push-registrations` | `ListPushRegistrationsResponse` |
| POST | `/v1/me/push-registrations` | `RegisterPushEndpointRequest` → `PushRegistrationMetadata` |
| DELETE | `/v1/me/push-registrations/{registration_id}` | None: no JSON body (`204`) |
| GET | `/v1/milestones` | bare array of `Milestone` |
| POST | `/v1/milestones` | `CreateMilestoneRequest` → `Milestone` |
| POST | `/v1/milestones/reorder` | `ReorderMilestonesRequest` → bare array of `Milestone` |
| GET | `/v1/milestones/{id}` | `Milestone` |
| PATCH | `/v1/milestones/{id}` | `UpdateMilestoneRequest` → `Milestone` |
| DELETE | `/v1/milestones/{id}` | None: no JSON body |
| POST | `/v1/milestones/{id}/activate` | `ActivateMilestoneRequest` → `Milestone` |
| POST | `/v1/milestones/{id}/complete` | `CompleteMilestoneRequest` → `CompleteMilestoneResponse` |
| GET | `/v1/milestones/{id}/items` | bare array of `WorkItem` |
| GET | `/v1/milestones/{id}/links` | `MilestoneLinks` |
| POST | `/v1/milestones/{id}/links` | `LinkMilestoneRequest` → `MilestoneLinks` |
| DELETE | `/v1/milestones/{id}/links/{child_id}` | None: no JSON body |
| GET | `/v1/notifications/subscribe` | `Notification`, `NotificationDismissed`, `NotificationBadge`, `NotificationKeepalive`, `CeremonyStatusChanged` (WebSocket frames) |
| GET | `/v1/policy` | `FlowPolicyDocument` |
| PUT | `/v1/policy` | `ReplaceFlowPolicyDocumentRequest` → `FlowPolicyDocumentRevision` |
| POST | `/v1/policy/check` | `CheckFlowPolicyRequest` → `CheckFlowPolicyResponse` |
| GET | `/v1/policy/groups` | bare array of `FlowPolicyGroup` |
| POST | `/v1/policy/groups/{group}/members` | `AddFlowPolicyGroupMembersRequest` → `FlowPolicyDocumentRevision` |
| DELETE | `/v1/policy/groups/{group}/members/{principal}` | `FlowPolicyDocumentRevision` |
| POST | `/v1/policy/import` | HuJSON text → `FlowPolicyDocumentRevision` |
| GET | `/v1/policy/revisions` | bare array of `FlowPolicyDocumentRevision` |
| GET | `/v1/policy/revisions/{revision}` | `FlowPolicyDocumentRevisionDetail` |
| POST | `/v1/policy/rollback` | `RollbackFlowPolicyDocumentRequest` → `FlowPolicyDocumentRevision` |
| GET | `/v1/policy/rules` | bare array of `FlowPolicyRule` |
| POST | `/v1/policy/rules` | `CreateFlowPolicyRuleRequest` → `FlowPolicyRuleResponse` |
| PATCH | `/v1/policy/rules/{id}` | `UpdateFlowPolicyRuleRequest` → `FlowPolicyRuleResponse` |
| DELETE | `/v1/policy/rules/{id}` | `FlowPolicyDocumentRevision` |
| GET | `/v1/policy/setup-grants/grants` | `ListSetupGrantsResponse` |
| POST | `/v1/policy/setup-grants/grants/bulk-revoke` | `BulkRevokeSetupGrantsRequest` → `BulkRevokeSetupGrantsResponse` |
| POST | `/v1/policy/setup-grants/grants/revoke` | `RevokeSetupGrantRequest` → `RevokeSetupGrantResponse` |
| GET | `/v1/policy/setup-grants/rules` | `ListSetupGrantRulesResponse` |
| POST | `/v1/policy/setup-grants/rules/disable` | `DisableSetupGrantsRequest` → `DisableSetupGrantsResponse` |
| POST | `/v1/policy/setup-grants/rules/enable` | `EnableSetupGrantsRequest` → `EnableSetupGrantsResponse` |
| GET | `/v1/policy/shared` | `GetPolicyResponse` |
| PUT | `/v1/policy/shared` | `ReplacePolicyRequest` → `ReplacePolicyResponse` |
| GET | `/v1/policy/shared/capabilities` | `ListCapabilitiesResponse` |
| GET | `/v1/policy/shared/revisions` | `ListPolicyRevisionsResponse` |
| GET | `/v1/policy/shared/revisions/{revision}` | `GetPolicyRevisionResponse` |
| POST | `/v1/policy/shared/rollback` | `RollbackPolicyRequest` → `RollbackPolicyResponse` |
| POST | `/v1/policy/shared/validate` | `ValidatePolicyRequest` → `ValidatePolicyResponse` |
| GET | `/v1/principals` | `ListFlowPrincipalsResponse` |
| GET | `/v1/projects` | bare array of `FlowProject` |
| POST | `/v1/projects` | `CreateFlowProjectRequest` → `FlowProject` |
| GET | `/v1/projects/{id}` | `FlowProject` |
| PATCH | `/v1/projects/{id}` | `UpdateFlowProjectRequest` → `FlowProject` |
| DELETE | `/v1/projects/{id}` | None: no JSON body |
| GET | `/v1/projects/{id}/audit` | `ListFlowAuditEventsResponse` |
| GET | `/v1/projects/{id}/bot` | `ProjectBot` |
| POST | `/v1/projects/{id}/bot` | `CreateProjectBotRequest` → `ProjectBotKeyResponse` |
| DELETE | `/v1/projects/{id}/bot` | None: no JSON body |
| POST | `/v1/projects/{id}/bot/rotate-key` | `ProjectBotKeyResponse` |
| GET | `/v1/projects/{id}/instances` | bare array of `WorkflowInstance` |
| GET | `/v1/projects/{id}/work-items` | bare array of `WorkItem` |
| GET | `/v1/push/sender-info` | `GetPushSenderInfoResponse` |
| POST | `/v1/refs` | `ResolveRefsRequest` → `ResolveRefsResponse` |
| POST | `/v1/resource-share-events` | `CreateResourceShareEventRequest` → `CreateResourceShareEventResponse` |
| POST | `/v1/runtime/_diag/start` | None: only for Flow's own end-to-end tests |
| POST | `/v1/runtime/_diag/stop` | None: only for Flow's own end-to-end tests |
| POST | `/v1/runtime/agents/{id}/start` | `StartRuntimeAgentRequest` → `RuntimeAgentResponse` |
| POST | `/v1/runtime/agents/{id}/stop` | `StopRuntimeAgentRequest` → `RuntimeAgentResponse` |
| POST | `/v1/scheduler/_diag/claim` | None: only for Flow's own end-to-end tests |
| POST | `/v1/scheduler/_diag/release` | None: only for Flow's own end-to-end tests |
| GET | `/v1/schedules` | `ListSchedulesResponse` |
| POST | `/v1/schedules` | `ScheduleRequest` → `Schedule` |
| GET | `/v1/schedules/{id}` | `Schedule` |
| PATCH | `/v1/schedules/{id}` | `ScheduleRequest` → `Schedule` |
| DELETE | `/v1/schedules/{id}` | None: no JSON body |
| GET | `/v1/settings/nexus-origins` | `GetTrustedNexusOriginsResponse` |
| PATCH | `/v1/settings/nexus-origins` | `PatchTrustedNexusOriginsRequest` → `GetTrustedNexusOriginsResponse`, or `Problem` (409, 422) |
| GET | `/v1/settings/runtime` | `GetRuntimeSettingsResponse` |
| PATCH | `/v1/settings/runtime` | `PatchRuntimeSettingsRequest` → `GetRuntimeSettingsResponse`, or `Problem` (409, 422) |
| GET | `/v1/storage/usage` | `StorageUsage` |
| GET | `/v1/templates` | bare array of `WorkflowTemplate` |
| POST | `/v1/templates` | `CreateWorkflowTemplateRequest` → `WorkflowTemplateDetail` |
| POST | `/v1/templates/import` | `ImportTemplateRequest` → `ImportTemplateResponse`, or `Problem` |
| POST | `/v1/templates/seed` | bare array of `WorkflowTemplate` |
| GET | `/v1/templates/{id}` | `WorkflowTemplateDetail` |
| PATCH | `/v1/templates/{id}` | `UpdateWorkflowTemplateRequest` → `WorkflowTemplateDetail` |
| DELETE | `/v1/templates/{id}` | None: no JSON body |
| POST | `/v1/templates/{id}/export` | `ExportTemplateRequest` → `ExportTemplateResponse`, or `Problem` |
| GET | `/v1/vocabularies` | bare array of `Vocabulary` |
| POST | `/v1/vocabularies` | `CreateVocabularyRequest` → `Vocabulary` |
| GET | `/v1/vocabularies/{id}` | `Vocabulary` |
| PATCH | `/v1/vocabularies/{id}` | `UpdateVocabularyRequest` → `Vocabulary` |
| DELETE | `/v1/vocabularies/{id}` | None: no JSON body |
| POST | `/v1/wakes` | `CreateWakeRequest` → `Wake` |
| GET | `/v1/wakes/stream` | `AgentWake` (server-sent events) |
| POST | `/v1/wakes/{wake_id}/ack` | None: no JSON body |
| POST | `/v1/webhooks/combine` | payloads of `workfort.combine.v1` (Standard Webhooks) |
| POST | `/v1/webhooks/github` | None: GitHub's own format |
| POST | `/v1/webhooks/nexus` | payloads of `workfort.nexus.v1`, such as JobFinished (Standard Webhooks) |
| POST | `/v1/webhooks/sharkfin` | `WakeEvent` (Standard Webhook) |
| GET | `/v1/worker-attempts/{attempt_id}/lease` | `WorkerAttemptLease` |
| GET | `/v1/worker-resources` | bare array of `WorkerResource` |
| PUT | `/v1/worker-resources` | `SetWorkerResourceRequest` → `WorkerResource` |
| GET | `/v1/worker-resources/check` | `CheckWorkerResourcesResponse` |
| GET | `/v1/workers` | bare array of `ItemWorker` |
| POST | `/v1/project-plans` | `PlanProjectRequest` → `PlanProjectResponse` |
| POST | `/v1/project-provisionings` | `StartProjectProvisioningRequest` → `StartProjectProvisioningResponse` |
| GET | `/v1/project-provisionings` | `ListProjectProvisioningsRequest` → `ListProjectProvisioningsResponse` |
| GET | `/v1/project-provisionings/{run_id}` | `GetProjectProvisioningResponse` |
| POST | `/v1/project-provisionings/{run_id}/steps/{step_id}/retry` | `RetryProjectStepRequest` → `RetryProjectStepResponse` |
| POST | `/v1/project-provisionings/{run_id}/steps/{step_id}/confirmation` | `RefreshProjectStepConfirmationRequest` → `RefreshProjectStepConfirmationResponse` |
| POST | `/v1/project-provisionings/{run_id}/steps/{step_id}/confirm` | `ConfirmProjectStepRequest` → `ConfirmProjectStepResponse` |
| POST | `/v1/project-provisionings/{run_id}/cancel` | `CancelProjectProvisioningRequest` → `CancelProjectProvisioningResponse` |
| POST | `/v1/provisioning/projects` | `ProvisionFlowProjectRequest` → `ProvisionFlowProjectResponse` |
| POST | `/v1/provisioning/instances` | `ProvisionWorkflowInstanceRequest` → `ProvisionWorkflowInstanceResponse` |
| POST | `/v1/provisioning/projects/{id}/conditional-delete` | `ConditionalDeleteFlowProjectRequest` → `ConditionalDeleteFlowProjectResponse` |
| POST | `/v1/provisioning/instances/{id}/conditional-delete` | `ConditionalDeleteWorkflowInstanceRequest` → `ConditionalDeleteWorkflowInstanceResponse` |
| GET | `/v1/instances/{id}/publication-policy` | `PublicationPolicy` |
| PUT | `/v1/instances/{id}/publication-policy` | `SetPublicationPolicyRequest` → `PublicationPolicy` |
| POST | `/v1/instances/{id}/publication-policy/revoke` | `RevokePublicationConsentRequest` → `PublicationPolicy` |
| GET | `/v1/instances/{id}/merge-policy` | `InstanceMergePolicy` |
| PUT | `/v1/instances/{id}/merge-policy` | `SetInstanceMergePolicyRequest` → `InstanceMergePolicy` |
| GET | `/v1/items/{id}/publication` | `WorkItemPublication` |

### Hive

| Method | Path | Type, or why none |
| --- | --- | --- |
| any | `/mcp` | None: MCP protocol |
| GET | `/ui/` | None: web assets |
| GET | `/ui/health` | `ServiceManifest` |
| GET | `/v1/account-rollouts` | bare array of `AccountRollout` |
| POST | `/v1/account-rollouts` | `CreateAccountRolloutRequest` → `CreateAccountRolloutResponse` |
| GET | `/v1/account-rollouts/{id}` | `AccountRollout` |
| POST | `/v1/account-rollouts/{id}/cancel` | `AccountRollout` |
| POST | `/v1/account-rollouts/{id}/pause` | `AccountRollout` |
| POST | `/v1/account-rollouts/{id}/resume` | `AccountRollout` |
| POST | `/v1/account-rollouts/{id}/skip/{agent}` | `AccountRollout` |
| GET | `/v1/agent-profiles` | bare array of `AgentProfile` |
| GET | `/v1/agents` | bare array of `AgentRecord` |
| POST | `/v1/agents` | `CreateAgentRequest` → `AgentRecord` |
| GET | `/v1/agents/by-identity/{handle}/card` | `AgentCard` |
| POST | `/v1/agents/claim` | `ClaimAgentRequest` → `AgentRecord` |
| GET | `/v1/agents/me` | `AgentRecord` |
| PUT | `/v1/agents/me/applied-profile` | `ReportAppliedProfileRequest` → `AppliedProfileStatus` |
| GET | `/v1/agents/me/handoff` | `AgentHandoff` |
| PUT | `/v1/agents/me/handoff` | `PutHandoffRequest` → `AgentHandoff` |
| DELETE | `/v1/agents/me/handoff` | None: no JSON body; `If-Match` with the `note_version` |
| GET | `/v1/agents/me/pause/watch` | `AgentPauseState` |
| GET | `/v1/agents/me/provisioning` | `ProvisioningResponse` |
| GET | `/v1/agents/me/tool-bindings` | `ListToolBindingsResponse` |
| GET | `/v1/agents/{id}` | `AgentRecord` |
| PUT | `/v1/agents/{id}` | `UpdateAgentRequest` → `AgentRecord` |
| DELETE | `/v1/agents/{id}` | None: no JSON body |
| PUT | `/v1/agents/{id}/access` | `SetAgentAccessRequest` → `SetAgentAccessResponse` |
| GET | `/v1/agents/{id}/handoff` | `AgentHandoff` |
| PUT | `/v1/agents/{id}/handoff` | `PutHandoffRequest` → `AgentHandoff` |
| DELETE | `/v1/agents/{id}/handoff` | None: no JSON body; `If-Match` with the `note_version` |
| GET | `/v1/agents/{id}/loaded-documents` | `AgentLoadedDocuments` |
| GET | `/v1/agents/{id}/memory` | bare array of `DocumentRecord` |
| POST | `/v1/agents/{id}/memory` | `WriteDocumentRequest` → `DocumentRecord` |
| GET | `/v1/agents/{id}/permissions` | bare array of `AgentPermission` |
| PUT | `/v1/agents/{id}/permissions` | `SetAgentPermissionsRequest` → bare array of `AgentPermission` |
| GET | `/v1/agents/{id}/profile` | `AgentProfile` |
| PUT | `/v1/agents/{id}/profile` | `PutProfileRequest` → `AgentProfile` |
| DELETE | `/v1/agents/{id}/profile` | `AgentProfile` |
| GET | `/v1/agents/{id}/provisioning` | `ProvisioningResponse` |
| POST | `/v1/agents/{id}/recover` | `RecoverAgentResponse` |
| POST | `/v1/agents/{id}/release` | `ReleaseAgentRequest` |
| POST | `/v1/agents/{id}/renew` | `RenewAgentLeaseRequest` |
| POST | `/v1/agents/{id}/replace` | `AgentReplacement` |
| POST | `/v1/agents/{id}/replacement-lock` | `AcquireReplacementLockRequest` → `ReplacementLock`, or `ReplacementLockConflict` (409) |
| DELETE | `/v1/agents/{id}/replacement-lock` | None: no JSON body |
| GET | `/v1/agents/{id}/replacements` | `ListAgentReplacementsResponse` |
| PUT | `/v1/agents/{id}/roles` | `SetAgentRolesRequest` → bare array of `AgentRoleAssignment` |
| PUT | `/v1/agents/{id}/switch` | `SwitchAgentRequest` → `AgentRecord` |
| GET | `/v1/agents/{id}/tool-bindings` | `ListToolBindingsResponse` |
| GET | `/v1/agents/{id}/verified-state` | `AgentVerifiedState` |
| PUT | `/v1/agents/{id}/verified-state` | `PutVerifiedStateRequest` → `AgentVerifiedState` |
| POST | `/v1/agents/{id}/wake` | `WakeAgentRequest` → `WakeAgentResponse` |
| GET | `/v1/agents/{id}/wake-spec` | `WakeSpec` |
| PUT | `/v1/agents/{id}/wake-spec` | `PutWakeSpecRequest` → `WakeSpec` |
| DELETE | `/v1/agents/{id}/wake-spec` | None: no JSON body |
| GET | `/v1/api-keys` | bare array of `ApiKey` |
| POST | `/v1/api-keys` | `CreateApiKeyRequest` → `CreateApiKeyResponse` |
| GET | `/v1/api-keys/{id}` | `ApiKey` |
| DELETE | `/v1/api-keys/{id}` | None: no JSON body |
| POST | `/v1/authz/check` | `CheckAuthzRequest` → `CheckAuthzResponse` |
| GET | `/v1/authz/invalidations/stream` | `StreamAuthzInvalidationsRequest` (query); the data of each server-sent event is an `AuthzInvalidationEvent` |
| POST | `/v1/auto-switch` | `StartAutoSwitchRequest` → `StartAutoSwitchResponse` |
| GET | `/v1/auto-switch/agents` | `ListAutoSwitchAgentsResponse` |
| GET | `/v1/base-prompts` | bare array of `BasePrompt` |
| POST | `/v1/base-prompts` | `CreateBasePromptRequest` → `BasePrompt` |
| GET | `/v1/base-prompts/{id}` | `BasePrompt` |
| PATCH | `/v1/base-prompts/{id}` | `UpdateBasePromptRequest` → `BasePrompt` |
| DELETE | `/v1/base-prompts/{id}` | None: no JSON body |
| GET | `/v1/catalog/accounts` | bare array of `ProviderAccount` |
| POST | `/v1/catalog/accounts` | `CreateProviderAccountRequest` → `ProviderAccount` |
| GET | `/v1/catalog/accounts/{account}` | `ProviderAccount` |
| PATCH | `/v1/catalog/accounts/{account}` | `UpdateProviderAccountRequest` → `ProviderAccount` |
| DELETE | `/v1/catalog/accounts/{account}` | None: no JSON body |
| GET | `/v1/catalog/accounts/{account}/models` | `CatalogModelsResponse` |
| PUT | `/v1/catalog/accounts/{account}/models` | `PutCatalogModelsRequest` → `CatalogModelsResponse` |
| GET | `/v1/catalog/accounts/{account}/sign-in` | `SignInStatus` |
| PUT | `/v1/catalog/accounts/{account}/sign-in/request` | `SignInRequest` → `SignInStatus` |
| GET | `/v1/catalog/accounts/{account}/sign-in/sealed` | `SealedSignIn` |
| POST | `/v1/catalog/accounts/{account}/sign-in/sealed` | `SealedSignIn` → `SignInStatus` |
| POST | `/v1/catalog/accounts/{account}/sign-in/start` | `SignInStatus` |
| PUT | `/v1/catalog/accounts/{account}/sign-in/state` | `ReportSignInStateRequest` → `SignInStatus` |
| GET | `/v1/catalog/credentials` | `ListCredentialRefsResponse` |
| PUT | `/v1/catalog/credentials` | `PutCredentialRefsRequest` → `PutCredentialRefsResponse` |
| GET | `/v1/catalog/presets` | bare array of `ModelPreset` |
| POST | `/v1/catalog/presets` | `CreateModelPresetRequest` → `ModelPreset` |
| GET | `/v1/catalog/presets/{name}` | `ModelPreset` |
| PATCH | `/v1/catalog/presets/{name}` | `UpdateModelPresetRequest` → `ModelPreset` |
| DELETE | `/v1/catalog/presets/{name}` | None: no JSON body |
| GET | `/v1/catalog/sign-in-settings` | `SignInSettings` |
| GET | `/v1/catalog/sign-ins` | bare array of `KeptSignIn` |
| GET | `/v1/commands` | `SlashCommandManifest` |
| GET | `/v1/commands/roster` | `SlashCommandAnswer` |
| GET | `/v1/directory/principals` | `PrincipalDirectory` |
| GET | `/v1/directory/teams` | `TeamDirectory` |
| GET | `/v1/directory/teams/history-checkpoint` | `TeamCreationCheckpoint` |
| POST | `/v1/document-revisions/purge` | `PurgeDocumentRevisionsRequest` → `PurgeDocumentRevisionsResponse` |
| GET | `/v1/documents` | `SearchDocumentsResponse` |
| GET | `/v1/documents/deleted` | `ListDeletedDocumentsResponse` |
| GET | `/v1/documents/{id}` | `DocumentRecord` |
| PUT | `/v1/documents/{id}` | `WriteDocumentRequest` → `DocumentRecord` |
| DELETE | `/v1/documents/{id}` | None: no JSON body |
| GET | `/v1/documents/{id}/attachments` | `ListDocumentAttachmentsResponse` |
| POST | `/v1/documents/{id}/attachments` | multipart form with the file → `DocumentAttachment` |
| POST | `/v1/documents/{id}/attachments/uploads` | `InitDocumentAttachmentUploadRequest` → `InitDocumentAttachmentUploadResponse` |
| POST | `/v1/documents/{id}/attachments/uploads/{upload_id}/commit` | `CommitDocumentAttachmentUploadRequest` → `DocumentAttachment` |
| GET | `/v1/documents/{id}/attachments/{att_id}` | None: file bytes |
| DELETE | `/v1/documents/{id}/attachments/{att_id}` | None: no JSON body |
| GET | `/v1/documents/{id}/revisions` | `ListDocumentRevisionsResponse` |
| GET | `/v1/documents/{id}/revisions/{number}` | `DocumentRevision` |
| POST | `/v1/documents/{id}/revisions/{number}/restore` | `DocumentRecord` |
| GET | `/v1/fleet/pause` | `FleetPauseSnapshot` |
| POST | `/v1/fleet/pause` | `PauseAgentsRequest` → `FleetPauseSnapshot` |
| GET | `/v1/fleet/pause/watch` | `FleetPauseSnapshot` |
| POST | `/v1/fleet/resume` | `ResumeAgentsRequest` → `FleetPauseSnapshot` |
| GET | `/v1/health` | `HiveHealth` |
| GET | `/v1/me/devices/grants` | `ListDeviceGrantsResponse` |
| GET | `/v1/me/devices/{kind}/{serial}/grants` | `DeviceGrants` |
| PUT | `/v1/me/devices/{kind}/{serial}/grants` | `PutDeviceGrantsRequest` → `DeviceGrants` |
| DELETE | `/v1/me/devices/{kind}/{serial}/grants` | None: no JSON body |
| GET | `/v1/me/preferences` | `ListPreferencesResponse` |
| GET | `/v1/me/preferences/{namespace}` | `PreferenceDocument` |
| PUT | `/v1/me/preferences/{namespace}` | `google.protobuf.Struct` (the value itself, any JSON object) → `PreferenceDocument` |
| PATCH | `/v1/me/preferences/{namespace}` | `google.protobuf.Struct` (the value itself, any JSON object) → `PreferenceDocument` |
| DELETE | `/v1/me/preferences/{namespace}` | None: no JSON body |
| GET | `/v1/memory/counts` | `MemoryCounts` |
| GET | `/v1/memory/review` | `MemoryReview` |
| GET | `/v1/memory/search` | bare array of `MemorySearchResult` |
| GET | `/v1/memory/{id}` | `DocumentRecord` |
| PATCH | `/v1/memory/{id}/marks` | `SetMemoryMarksRequest` → `DocumentRecord` |
| GET | `/v1/model-issues` | `ListModelIssuesResponse` |
| GET | `/v1/org/memory` | bare array of `DocumentRecord` |
| POST | `/v1/org/memory` | `WriteDocumentRequest` → `DocumentRecord` |
| PUT | `/v1/org/memory/{doc_id}` | `WriteDocumentRequest` → `DocumentRecord` |
| DELETE | `/v1/org/memory/{doc_id}` | None: no JSON body |
| GET | `/v1/permissions` | bare array of `PermissionRecord` |
| POST | `/v1/permissions` | `CreatePermissionRequest` → `PermissionRecord` |
| GET | `/v1/policy` | `HivePolicy` |
| GET | `/v1/policy/assignments` | `ListBundleAssignmentsResponse` |
| POST | `/v1/policy/assignments` | `CreateBundleAssignmentRequest` → `CreateBundleAssignmentResponse` |
| GET | `/v1/policy/assignments/{id}` | `GetBundleAssignmentResponse` |
| PUT | `/v1/policy/assignments/{id}` | `UpdateBundleAssignmentRequest` → `UpdateBundleAssignmentResponse` |
| DELETE | `/v1/policy/assignments/{id}` | None: no JSON body |
| GET | `/v1/policy/bundles` | `ListBundlesResponse` |
| POST | `/v1/policy/bundles` | `CreateBundleRequest` → `CreateBundleResponse` |
| GET | `/v1/policy/bundles/revisions` | `ListPolicyRevisionsResponse` |
| GET | `/v1/policy/bundles/revisions/{revision}` | `PolicyBundlesSnapshot` |
| POST | `/v1/policy/bundles/rollback` | `RollbackPolicyRequest` → `RollbackPolicyResponse` |
| GET | `/v1/policy/bundles/{name}` | `GetBundleResponse` |
| PUT | `/v1/policy/bundles/{name}` | `UpdateBundleRequest` → `UpdateBundleResponse` |
| DELETE | `/v1/policy/bundles/{name}` | None: no JSON body |
| POST | `/v1/policy/evaluate` | `EvaluateHivePolicyRequest` → `EvaluateHivePolicyResponse` |
| GET | `/v1/policy/groups` | bare array of `HivePolicyGroup` |
| POST | `/v1/policy/groups` | `CreateHivePolicyGroupRequest` → `HivePolicyGroup` |
| GET | `/v1/policy/groups/{name}` | `HivePolicyGroup` |
| PUT | `/v1/policy/groups/{name}` | `UpdateHivePolicyGroupRequest` → `HivePolicyGroup` |
| DELETE | `/v1/policy/groups/{name}` | None: no JSON body |
| POST | `/v1/policy/groups/{name}/members` | `AddHivePolicyGroupMemberRequest` → `HivePolicyGroup` |
| DELETE | `/v1/policy/groups/{name}/members/{principal}` | None: no JSON body |
| POST | `/v1/policy/import` | `ImportHivePolicyRequest` → `ImportHivePolicyResponse` |
| GET | `/v1/policy/rules` | bare array of `HivePolicyRule` |
| POST | `/v1/policy/rules` | `WriteHivePolicyRuleRequest` → `HivePolicyRule` |
| GET | `/v1/policy/rules/{id}` | `HivePolicyRule` |
| PUT | `/v1/policy/rules/{id}` | `WriteHivePolicyRuleRequest` → `HivePolicyRule` |
| DELETE | `/v1/policy/rules/{id}` | None: no JSON body |
| GET | `/v1/policy/setup-grants/grants` | `ListSetupGrantsResponse` |
| POST | `/v1/policy/setup-grants/grants/bulk-revoke` | `BulkRevokeSetupGrantsRequest` → `BulkRevokeSetupGrantsResponse` |
| POST | `/v1/policy/setup-grants/grants/revoke` | `RevokeSetupGrantRequest` → `RevokeSetupGrantResponse` |
| GET | `/v1/policy/setup-grants/rules` | `ListSetupGrantRulesResponse` |
| POST | `/v1/policy/setup-grants/rules/disable` | `DisableSetupGrantsRequest` → `DisableSetupGrantsResponse` |
| POST | `/v1/policy/setup-grants/rules/enable` | `EnableSetupGrantsRequest` → `EnableSetupGrantsResponse` |
| GET | `/v1/policy/shared/bundles` | `ListBundlesResponse` |
| POST | `/v1/profiles/resolve-candidates` | `ResolveCandidatesRequest` → `ResolveCandidatesResponse` |
| GET | `/v1/projects` | bare array of `ProjectRecord` |
| POST | `/v1/projects` | `CreateProjectRequest` → `ProjectRecord` |
| GET | `/v1/projects/{id}` | `ProjectRecord` |
| PATCH | `/v1/projects/{id}` | `UpdateProjectRequest` → `ProjectRecord` |
| DELETE | `/v1/projects/{id}` | None: no JSON body |
| GET | `/v1/projects/{id}/leads` | `ProjectLeadsResponse` |
| PUT | `/v1/projects/{id}/leads` | `SetProjectLeadsRequest` → `ProjectLeadsResponse`. `{id}` is the ID, never a name |
| GET | `/v1/projects/{id}/memory` | bare array of `DocumentRecord` |
| POST | `/v1/projects/{id}/memory` | `WriteDocumentRequest` → `DocumentRecord` |
| PUT | `/v1/projects/{id}/memory/{doc_id}` | `WriteDocumentRequest` → `DocumentRecord` |
| DELETE | `/v1/projects/{id}/memory/{doc_id}` | None: no JSON body |
| POST | `/v1/refs` | `ResolveRefsRequest` → `ResolveRefsResponse` |
| GET | `/v1/roles` | bare array of `RoleRecord` |
| POST | `/v1/roles` | `CreateRoleRequest` → `RoleRecord` |
| GET | `/v1/roles/{id}` | `RoleRecord` |
| PUT | `/v1/roles/{id}` | `UpdateRoleRequest` → `RoleRecord` |
| DELETE | `/v1/roles/{id}` | None: no JSON body |
| GET | `/v1/roles/{id}/documents` | bare array of `DocumentRecord` |
| POST | `/v1/roles/{id}/documents` | `WriteDocumentRequest` → `DocumentRecord` |
| PUT | `/v1/roles/{id}/lock` | `SetRoleLockRequest` → `RoleRecord` |
| PUT | `/v1/roles/{id}/owner` | `SetRoleOwnerRequest` → `RoleRecord` |
| GET | `/v1/runtime-env` | `ListRuntimeEnvResponse` |
| PUT | `/v1/runtime-env/{runtime}` | `PutRuntimeEnvRequest` → `RuntimeEnv` |
| DELETE | `/v1/runtime-env/{runtime}` | None: no JSON body |
| GET | `/v1/runtime-images` | `ListRuntimeImagesResponse` |
| GET | `/v1/runtime-images/resolve` | `RuntimeImage` |
| PUT | `/v1/runtime-images/{runtime}/{tool_set}` | `RuntimeImage` → `RuntimeImage` |
| DELETE | `/v1/runtime-images/{runtime}/{tool_set}` | None: no JSON body |
| GET | `/v1/settings/keepers` | `KeeperSettings` |
| PUT | `/v1/settings/keepers` | `PutKeeperSettingsRequest` → `KeeperSettings` |
| POST | `/v1/tasks` | `CreateTaskRequest` → `TaskRecord` |
| GET | `/v1/tasks/{id}` | `TaskRecord` |
| PUT | `/v1/tasks/{id}` | `UpdateTaskRequest` → `TaskRecord` |
| DELETE | `/v1/tasks/{id}` | None: no JSON body |
| GET | `/v1/teams` | bare array of `TeamRecord` |
| POST | `/v1/teams` | `CreateTeamRequest` → `TeamRecord` |
| GET | `/v1/teams/{id}` | `TeamRecord` |
| PUT | `/v1/teams/{id}` | `UpdateTeamRequest` → `TeamRecord` |
| PATCH | `/v1/teams/{id}` | `PatchTeamRequest` → `TeamRecord` |
| DELETE | `/v1/teams/{id}` | None: no JSON body |
| GET | `/v1/teams/{id}/members` | bare array of `TeamMember` |
| PUT | `/v1/teams/{id}/members` | `PutTeamMemberRequest` → `TeamMember` |
| DELETE | `/v1/teams/{id}/members/{kind}/{principal}` | None: no JSON body |
| GET | `/v1/teams/{id}/memory` | bare array of `DocumentRecord` |
| POST | `/v1/teams/{id}/memory` | `WriteDocumentRequest` → `DocumentRecord` |
| PUT | `/v1/teams/{id}/memory/{doc_id}` | `WriteDocumentRequest` → `DocumentRecord` |
| DELETE | `/v1/teams/{id}/memory/{doc_id}` | None: no JSON body |
| GET | `/v1/teams/{id}/profile` | `TeamProfile` |
| PUT | `/v1/teams/{id}/profile` | `PutProfileRequest` → `TeamProfile` |
| DELETE | `/v1/teams/{id}/profile` | `TeamProfile` |
| GET | `/v1/teams/{id}/tasks` | bare array of `TaskRecord` |
| GET | `/v1/tool-accounts` | bare array of `ToolAccount` |
| POST | `/v1/tool-accounts` | `ToolAccount` → `ToolAccount` |
| GET | `/v1/tool-accounts/{id}` | `ToolAccount` |
| PATCH | `/v1/tool-accounts/{id}` | `ToolAccount` → `ToolAccount` |
| DELETE | `/v1/tool-accounts/{id}` | None: no JSON body |
| GET | `/v1/tool-accounts/{id}/grants` | bare array of `ToolGrant` |
| PUT | `/v1/tool-accounts/{id}/grants/{agent_id}` | `ToolGrant` |
| DELETE | `/v1/tool-accounts/{id}/grants/{agent_id}` | None: no JSON body |
| GET | `/v1/tool-sets` | bare array of `ToolSet` |
| GET | `/v1/tool-sets/{name}` | `ToolSet` |
| PUT | `/v1/tool-sets/{name}` | `PutToolSetRequest` → `ToolSet` |
| DELETE | `/v1/tool-sets/{name}` | None: no JSON body |
| POST | `/v1/tool-sets/{name}/images` | `ReportToolSetImageRequest` → `ReportToolSetImageResponse` |
| POST | `/v1/provisioning/preview` | `PreviewProjectProvisioningRequest` → `PreviewProjectProvisioningResponse` |
| POST | `/v1/provisioning/teams` | `ProvisionTeamRequest` → `ProvisionTeamResponse` |
| POST | `/v1/provisioning/projects` | `ProvisionProjectRequest` → `ProvisionProjectResponse` |
| POST | `/v1/provisioning/roles` | `ProvisionRoleRequest` → `ProvisionRoleResponse` |
| POST | `/v1/provisioning/agents` | `ProvisionAgentRequest` → `ProvisionAgentResponse` |
| POST | `/v1/provisioning/agents/{agent_id}/runtime` | `ProvisionAgentRuntimeRequest` → `ProvisionAgentRuntimeResponse` |
| POST | `/v1/provisioning/agents/{agent_id}/conditional-delete` | `ConditionalDeleteAgentRequest` → `ConditionalDeleteAgentResponse` |
| POST | `/v1/provisioning/projects/{project_id}/conditional-delete` | `ConditionalDeleteProjectRequest` → `ConditionalDeleteProjectResponse` |
| POST | `/v1/provisioning/agents/{agent_id}/enrollment` | `EnrollAgentIdentityRequest` → `EnrollAgentIdentityResponse` |
| POST | `/v1/provisioning/enrollments/{enrollment_id}/status` | `GetAgentEnrollmentRequest` → `GetAgentEnrollmentResponse` |
| POST | `/v1/provisioning/enrollments/{enrollment_id}/revoke` | `RevokeAgentEnrollmentRequest` → `RevokeAgentEnrollmentResponse` |
| POST | `/v1/node-enrollment/sign` | `SignAgentEnrollmentCSRRequest` → `SignAgentEnrollmentCSRResponse` |
| POST | `/v1/node-enrollment/renew` | `RenewAgentCertificateRequest` → `RenewAgentCertificateResponse` |
| POST | `/v1/worker-enrollments` | `BeginWorkerAttemptEnrollmentRequest` → `BeginWorkerAttemptEnrollmentResponse` |
| POST | `/v1/worker-enrollments/{enrollment_id}/status` | `GetWorkerAttemptEnrollmentRequest` → `GetWorkerAttemptEnrollmentResponse` |
| POST | `/v1/worker-enrollments/{enrollment_id}/retire` | `RetireWorkerAttemptEnrollmentRequest` → `RetireWorkerAttemptEnrollmentResponse` |
| GET | `/v1/agents/{agent_id}/worker-pool-eligibility` | `WorkerPoolEligibility` |
| PUT | `/v1/agents/{agent_id}/worker-pool-eligibility` | `SetWorkerPoolEligibilityRequest` → `WorkerPoolEligibility` |

### Nexus

| Method | Path | Type, or why none |
| --- | --- | --- |
| GET | `/health` | `NexusHealth` |
| GET | `/ui/` | None: not JSON: logs, files, archives, streams, web assets |
| GET | `/ui/health` | `ServiceManifest` |
| GET | `/v1/admin/keys` | `ListNexusApiKeysResponse` |
| POST | `/v1/admin/keys` | `CreateNexusApiKeyRequest` → `CreateNexusApiKeyResponse` |
| POST | `/v1/admin/keys/register` | `RegisterNexusApiKeyRequest` → `NexusApiKey` |
| DELETE | `/v1/admin/keys/{id}` | `RevokeNexusApiKeyResponse` |
| GET | `/v1/admin/policy` | `NexusPolicyRevision` |
| PUT | `/v1/admin/policy` | `SetNexusPolicyRequest`, or the policy itself as text → `SetNexusPolicyResponse` |
| GET | `/v1/admin/policy/revisions` | `ListNexusPolicyRevisionsResponse` |
| GET | `/v1/admin/policy/revisions/{revision}` | `NexusPolicyRevision` |
| POST | `/v1/admin/policy/rollback` | `RollbackNexusPolicyRequest` → `SetNexusPolicyResponse` |
| POST | `/v1/admin/reload` | `ReloadNexusConfigResponse` |
| GET | `/v1/admin/webhooks` | `ListWebhookSubscriptionsResponse` |
| POST | `/v1/admin/webhooks` | `CreateWebhookSubscriptionRequest` → `CreateWebhookSubscriptionResponse` |
| GET | `/v1/admin/webhooks/{id}` | `WebhookSubscription` |
| DELETE | `/v1/admin/webhooks/{id}` | `DeleteWebhookSubscriptionResponse` |
| GET | `/v1/admin/webhooks/{id}/deliveries` | `ListWebhookDeliveriesResponse` |
| POST | `/v1/admin/webhooks/{id}/replay` | `ReplayWebhookResponse` |
| POST | `/v1/artifacts/oci/pull` | `PullOciArtifactRequest` → `PullOciArtifactResponse` |
| POST | `/v1/artifacts/oci/push` | `PushOciArtifactRequest` → `PushOciArtifactResponse` |
| GET | `/v1/auth/me` | `NexusCaller` |
| POST | `/v1/build-groups/plan` | `PlanBuildGroupRequest` → `PlanBuildGroupResponse` |
| GET | `/v1/build-groups/{id}` | `BuildGroupSummary` |
| GET | `/v1/bundles` | `ListStagedBundlesResponse` |
| GET | `/v1/bundles/{name}` | `StagedBundle` |
| PUT | `/v1/bundles/{name}` | `StagedBundle`; the request is a file or an archive, not JSON |
| DELETE | `/v1/bundles/{name}` | None: no JSON body |
| POST | `/v1/bundles/{name}/sync` | `SyncStagedBundleRequest` → `SyncStagedBundleResponse` |
| any | `/v1/cache/` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/changes` | `WaitQueueChangeResponse` |
| GET | `/v1/claims` | `MachineClaims` |
| POST | `/v1/claims` | `SubmitJobRequest` → `MachineClaims` |
| GET | `/v1/cluster/consensus` | `ConsensusStatus` |
| GET | `/v1/cluster/links` | `ListClusterLinksResponse` |
| POST | `/v1/cluster/members` | None: between nodes of one Nexus cluster, so the same service |
| DELETE | `/v1/cluster/members/{id}` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/cluster/placed` | None: between nodes of one Nexus cluster, so the same service |
| POST | `/v1/cluster/placed/{id}/cancel` | None: between nodes of one Nexus cluster, so the same service |
| POST | `/v1/cluster/placements` | None: between nodes of one Nexus cluster, so the same service |
| POST | `/v1/cluster/schedule-preview` | `PreviewScheduleRequest` → `PreviewScheduleResponse` |
| GET | `/v1/cluster/state` | `ClusterStateSnapshot`, always without `remote_devices`: those rows are only in the nodes' own snapshot |
| POST | `/v1/cluster/sync` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/commands` | `SlashCommandManifest` |
| GET | `/v1/commands/cluster` | `SlashCommandAnswer` |
| GET | `/v1/config` | `NexusConfig` |
| GET | `/v1/config/baseline` | `BaselineConfig` |
| PUT | `/v1/config/baseline` | `BaselineConfig` → `PutConfigSectionResponse` |
| GET | `/v1/config/builds` | `BuildsConfig` |
| PUT | `/v1/config/builds` | `BuildsConfig` → `PutConfigSectionResponse` |
| GET | `/v1/config/cloud_pools` | object of pool name to `CloudPoolConfig` |
| PUT | `/v1/config/cloud_pools` | object of pool name to `CloudPoolConfig` → `PutConfigSectionResponse` |
| GET | `/v1/config/cluster` | `ClusterConfig` |
| PUT | `/v1/config/cluster` | `ClusterConfig` → `PutConfigSectionResponse` |
| GET | `/v1/config/cluster-links` | bare array of `ClusterLinkPairConfig` |
| PUT | `/v1/config/cluster-links` | bare array of `ClusterLinkPairConfig` → `PutConfigSectionResponse` |
| GET | `/v1/config/engines` | `ListEngineConfigsResponse` |
| PUT | `/v1/config/engines/{name}` | `EngineConfig` → `PutNamedConfigResponse` |
| DELETE | `/v1/config/engines/{name}` | `DeleteNamedConfigResponse` |
| GET | `/v1/config/exec` | `ExecConfig` |
| PUT | `/v1/config/exec` | `ExecConfig` → `PutConfigSectionResponse` |
| GET | `/v1/config/gpu-clocks` | `GpuClocksConfig` |
| PUT | `/v1/config/gpu-clocks` | `GpuClocksConfig` → `PutConfigSectionResponse` |
| POST | `/v1/config/import` | `ImportNexusConfigRequest` → `ImportNexusConfigResponse` |
| GET | `/v1/config/listen` | bare array of strings |
| PUT | `/v1/config/listen` | bare array of strings → `PutConfigSectionResponse` |
| GET | `/v1/config/memory` | `MemoryConfig` |
| PUT | `/v1/config/memory` | `MemoryConfig` → `PutConfigSectionResponse` |
| GET | `/v1/config/peers` | `PeersConfig` |
| PUT | `/v1/config/peers` | `PeersConfig` → `PutConfigSectionResponse` |
| GET | `/v1/config/tools` | `ListToolConfigsResponse` |
| PUT | `/v1/config/tools/{name}` | `ToolConfig` → `PutNamedConfigResponse` |
| DELETE | `/v1/config/tools/{name}` | `DeleteNamedConfigResponse` |
| POST | `/v1/daemon/restart` | `RestartNexusDaemonResponse` |
| POST | `/v1/daemon/stop` | `StopNexusDaemonResponse` |
| POST | `/v1/delegated/jobs/{id}/artifact` | `DelegatedJobArtifactLinkRequest` → `DelegatedJobArtifactLinkResponse` |
| POST | `/v1/delegated/jobs/{id}/log` | `DelegatedJobLogRequest`; the answer is not JSON (`text/plain`, header `X-Output-Truncated`) |
| POST | `/v1/delegated/jobs/{id}/read` | `DelegatedJobReadRequest` → `Job` |
| GET | `/v1/devices` | bare array of `HostDevice` |
| POST | `/v1/devices` | `CreateHostDeviceRequest` → `HostDevice` |
| GET | `/v1/devices/{id}` | `HostDevice` |
| DELETE | `/v1/devices/{id}` | None: no JSON body |
| POST | `/v1/devices/{id}/attach` | `AttachHostDeviceRequest` → `VmOperationStatus` |
| POST | `/v1/devices/{id}/detach` | `VmOperationStatus` |
| GET | `/v1/disk` | `DiskStatus` |
| POST | `/v1/disk/scan` | `DiskStatus` |
| GET | `/v1/drive-snapshot-schedules` | bare array of `DriveSnapshotSchedule` |
| POST | `/v1/drive-snapshot-schedules` | `CreateDriveSnapshotScheduleRequest` → `DriveSnapshotSchedule` |
| GET | `/v1/drive-snapshot-schedules/{id}` | `DriveSnapshotSchedule` |
| PATCH | `/v1/drive-snapshot-schedules/{id}` | `UpdateDriveSnapshotScheduleRequest` → `DriveSnapshotSchedule` |
| DELETE | `/v1/drive-snapshot-schedules/{id}` | None: no JSON body |
| GET | `/v1/drive-snapshots` | bare array of `DriveSnapshot` |
| POST | `/v1/drive-snapshots` | `CreateDriveSnapshotRequest` → `DriveSnapshot` |
| GET | `/v1/drive-snapshots/{id}` | `DriveSnapshot` |
| PATCH | `/v1/drive-snapshots/{id}` | `UpdateDriveSnapshotRequest` → `DriveSnapshot` |
| DELETE | `/v1/drive-snapshots/{id}` | None: no JSON body |
| POST | `/v1/drive-snapshots/{id}/restore` | `RestoreDriveSnapshotRequest` → `Drive` |
| POST | `/v1/drive-snapshots/{id}/rollback` | `RollbackDriveSnapshotResponse` |
| GET | `/v1/drives` | bare array of `Drive` |
| POST | `/v1/drives` | `CreateDriveRequest` → `Drive` |
| POST | `/v1/drives/clone` | `CloneDriveRequest` → `Drive` |
| GET | `/v1/drives/{id}` | `Drive` |
| DELETE | `/v1/drives/{id}` | None: no JSON body |
| POST | `/v1/drives/{id}/attach` | `AttachDriveRequest` → `VmOperationStatus` |
| POST | `/v1/drives/{id}/detach` | `VmOperationStatus` |
| PUT | `/v1/drives/{id}/owner` | `SetDriveOwnerRequest` → `Drive` |
| PUT | `/v1/drives/{id}/pin-hot` | `SetDrivePinHotRequest` → `Drive` |
| PUT | `/v1/drives/{id}/snapshot-space` | `SetDriveSnapshotSpaceRequest` → `Drive` |
| POST | `/v1/drives/{id}/stage-hot` | `Drive` |
| GET | `/v1/engine-states` | `ListEngineStatesResponse` |
| GET | `/v1/engine-states/{name}` | `EngineState` |
| PUT | `/v1/engine-states/{name}` | `SetEngineStateRequest` → `SetEngineStateResponse` |
| DELETE | `/v1/engine-states/{name}` | `RemoveEngineStateResponse` |
| POST | `/v1/engine-states/{name}/resolve` | `ResolveEngineStateRequest` → `ResolveEngineStateResponse` |
| POST | `/v1/engine-states/{name}/verify` | `EngineState` |
| any | `/v1/gossip/` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/health` | `NexusHealth` |
| GET | `/v1/health/leader` | `NexusLeaderHealth` |
| GET | `/v1/images` | `ListImagesResponse` |
| GET | `/v1/images/export` | None: not JSON: logs, files, archives, streams, web assets |
| POST | `/v1/images/import` | None: not JSON: logs, files, archives, streams, web assets |
| POST | `/v1/images/pull` | `PullImageRequest` → `ImagePullResult`, or `ImageTask` with `async` |
| POST | `/v1/images/sync` | `SyncImageRequest` → `ImagePullResult`, or `ImageTask` with `async` |
| GET | `/v1/images/tasks` | `ListImageTasksResponse` |
| GET | `/v1/images/tasks/{id}` | `ImageTask` |
| GET | `/v1/job-format` | `JobFormat` |
| GET | `/v1/jobs` | `ListJobsResponse` |
| POST | `/v1/jobs` | `SubmitJobRequest` → `Job` |
| POST | `/v1/jobs/render` | `SubmitJobRequest` → `JobRender` |
| POST | `/v1/jobs/validate` | `SubmitJobRequest` → `ValidateJobResponse` |
| GET | `/v1/jobs/{id}` | `Job` |
| GET | `/v1/jobs/{id}/artifacts` | `ListJobArtifactsResponse` |
| GET | `/v1/jobs/{id}/artifacts/content` | None: not JSON: logs, files, archives, streams, web assets |
| POST | `/v1/jobs/{id}/cancel` | `Job` |
| GET | `/v1/jobs/{id}/engine-log` | None: not JSON: logs, files, archives, streams, web assets |
| GET | `/v1/jobs/{id}/execution-attempts` | `ListJobExecutionAttemptsResponse` |
| GET | `/v1/jobs/{id}/files` | `ListJobFilesResponse` |
| GET | `/v1/jobs/{id}/files/content` | None: not JSON: logs, files, archives, streams, web assets |
| POST | `/v1/jobs/{id}/move` | `MoveJobRequest` → `Job` |
| POST | `/v1/jobs/{id}/pause` | `PauseJobResponse` |
| PUT | `/v1/jobs/{id}/priority` | `SetJobPriorityRequest` → `Job` |
| GET | `/v1/jobs/{id}/render` | `JobRender` |
| POST | `/v1/jobs/{id}/requeue` | `Job` |
| POST | `/v1/jobs/{id}/resume` | `ResumeJobResponse` |
| GET | `/v1/jobs/{id}/steps/{step}/log` | None: not JSON: logs, files, archives, streams, web assets |
| POST | `/v1/network/reset` | `VmOperationStatus` |
| GET | `/v1/networks` | bare array of `VirtualNetwork` |
| POST | `/v1/networks` | `CreateVirtualNetworkRequest` → `VirtualNetwork` |
| GET | `/v1/networks/{id}` | `VirtualNetwork` |
| DELETE | `/v1/networks/{id}` | None: no JSON body |
| PUT | `/v1/networks/{id}/policy` | `SetVirtualNetworkPolicyRequest` → `VirtualNetwork` |
| POST | `/v1/node/cordon` | `SetNodeCordonRequest` → `MachineSchedule` |
| POST | `/v1/node/drain` | `DrainNodeRequest` → `DrainNodeResponse` |
| POST | `/v1/node/evacuate` | `EvacuateNodeRequest` → `EvacuateNodeResponse` |
| POST | `/v1/node/lend` | `NodeLendStatus` |
| POST | `/v1/node/link-mode` | `SetNodeLinkModeRequest` → `NodeLinkStatus` |
| GET | `/v1/node/logs` | None: not JSON: logs, files, archives, streams, web assets |
| GET | `/v1/node/publish` | `NodePublishStatus` |
| PUT | `/v1/node/publish` | `NodePublishSettings` → `NodePublishStatus` |
| POST | `/v1/node/reclaim` | `NodeLendStatus` |
| POST | `/v1/node/reconcile` | `ReconcileNodeResponse` |
| GET | `/v1/node/status` | `NodeStatus` |
| POST | `/v1/node/taints` | `SetNodeTaintsRequest` → `MachineSchedule` |
| GET | `/v1/node/telemetry` | `NodeTelemetry` |
| POST | `/v1/notify/test` | `TestNotificationResponse` |
| POST | `/v1/peer/remote-devices/bridges` | `CreateRemoteDevicePeerBridgeRequest` → `CreateRemoteDevicePeerBridgeResponse` |
| PATCH | `/v1/peer/remote-devices/bridges/{lease_id}` | `UpdateRemoteDevicePeerBridgeRequest` → `UpdateRemoteDevicePeerBridgeResponse` |
| DELETE | `/v1/peer/remote-devices/bridges/{lease_id}` | `DeleteRemoteDevicePeerBridgeRequest` |
| DELETE | `/v1/peer/remote-devices/leases/{lease_id}` | `NotifyRemoteDevicePeerLeaseEndedRequest` |
| POST | `/v1/peer/remote-devices/leases/{lease_id}/confirm` | `ConfirmRemoteDevicePeerLeaseRequest` → `ConfirmRemoteDevicePeerLeaseResponse` |
| GET | `/v1/peer/remote-devices/leases/{lease_id}/stream` | `RemoteDevicePeerStreamOpenRequest`, `RemoteDevicePeerStreamOpenResponse`, `RemoteDevicePeerStreamCloseFrame` (WebSocket text frames; binary frames stay raw) |
| POST | `/v1/peer/remote-devices/ownership/claim` | `ClaimRemoteDeviceOwnershipRequest` → `ClaimRemoteDeviceOwnershipResponse` |
| POST | `/v1/peer/remote-devices/ownership/coverage` | `RecordRemoteDeviceCoverageRequest` → `RecordRemoteDeviceCoverageResponse` |
| POST | `/v1/peer/remote-devices/ownership/lease-projection` | `SyncRemoteDeviceLeaseProjectionRequest` → `SyncRemoteDeviceLeaseProjectionResponse` |
| POST | `/v1/peer/remote-devices/ownership/release` | `ReleaseRemoteDeviceOwnershipRequest` → `ReleaseRemoteDeviceOwnershipResponse` |
| POST | `/v1/peer/remote-devices/ownership/renew` | `RenewRemoteDeviceOwnershipRequest` → `RenewRemoteDeviceOwnershipResponse` |
| POST | `/v1/peer/remote-devices/query` | `QueryLocalRemoteDevicesRequest` → `QueryLocalRemoteDevicesResponse` |
| POST | `/v1/peer/remote-devices/resolve-vm` | `ResolveRemoteDevicePeerVmRequest` → `ResolveRemoteDevicePeerVmResponse` |
| POST | `/v1/peer/remote-devices/{id}/attach` | `PeerAttachRemoteDeviceRequest` → `PeerAttachRemoteDeviceResponse` |
| POST | `/v1/peer/remote-devices/{id}/lease` | `PeerLeaseRemoteDeviceRequest` → `RemoteDeviceLease` |
| PATCH | `/v1/peer/remote-devices/{id}/lease` | `PeerExtendRemoteDeviceLeaseRequest` → `RemoteDeviceLease` |
| DELETE | `/v1/peer/remote-devices/{id}/lease` | `PeerUnleaseRemoteDeviceRequest` |
| PUT | `/v1/peer/remote-devices/{id}/session-grants` | `PeerPutRemoteDeviceSessionGrantsRequest` → `RemoteDeviceSessionGrants` |
| POST | `/v1/peer/remote-devices/{id}/session-grants/query` | `PeerGetRemoteDeviceSessionGrantsRequest` → `RemoteDeviceSessionGrants` |
| GET | `/v1/peers` | `ListPeersResponse` |
| any | `/v1/peers/{name}/{rest...}` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/prometheus/targets` | None: read by Prometheus service discovery |
| GET | `/v1/queue` | `QueueState` |
| GET | `/v1/queue/order` | `ListQueueOrderResponse` |
| POST | `/v1/queue/pause` | `QueueState` |
| GET | `/v1/queue/reservation` | `QueueReservationResponse` |
| POST | `/v1/queue/reservation` | `ReserveQueueRequest` → `QueueReservationResponse` |
| DELETE | `/v1/queue/reservation` | `QueueReservationResponse` |
| POST | `/v1/queue/resume` | `QueueState` |
| POST | `/v1/queue/unhalt` | `QueueState` |
| any | `/v1/raft/msg` | None: between nodes of one Nexus cluster, so the same service |
| POST | `/v1/rdma/gangs` | None: between nodes of one Nexus cluster, so the same service |
| DELETE | `/v1/rdma/gangs/{id}` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/rdma/ports` | `ListRdmaPortsResponse` |
| GET | `/v1/remote-devices` | `RemoteDeviceList` |
| GET | `/v1/remote-devices/connect` | `RegisterRemoteDevicesFrame`, `RemoteDevicesRegisteredFrame`, `RemoteDeviceLeaseUpdatedFrame`, `RemoteDeviceStreamOpenFrame`, `RemoteDeviceStreamReadyFrame`, `RemoteDeviceStreamCloseFrame`, `RemoteDeviceTunnelErrorFrame` (WebSocket text frames; binary frames stay raw: a 4-byte big-endian `stream_id`, then at most 256 KiB of data) |
| POST | `/v1/remote-devices/{id}/lease` | `LeaseRemoteDeviceRequest` → `RemoteDeviceLease` |
| PATCH | `/v1/remote-devices/{id}/lease` | `ExtendRemoteDeviceLeaseRequest` → `RemoteDeviceLease` |
| DELETE | `/v1/remote-devices/{id}/lease` | None: no JSON body |
| GET | `/v1/remote-devices/{id}/session-grants` | `RemoteDeviceSessionGrants` |
| PUT | `/v1/remote-devices/{id}/session-grants` | `PutRemoteDeviceSessionGrantsRequest` → `RemoteDeviceSessionGrants` |
| GET | `/v1/resources` | bare array of `MachineResource` |
| GET | `/v1/sd/prometheus` | None: read by Prometheus service discovery |
| POST | `/v1/state/apply` | `ApplyServerStateResponse` |
| GET | `/v1/state/changes` | `ListServerStateChangesResponse` |
| POST | `/v1/state/default` | `SetDefaultServerStateResponse` |
| POST | `/v1/state/import` | `ImportServerStatesRequest` → `ImportServerStatesResponse` |
| GET | `/v1/states` | `ListServerStatesResponse` |
| GET | `/v1/states/{name}` | `ServerState` |
| PUT | `/v1/states/{name}` | `SetServerStateRequest` → `SetServerStateResponse` |
| DELETE | `/v1/states/{name}` | `RemoveServerStateResponse` |
| GET | `/v1/storage/nfs` | `ListNfsMountsResponse` |
| POST | `/v1/storage/nfs/mount` | `MountNfsRequest` → `ListNfsMountsResponse` |
| POST | `/v1/storage/nfs/unmount` | `UnmountNfsRequest` → `UnmountNfsResponse` |
| any | `/v1/storage/receive` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/storage/usage` | `StorageUsage` |
| GET | `/v1/templates` | bare array of `ProvisioningTemplate` |
| POST | `/v1/templates` | `CreateProvisioningTemplateRequest` → `ProvisioningTemplate` |
| GET | `/v1/templates/{ref}` | `ProvisioningTemplate` |
| PUT | `/v1/templates/{ref}` | `UpdateProvisioningTemplateRequest` → `ProvisioningTemplate` |
| DELETE | `/v1/templates/{ref}` | None: no JSON body |
| POST | `/v1/tier/holds` | None: between nodes of one Nexus cluster, so the same service |
| DELETE | `/v1/tier/holds/{id}` | None: between nodes of one Nexus cluster, so the same service |
| POST | `/v1/tier/holds/{id}/heartbeat` | None: between nodes of one Nexus cluster, so the same service |
| POST | `/v1/tier/intakes` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/tier/intakes/{id}` | None: between nodes of one Nexus cluster, so the same service |
| DELETE | `/v1/tier/intakes/{id}` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/tier/manifest` | None: between nodes of one Nexus cluster, so the same service |
| POST | `/v1/tier/sums` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/tier/units` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/usage` | `MachineUsageReport`, or CSV with `format=csv` |
| POST | `/v1/usage/backfill` | `BackfillUsageResponse` |
| GET | `/v1/usage/intervals` | `ListUsageIntervalsResponse`, or CSV with `format=csv` |
| GET | `/v1/vms` | bare array of `Vm` |
| POST | `/v1/vms` | `CreateVmRequest` → `Vm` |
| GET | `/v1/vms/events` | `VmEvent` |
| POST | `/v1/vms/import` | None: not JSON: logs, files, archives, streams, web assets |
| GET | `/v1/vms/{id}` | `Vm` |
| PATCH | `/v1/vms/{id}` | `UpdateVmRequest` → `Vm` |
| DELETE | `/v1/vms/{id}` | None: no JSON body |
| GET | `/v1/vms/{id}/console` | None: not JSON: logs, files, archives, streams, web assets |
| GET | `/v1/vms/{id}/endpoints/{name}/metrics` | None: not JSON: logs, files, archives, streams, web assets |
| PUT | `/v1/vms/{id}/env` | `ReplaceVmEnvRequest` → `Vm` |
| PATCH | `/v1/vms/{id}/env` | `PatchVmEnvRequest` → `Vm` |
| POST | `/v1/vms/{id}/exec` | `ExecVmRequest` → `ExecVmResponse` |
| GET | `/v1/vms/{id}/exec/stream` | `ExecStreamClientMessage`, `ExecStreamServerMessage` (WebSocket binary messages, Protobuf binary encoding) |
| POST | `/v1/vms/{id}/exec/stream` | None: not JSON: logs, files, archives, streams, web assets |
| POST | `/v1/vms/{id}/exec-tokens` | `CreateExecTokenRequest` → `ExecTokenGrant` |
| DELETE | `/v1/vms/{id}/exec-tokens` | None: no JSON body |
| DELETE | `/v1/vms/{id}/exec-tokens/{token_id}` | None: no JSON body |
| POST | `/v1/vms/{id}/export` | None: not JSON: logs, files, archives, streams, web assets |
| PUT | `/v1/vms/{id}/health-check` | `SetVmHealthCheckRequest` → `Vm` |
| POST | `/v1/vms/{id}/heartbeat` | `VmHeartbeat` |
| POST | `/v1/vms/{id}/hold` | `HoldVmRequest` → `Vm` |
| DELETE | `/v1/vms/{id}/hold` | `ReleaseVmRequest` → `Vm` |
| PUT | `/v1/vms/{id}/image` | `SetVmImageRequest` → `Vm` |
| POST | `/v1/vms/{id}/interrupt` | `HoldVmRequest` → `Vm` |
| GET | `/v1/vms/{id}/logs` | None: not JSON: logs, files, archives, streams, web assets |
| POST | `/v1/vms/{id}/migrate` | `MigrateVmRequest` → `MigratedWorkload` |
| PUT | `/v1/vms/{id}/owner` | `SetVmOwnerRequest` → `Vm` |
| POST | `/v1/vms/{id}/pause` | `Vm` |
| PUT | `/v1/vms/{id}/resources` | `SetVmResourcesRequest` → `Vm` |
| PUT | `/v1/vms/{id}/restart-policy` | `SetVmRestartPolicyRequest` → `Vm` |
| POST | `/v1/vms/{id}/resume` | `Vm` |
| PUT | `/v1/vms/{id}/shares` | `ReplaceVmSharesRequest` → `Vm` |
| PATCH | `/v1/vms/{id}/shares` | `PatchVmSharesRequest` → `Vm` |
| GET | `/v1/vms/{id}/snapshots` | bare array of `VmSnapshot` |
| POST | `/v1/vms/{id}/snapshots` | `CreateVmSnapshotRequest` → `VmSnapshot` |
| DELETE | `/v1/vms/{id}/snapshots/{snap}` | None: no JSON body |
| POST | `/v1/vms/{id}/snapshots/{snap}/clone` | `CloneVmSnapshotRequest` → `Vm` |
| POST | `/v1/vms/{id}/snapshots/{snap}/restore` | None: no JSON body |
| POST | `/v1/vms/{id}/start` | `StartVmRequest` |
| POST | `/v1/vms/{id}/stop` | `StopVmRequest` |
| POST | `/v1/vms/{id}/sync-shell` | `Vm` |
| PUT | `/v1/vms/{id}/tags` | `ReplaceVmTagsRequest` → `Vm` |
| GET | `/v1/vpn/status` | `VpnStatus` |
| POST | `/v1/worker/leases` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/worker/leases/{id}` | None: between nodes of one Nexus cluster, so the same service |
| DELETE | `/v1/worker/leases/{id}` | None: between nodes of one Nexus cluster, so the same service |
| POST | `/v1/worker/leases/{id}/heartbeat` | None: between nodes of one Nexus cluster, so the same service |
| GET | `/v1/worker/leases/{id}/journal` | None: not JSON: logs, files, archives, streams, web assets |
| GET | `/{$}` | None: not JSON: logs, files, archives, streams, web assets |
| POST | `/v1/keyed/drives` | `CreateDriveRequest` → `CreateDriveResponse` |
| POST | `/v1/keyed/vms` | `CreateVmRequest` → `CreateVmResponse` |
| POST | `/v1/keyed/drives/{drive_id}/conditional-delete` | `ConditionalDeleteDriveRequest` → `ConditionalDeleteDriveResponse` |
| POST | `/v1/keyed/vms/{vm_id}/conditional-delete` | `ConditionalDeleteVmRequest` → `ConditionalDeleteVmResponse` |
| POST | `/v1/drives/{drive_id}/credential` | `EnrollDriveCredentialRequest` → `EnrollDriveCredentialResponse` |
| GET | `/v1/drives/{drive_id}/credential` | `GetDriveCredentialStatusRequest` → `GetDriveCredentialStatusResponse` |
| POST | `/v1/drives/{drive_id}/credential/retire` | `RetireDriveCredentialRequest` → `RetireDriveCredentialResponse` |

### Combine

| Method | Path | Type, or why none |
| --- | --- | --- |
| GET | `/api/v1/api-keys` | bare array of `CombineApiKey` |
| POST | `/api/v1/api-keys` | `CreateCombineApiKeyRequest` → `CreateCombineApiKeyResponse` |
| DELETE | `/api/v1/api-keys/{id}` | None: no JSON body |
| GET | `/api/v1/bundles/builds/{project}/{app}` | `ListWebBundleBuildsResponse` |
| GET | `/api/v1/bundles/cleanup` | `CleanUpWebBundlesResponse` |
| POST | `/api/v1/bundles/cleanup` | `CleanUpWebBundlesResponse` |
| GET | `/api/v1/bundles/covers/{project}/{app}/{digest}` | None: file bytes |
| HEAD | `/api/v1/bundles/covers/{project}/{app}/{digest}` | None: no body |
| GET | `/api/v1/bundles/files/{project}/{app}/{digest}/{path}` | None: file bytes |
| HEAD | `/api/v1/bundles/files/{project}/{app}/{digest}/{path}` | None: no body |
| GET | `/api/v1/bundles/manifests/{project}/{app}/{digest}` | `WebBundleManifest` |
| HEAD | `/api/v1/bundles/manifests/{project}/{app}/{digest}` | None: no body |
| POST | `/api/v1/bundles/promoted` | `ListPromotedWebBundlesRequest` → `ListPromotedWebBundlesResponse` |
| POST | `/api/v1/bundles/promotions` | `PromoteWebBundleRequest` → `PromoteWebBundleResponse` |
| GET | `/api/v1/bundles/promotions/{project}/{app}/{channel}` | `WebBundlePromotion` |
| POST | `/api/v1/bundles/uploads` | `BeginWebBundleUploadRequest` → `BeginWebBundleUploadResponse` |
| POST | `/api/v1/bundles/uploads/{upload}/complete` | `CompleteWebBundleUploadResponse` |
| PUT | `/api/v1/bundles/uploads/{upload}/files/{sha256}` | `UploadWebBundleFileResponse` |
| POST | `/api/v1/bundles/visibility` | `SetWebBundleVisibilityRequest` → `SetWebBundleVisibilityResponse` |
| GET | `/api/v1/bundles/visibility/{project}/{app}/{channel}` | `GetWebBundleVisibilityResponse` |
| GET | `/api/v1/network` | `UpstreamNetworkSettings` |
| PUT | `/api/v1/network` | `UpstreamNetworkSettings` → `UpstreamNetworkSettings` |
| GET | `/api/v1/policy` | `CombinePolicy` |
| PUT | `/api/v1/policy` | `CombinePolicyDocument`, also as HuJSON text → `CombinePolicyRevision` |
| GET | `/api/v1/policy/audit` | bare array of `CombinePolicyAuditRecord` |
| POST | `/api/v1/policy/check` | `CheckCombinePolicyRequest` → `CheckCombinePolicyResponse` |
| GET | `/api/v1/policy/groups` | `ListCombinePolicyGroupsResponse` |
| POST | `/api/v1/policy/groups` | `CreateCombinePolicyGroupRequest` → `CombinePolicyRevision` |
| DELETE | `/api/v1/policy/groups/{group}` | `CombinePolicyRevision` |
| PUT | `/api/v1/policy/groups/{group}/members/{principal}` | `CombinePolicyRevision` |
| DELETE | `/api/v1/policy/groups/{group}/members/{principal}` | `CombinePolicyRevision` |
| GET | `/api/v1/policy/revisions` | bare array of `CombinePolicyRevision` |
| GET | `/api/v1/policy/revisions/{rev}` | `CombinePolicyRevision` |
| POST | `/api/v1/policy/rollback` | `RollbackCombinePolicyRequest` → `CombinePolicyRevision` |
| GET | `/api/v1/policy/rules` | `ListCombinePolicyRulesResponse` |
| POST | `/api/v1/policy/rules` | `CombinePolicyRule` → `CombinePolicyRevision` |
| PUT | `/api/v1/policy/rules/{index}` | `CombinePolicyRule` → `CombinePolicyRevision` |
| DELETE | `/api/v1/policy/rules/{index}` | `CombinePolicyRevision` |
| GET | `/api/v1/policy/setup-grants/grants` | `ListSetupGrantsResponse` |
| POST | `/api/v1/policy/setup-grants/grants/bulk-revoke` | `BulkRevokeSetupGrantsRequest` → `BulkRevokeSetupGrantsResponse` |
| POST | `/api/v1/policy/setup-grants/grants/revoke` | `RevokeSetupGrantRequest` → `RevokeSetupGrantResponse` |
| GET | `/api/v1/policy/setup-grants/rules` | `ListSetupGrantRulesResponse` |
| POST | `/api/v1/policy/setup-grants/rules/disable` | `DisableSetupGrantsRequest` → `DisableSetupGrantsResponse` |
| POST | `/api/v1/policy/setup-grants/rules/enable` | `EnableSetupGrantsRequest` → `EnableSetupGrantsResponse` |
| GET | `/api/v1/policy/shared` | `GetPolicyResponse` |
| PUT | `/api/v1/policy/shared` | `ReplacePolicyRequest` → `ReplacePolicyResponse` |
| GET | `/api/v1/policy/shared/capabilities` | `ListCapabilitiesResponse` |
| POST | `/api/v1/policy/shared/eval` | `EvalPolicyRequest` → `EvalPolicyResponse` |
| GET | `/api/v1/policy/shared/revisions` | `ListPolicyRevisionsResponse` |
| GET | `/api/v1/policy/shared/revisions/{rev}` | `GetPolicyRevisionResponse` |
| POST | `/api/v1/policy/shared/rollback` | `RollbackPolicyRequest` → `RollbackPolicyResponse` |
| POST | `/api/v1/policy/shared/validate` | `ValidatePolicyRequest` → `ValidatePolicyResponse` |
| GET | `/api/v1/policy/teams` | `CombinePolicyTeamSync` |
| GET | `/api/v1/pulls` | bare array of `PullRequest` |
| GET | `/api/v1/repos` | bare array of `Repo` |
| POST | `/api/v1/repos` | `CreateRepoRequest` → `Repo`, or `ImportRepoResponse` with `upstream` set |
| POST | `/api/v1/repos/import` | `ImportRepoRequest` → `ImportRepoResponse` |
| GET | `/api/v1/repos/{repo}` | `Repo` |
| PATCH | `/api/v1/repos/{repo}` | `UpdateRepoRequest` → `Repo` |
| DELETE | `/api/v1/repos/{repo}` | None: no JSON body |
| GET | `/api/v1/repos/{repo}/blobs/lines` | `ListFileLinesResponse` |
| GET | `/api/v1/repos/{repo}/branches` | bare array of `RepoBranch` |
| GET | `/api/v1/repos/{repo}/ci/checks` | `ListCiChecksResponse` |
| GET | `/api/v1/repos/{repo}/ci/jobs/{job_id}/log` | `CiJobLog` |
| POST | `/api/v1/repos/{repo}/ci/runs/{run_id}/cancel` | `CancelCiRunResponse` |
| POST | `/api/v1/repos/{repo}/ci/runs/{run_id}/rerun-failed` | `RerunFailedCiJobsResponse`, or `CiRerunLimitError` (`409`) |
| POST | `/api/v1/repos/{repo}/ci/workflows/{workflow}/dispatch` | `DispatchCiWorkflowRequest` → `DispatchCiWorkflowResponse` |
| GET | `/api/v1/repos/{repo}/commits` | `ListRepoCommitsResponse` |
| GET | `/api/v1/repos/{repo}/commits/{sha}` | `GetRepoCommitResponse` |
| GET | `/api/v1/repos/{repo}/compare` | `CompareRefsResponse` |
| GET | `/api/v1/repos/{repo}/forge` | `ForgeState` |
| GET | `/api/v1/repos/{repo}/forge/desired` | `ForgeDesired` |
| PUT | `/api/v1/repos/{repo}/forge/desired` | `SetForgeDesiredRequest` → `ForgeDesired` |
| GET | `/api/v1/repos/{repo}/forge/diff` | `ForgeDiff` |
| GET | `/api/v1/repos/{repo}/forge/history` | `ListForgeDesiredResponse` |
| GET | `/api/v1/repos/{repo}/issues` | bare array of `Issue` |
| POST | `/api/v1/repos/{repo}/issues` | `CreateIssueRequest` → `Issue` |
| GET | `/api/v1/repos/{repo}/issues/{number}` | `Issue` |
| PATCH | `/api/v1/repos/{repo}/issues/{number}` | `UpdateIssueRequest` → `Issue` |
| GET | `/api/v1/repos/{repo}/issues/{number}/comments` | bare array of `IssueComment` |
| POST | `/api/v1/repos/{repo}/issues/{number}/comments` | `CreateCommentRequest` → `IssueComment` |
| GET | `/api/v1/repos/{repo}/paths` | `ListRepoPathsResponse` |
| GET | `/api/v1/repos/{repo}/pulls` | bare array of `PullRequest` |
| POST | `/api/v1/repos/{repo}/pulls` | `CreatePullRequestRequest` → `PullRequest` |
| GET | `/api/v1/repos/{repo}/pulls/{number}` | `PullRequest` |
| PATCH | `/api/v1/repos/{repo}/pulls/{number}` | `UpdatePullRequestRequest` → `PullRequest` |
| GET | `/api/v1/repos/{repo}/pulls/{number}/commits` | bare array of `RepoCommit` |
| GET | `/api/v1/repos/{repo}/pulls/{number}/diff` | diff as text; `RepoDiff` with `?format=json` |
| GET | `/api/v1/repos/{repo}/pulls/{number}/files` | bare array of `PullRequestFile` |
| POST | `/api/v1/repos/{repo}/pulls/{number}/merge` | `MergePullRequestRequest` → `PullRequest` |
| GET | `/api/v1/repos/{repo}/pulls/{number}/review-state` | `PullRequestReviewState` |
| PUT | `/api/v1/repos/{repo}/pulls/{number}/review-state` | `PullRequestReviewState` → `PullRequestReviewState` |
| GET | `/api/v1/repos/{repo}/pulls/{number}/reviews` | bare array of `PullRequestReview` |
| POST | `/api/v1/repos/{repo}/pulls/{number}/reviews` | `SubmitPullRequestReviewRequest` → `PullRequestReview` |
| GET | `/api/v1/repos/{repo}/revisions/resolve` | `ResolveRevisionRequest` (query) → `ResolveRevisionResponse` |
| GET | `/api/v1/repos/{repo}/revisions/{commit_sha}/file` | `ReadRevisionFileRequest` (query) → `ReadRevisionFileResponse` |
| GET | `/api/v1/repos/{repo}/revisions/{commit_sha}/search` | `SearchRevisionResponse` |
| GET | `/api/v1/repos/{repo}/revisions/{commit_sha}/tree` | `ListRevisionTreeRequest` (query) → `ListRevisionTreeResponse` |
| POST | `/api/v1/repos/{repo}/sync` | `SyncUpstreamRequest` → `SyncUpstreamResponse`, or `SyncUpstreamConflict` (`409`) |
| GET | `/api/v1/repos/{repo}/tags` | bare array of `RepoTag` |
| GET | `/api/v1/repos/{repo}/upstream` | `RepoUpstream` |
| PATCH | `/api/v1/repos/{repo}/upstream` | `UpdateRepoUpstreamRequest` → `RepoUpstream` |
| GET | `/api/v1/repos/{repo}/upstream/events` | `UpstreamEventPage` |
| GET | `/api/v1/repos/{repo}/upstream/issues` | `ListUpstreamIssuesResponse` |
| GET | `/api/v1/repos/{repo}/upstream/issues/{number}` | `UpstreamIssue` |
| POST | `/api/v1/repos/{repo}/upstream/issues/{number}/close` | `CloseUpstreamIssueRequest` → `UpstreamIssue` |
| POST | `/api/v1/repos/{repo}/upstream/issues/{number}/comments` | `CommentUpstreamIssueRequest` → `UpstreamIssueComment` |
| POST | `/api/v1/repos/{repo}/upstream/issues/{number}/reopen` | `ReopenUpstreamIssueRequest` → `UpstreamIssue` |
| GET | `/api/v1/repos/{repo}/upstream/prs` | `ListUpstreamPullRequestsResponse` |
| GET | `/api/v1/repos/{repo}/upstream/prs/{number}` | `UpstreamPullRequest` |
| PATCH | `/api/v1/repos/{repo}/upstream/prs/{number}` | `PatchUpstreamPullRequestRequest` → `UpstreamPullRequest` |
| POST | `/api/v1/repos/{repo}/upstream/prs/{number}/close` | `CloseUpstreamPullRequestRequest` → `UpstreamPullRequest` |
| GET | `/api/v1/repos/{repo}/upstream/prs/{number}/diff` | `RepoDiff` |
| POST | `/api/v1/repos/{repo}/upstream/prs/{number}/merge` | `MergeUpstreamPullRequestRequest` → `MergeUpstreamPullRequestResponse` |
| POST | `/api/v1/repos/{repo}/upstream/prs/{number}/review` | `ReviewUpstreamPullRequestRequest` → `ReviewUpstreamPullRequestResponse` |
| POST | `/api/v1/repos/{repo}/upstream/publish` | `PublishBranchRequest` → `PublishBranchResponse` |
| POST | `/api/v1/repos/{repo}/upstream/unpublish` | `UnpublishBranchRequest` → `UnpublishBranchResponse` |
| GET | `/api/v1/repos/{repo}/webhooks` | bare array of `RepoWebhook` |
| POST | `/api/v1/repos/{repo}/webhooks` | `CreateRepoWebhookRequest` → `RepoWebhook` |
| GET | `/api/v1/repos/{repo}/webhooks/{id}` | `RepoWebhook` |
| PATCH | `/api/v1/repos/{repo}/webhooks/{id}` | `UpdateRepoWebhookRequest` → `RepoWebhook` |
| DELETE | `/api/v1/repos/{repo}/webhooks/{id}` | None: no JSON body |
| POST | `/api/v1/repos/{repo}/webhooks/{id}/deliveries/redeliver` | `RedeliverFailedWebhooksResponse` |
| POST | `/api/v1/repos/{repo}/webhooks/{id}/deliveries/{delivery_id}/redeliver` | `RedeliverWebhookResponse` |
| GET | `/api/v1/settings` | bare array of `Setting` |
| GET | `/api/v1/settings/changes` | bare array of `SettingChange` |
| GET | `/api/v1/settings/{key}` | `Setting` |
| PUT | `/api/v1/settings/{key}` | `UpdateSettingRequest` → `Setting` |
| GET | `/api/v1/user` | `CurrentUser` |
| GET | `/api/v1/user/keys` | bare array of `UserSshKey` |
| POST | `/api/v1/user/keys` | `AddUserSshKeyRequest` → `UserSshKey` |
| DELETE | `/api/v1/user/keys/{id}` | None: no JSON body |
| GET | `/api/v1/user/tokens` | bare array of `UserToken` |
| POST | `/api/v1/user/tokens` | `CreateUserTokenRequest` → `CreateUserTokenResponse` |
| DELETE | `/api/v1/user/tokens/{id}` | None: no JSON body |
| POST | `/combine/v1/app-state/runtime/load` | `LoadAppStateRequest` → `LoadAppStateResponse` |
| GET | `/combine/v1/app-state/runtime/snapshots/{snapshot_id}/files/{sha256}` | None: file bytes |
| POST | `/combine/v1/app-state/runtime/writes` | `BeginAppStateWriteRequest` → `BeginAppStateWriteResponse` |
| POST | `/combine/v1/app-state/runtime/writes/{write_id}/complete` | `CompleteAppStateWriteRequest` → `CompleteAppStateWriteResponse` |
| PUT | `/combine/v1/app-state/runtime/writes/{write_id}/files/{sha256}` | `UploadAppStateFileRequest` → `UploadAppStateFileResponse` |
| DELETE | `/combine/v1/app-state/user/conflicts/{snapshot_id}` | `DiscardAppStateConflictResponse` |
| POST | `/combine/v1/app-state/user/delete-all` | `DeleteAllAppStateRequest` → `DeleteAllAppStateResponse` |
| GET | `/combine/v1/app-state/user/invitations` | `ListAppStateInvitationsResponse` |
| POST | `/combine/v1/app-state/user/invitations/{invitation_id}/accept` | `AcceptAppStateInvitationRequest` → `AcceptAppStateInvitationResponse` |
| POST | `/combine/v1/app-state/user/invitations/{invitation_id}/decline` | `DeclineAppStateInvitationRequest` → `DeclineAppStateInvitationResponse` |
| POST | `/combine/v1/app-state/user/invitations/{invitation_id}/withdraw` | `WithdrawAppStateInvitationRequest` → `WithdrawAppStateInvitationResponse` |
| GET | `/combine/v1/app-state/user/slots` | `ListAppStateSlotsResponse` |
| POST | `/combine/v1/app-state/user/slots` | `CreateAppStateSlotRequest` → `CreateAppStateSlotResponse` |
| PATCH | `/combine/v1/app-state/user/slots/{slot_id}` | `RenameAppStateSlotRequest` → `RenameAppStateSlotResponse` |
| DELETE | `/combine/v1/app-state/user/slots/{slot_id}` | `DeleteAppStateSlotResponse` |
| GET | `/combine/v1/app-state/user/slots/{slot_id}/snapshots` | `ListAppStateSnapshotsResponse` |
| POST | `/combine/v1/app-state/user/snapshots/{snapshot_id}/fork` | `ForkAppStateSnapshotRequest` → `ForkAppStateSnapshotResponse` |
| POST | `/combine/v1/app-state/user/snapshots/{snapshot_id}/share` | `ShareAppStateSnapshotRequest` → `ShareAppStateSnapshotResponse` |
| GET | `/ui/` | None: web assets |
| GET | `/ui/health` | `ServiceManifest` |
| GET | `/v1/health` | `CombineHealth` |
| GET | `/v1/storage/usage` | `StorageUsage` |
| any | `/{repo}/...` | None: git and Git LFS protocols |
| POST | `/api/v1/import-sources` | `CreateImportSourceRequest` → `CreateImportSourceResponse` |
| DELETE | `/api/v1/import-sources/{import_ref}` | `DeleteImportSourceResponse` |
| POST | `/api/v1/forge-grants` | `CreateForgeGrantRequest` → `CreateForgeGrantResponse` |
| GET | `/api/v1/forge-grants` | `ListForgeGrantsResponse` |
| POST | `/api/v1/forge-grants/{grant_id}/revoke` | `RevokeForgeGrantRequest` → `RevokeForgeGrantResponse` |
| POST | `/api/v1/provisioning/preview` | `PreviewRepoProvisioningRequest` → `PreviewRepoProvisioningResponse` |
| POST | `/api/v1/provisioning/repos` | `ProvisionRepoRequest` → `ProvisionRepoResponse` |
| POST | `/api/v1/provisioning/imports` | `StartImportRequest` → `StartImportResponse` |
| POST | `/api/v1/provisioning/imports/{operation_id}/status` | `GetImportRequest` → `GetImportResponse` |
| POST | `/api/v1/provisioning/imports/{operation_id}/cancel` | `CancelImportRequest` → `CancelImportResponse` |
| POST | `/api/v1/provisioning/imports/{operation_id}/resume` | `ResumeImportRequest` → `ResumeImportResponse` |
| POST | `/api/v1/provisioning/webhooks` | `ProvisionRepoWebhookRequest` → `ProvisionRepoWebhookResponse` |
| POST | `/api/v1/provisioning/repos/{repo_id}/conditional-delete` | `ConditionalDeleteRepoRequest` → `ConditionalDeleteRepoResponse` |
| POST | `/api/v1/provisioning/webhooks/{webhook_id}/conditional-delete` | `ConditionalDeleteRepoWebhookRequest` → `ConditionalDeleteRepoWebhookResponse` |
| POST | `/api/v1/workflow-actions/publish-branch` | `PublishForkBranchRequest` → `PublishForkBranchResponse` |
| POST | `/api/v1/workflow-actions/upstream-pull-requests` | `CreateUpstreamPullRequestRequest` → `CreateUpstreamPullRequestResponse` |
| POST | `/api/v1/workflow-actions/upstream-pull-requests/update` | `UpdateUpstreamPullRequestRequest` → `UpdateUpstreamPullRequestResponse` |
| POST | `/api/v1/workflow-actions/merge` | `WorkflowMergeRequest` → `WorkflowMergeResponse` |
| POST | `/api/v1/workflow-actions/revoke-publication` | `RevokeForgePublicationRequest` → `RevokeForgePublicationResponse` |
| POST | `/api/v1/workflow-actions/operations/{operation_id}/status` | `GetForgeOperationRequest` → `GetForgeOperationResponse` |
| GET | `/api/v1/provisioning/repos/{repo_id}/merge-policy` | `RepoMergePolicy` |
| PUT | `/api/v1/provisioning/repos/{repo_id}/merge-policy` | `SetRepoMergePolicyRequest` → `RepoMergePolicy` |
| GET | `/api/v1/provisioning/repos/{repo_id}/contribution` | `RepoContribution` |

### Sharkfin

| Method | Path | Type, or why none |
| --- | --- | --- |
| GET | `/` | None: web page |
| GET | `/api/v1/a2ui/capabilities` | None: an A2UI document with the version (`1.0`) as its key |
| GET | `/api/v1/admin/custom-media/audit` | `ListCustomMediaAuditResponse` (query `ListCustomMediaAuditRequest`) |
| GET | `/api/v1/admin/custom-media/limits` | `CustomMediaLimits` |
| PUT | `/api/v1/admin/custom-media/limits` | `CustomMediaLimits` → `CustomMediaLimits` |
| POST | `/api/v1/admin/external-identities/deactivate` | `DeactivateExternalIdentityRequest` → `ChatIdentityActivation` |
| GET | `/api/v1/admin/identities` | `ListChatIdentitiesResponse` |
| POST | `/api/v1/admin/identities/{username}/deactivate` | `ChatIdentityActivation` |
| POST | `/api/v1/admin/identities/{username}/reactivate` | `ChatIdentityActivation` |
| PUT | `/api/v1/admin/identities/{username}/role` | `SetChatIdentityRoleRequest` → `SetChatIdentityRoleResponse` |
| DELETE | `/api/v1/admin/identities/{username}/sessions` | None: no JSON body |
| PUT | `/api/v1/admin/identities/{username}/type` | `SetChatIdentityTypeRequest` → `SetChatIdentityTypeResponse` |
| GET | `/api/v1/admin/policy` | `GetSharkfinPolicyResponse` |
| PUT | `/api/v1/admin/policy` | `SetSharkfinPolicyRequest` → `SetSharkfinPolicyResponse` |
| POST | `/api/v1/admin/policy/import` | `ImportSharkfinPolicyRequest` → `ImportSharkfinPolicyResponse` |
| GET | `/api/v1/admin/policy/revisions` | `ListSharkfinPolicyRevisionsResponse` |
| POST | `/api/v1/admin/policy/validate` | `ValidateSharkfinPolicyRequest` → `ValidateSharkfinPolicyResponse` |
| POST | `/api/v1/admin/rewrite-refs` | `RewriteMessageRefsRequest` → `RewriteMessageRefsResponse` |
| GET | `/api/v1/admin/roles` | `ListChatRolesResponse` |
| GET | `/api/v1/admin/seq-map` | `MessageSeqMap` |
| GET | `/api/v1/admin/settings` | `GetServerSettingsResponse` |
| PUT | `/api/v1/admin/settings` | `SetServerSettingRequest` → `SetServerSettingResponse` |
| GET | `/api/v1/admin/storage/retention` | `GetAttachmentRetentionPolicyResponse` (query `GetAttachmentRetentionPolicyRequest`) |
| PUT | `/api/v1/admin/storage/retention` | `UpdateAttachmentRetentionPolicyRequest` → `UpdateAttachmentRetentionPolicyResponse` |
| GET | `/api/v1/agent-holds` | `ActiveHoldResponse` (Flow's type) |
| POST | `/api/v1/agent-holds` | `HoldMessageSenderRequest` → `Hold` (Flow's type) |
| POST | `/api/v1/agent-holds/{id}/release` | `ReleaseMessageSenderHoldRequest` → `Hold`, or `409` with `HoldConflict` (Flow's types) |
| GET | `/api/v1/api-keys` | bare array of `SharkfinApiKey` |
| POST | `/api/v1/api-keys` | `CreateSharkfinApiKeyRequest` → `SharkfinApiKey` |
| DELETE | `/api/v1/api-keys/{id}` | None: no JSON body |
| POST | `/api/v1/attachments/urls` | `CreateAttachmentUrlsRequest` |
| GET | `/api/v1/attachments/{id}` | `AttachmentDetails` |
| POST | `/api/v1/attachments/{id}/check-access` | `CheckAttachmentAccessRequest` → `CheckAttachmentAccessResponse` |
| GET | `/api/v1/attachments/{id}/share` | `GetAttachmentShareResponse` |
| POST | `/api/v1/attachments/{id}/share` | `CreateAttachmentShareRequest` → `AttachmentShareLink`, or `409` with `AttachmentShareExistsError` |
| DELETE | `/api/v1/attachments/{id}/share` | None: no JSON body |
| POST | `/api/v1/auth/register` | `RegisteredIdentity` |
| GET | `/api/v1/auth/session` | `GetSessionResponse` |
| POST | `/api/v1/auth/session` | `CreateSessionResponse` |
| DELETE | `/api/v1/auth/session` | None: no JSON body |
| GET | `/api/v1/auto-away-policy` | `AutoAwayPolicy` |
| PUT | `/api/v1/auto-away-policy` | `SetAutoAwayPolicyRequest` → `AutoAwayPolicy` |
| GET | `/api/v1/avatars/{avatar_ref}` | None: a redirect, or file bytes |
| GET | `/api/v1/card-actions/{id}` | `StoredCardAction` |
| POST | `/api/v1/card-function-calls/{call_id}/respond` | `RespondCardFunctionRequest` → `RespondCardFunctionResponse` |
| GET | `/api/v1/channel-aliases` | bare array of `ChannelAlias` |
| DELETE | `/api/v1/channel-aliases/{alias}` | None: no JSON body |
| GET | `/api/v1/channels` | bare array of `ChannelRecord` |
| POST | `/api/v1/channels` | `CreateChannelRequest` |
| GET | `/api/v1/channels/{channel}` | `ChannelRecord` |
| PATCH | `/api/v1/channels/{channel}` | `UpdateChannelRequest` → one of `RenameChannelResponse`, `SetChannelDisplayNameResponse`, `SetChannelVisibilityResponse`, `SetChannelTeamResponse`, `SetChannelDefaultResponse`, `MoveChannelResponse` |
| POST | `/api/v1/channels/{channel}/aliases` | `AddChannelAliasRequest` → `ChannelAlias` |
| POST | `/api/v1/channels/{channel}/archive` | `ArchiveChannelResponse` |
| POST | `/api/v1/channels/{channel}/ask` | `AskQuestionRequest` |
| POST | `/api/v1/channels/{channel}/attachments` | `UploadAttachmentResponse` |
| POST | `/api/v1/channels/{channel}/attachments/direct-uploads` | `InitDirectUploadRequest` → `InitDirectUploadResponse` |
| POST | `/api/v1/channels/{channel}/attachments/direct-uploads/{upload_id}/commit` | `CommitDirectUploadRequest` → `UploadAttachmentResponse` |
| DELETE | `/api/v1/channels/{channel}/attachments/{id}` | None: no JSON body |
| POST | `/api/v1/channels/{channel}/join` | None: no JSON body |
| GET | `/api/v1/channels/{channel}/live-designs` | `ListLiveDesignsResponse` |
| GET | `/api/v1/channels/{channel}/messages` | bare array of `ChannelMessage` |
| POST | `/api/v1/channels/{channel}/messages` | `SendMessageRequest` |
| GET | `/api/v1/channels/{channel}/messages/{seq}` | `ChannelMessage` |
| POST | `/api/v1/channels/{channel}/messages/{seq}/a2ui-checklist` | `ToggleChecklistItemRequest` → `ToggleChecklistItemResponse` |
| POST | `/api/v1/channels/{channel}/messages/{seq}/a2ui-resolve` | `ResolveQuestionRequest` |
| POST | `/api/v1/channels/{channel}/messages/{seq}/a2ui-respond` | `AnswerQuestionRequest` → `AnswerQuestionResponse` |
| POST | `/api/v1/channels/{channel}/messages/{seq}/card-actions` | `ActOnCardRequest` → `ActOnCardResponse` |
| GET | `/api/v1/channels/{channel}/messages/{seq}/card-errors` | `ListCardErrorsResponse` |
| POST | `/api/v1/channels/{channel}/messages/{seq}/card-errors` | `ReportCardErrorRequest` → `ReportCardErrorResponse` |
| POST | `/api/v1/channels/{channel}/messages/{seq}/card-function-calls` | `CallCardFunctionRequest` → `CallCardFunctionResponse` |
| GET | `/api/v1/channels/{channel}/messages/{seq}/card-revisions/{revision}` | `CardRevision` |
| POST | `/api/v1/channels/{channel}/messages/{seq}/card-updates` | `UpdateCardRequest` → `UpdateCardResponse` |
| GET | `/api/v1/channels/{channel}/messages/{seq}/reactions` | `ListReactionsResponse` |
| POST | `/api/v1/channels/{channel}/messages/{seq}/reactions` | `AddReactionRequest` |
| PUT | `/api/v1/channels/{channel}/messages/{seq}/reactions/{emoji}` | `AddReactionResponse` |
| DELETE | `/api/v1/channels/{channel}/messages/{seq}/reactions/{emoji}` | `AddReactionResponse` |
| PUT | `/api/v1/channels/{channel}/messages/{seq}/reactions/custom/{custom_emoji_id}` | `AddReactionResponse` |
| DELETE | `/api/v1/channels/{channel}/messages/{seq}/reactions/custom/{custom_emoji_id}` | `AddReactionResponse` |
| GET | `/api/v1/channels/{channel}/messages/{seq}/references` | `ListMessageReferencesResponse` (path and query `ListMessageReferencesRequest`) |
| PUT | `/api/v1/channels/{channel}/notify` | `SetChannelNotifyRequest` → `SetChannelNotifyResponse` |
| POST | `/api/v1/channels/{channel}/read` | `MarkReadRequest` |
| GET | `/api/v1/channels/{channel}/read-cursors` | `ListReadCursorsResponse` |
| PUT | `/api/v1/channels/{channel}/star` | `SetChannelStarRequest` → `ChannelStar` |
| POST | `/api/v1/channels/{channel}/unarchive` | `ArchiveChannelResponse` |
| GET | `/api/v1/channels/{channel}/wake-agents` | `ListWakeAgentsResponse` (query `ListWakeAgentsRequest`) |
| PUT | `/api/v1/channels/{channel}/wake-agents/{username}` | `WakeAgent` |
| DELETE | `/api/v1/channels/{channel}/wake-agents/{username}` | None: no JSON body |
| GET | `/api/v1/custom-media` | `ListCustomMediaResponse` (query `ListCustomMediaRequest`) |
| POST | `/api/v1/custom-media` | `UploadCustomMediaRequest` (parts of `multipart/form-data`, with the file last) → `CustomMediaAsset` |
| PATCH | `/api/v1/custom-media/{id}` | `UpdateCustomMediaRequest` → `CustomMediaAsset` |
| DELETE | `/api/v1/custom-media/{id}` | `RetireCustomMediaResponse` |
| GET | `/api/v1/custom-media/{id}/content` | None: file bytes |
| GET | `/api/v1/custom-media/{id}/still` | None: file bytes |
| GET | `/api/v1/handles` | bare array of `Handle` |
| GET | `/api/v1/handles/{slug}` | `Handle` |
| POST | `/api/v1/handles/{slug}/claim` | `HandleHolderChange` |
| POST | `/api/v1/handles/{slug}/release` | `HandleHolderChange` |
| POST | `/api/v1/live-designs` | `StartLiveDesignRequest` → `LiveDesignSession` |
| POST | `/api/v1/live-designs/access-check` | `CheckLiveDesignAccessRequest` → `CheckLiveDesignAccessResponse` |
| POST | `/api/v1/live-designs/owner-check` | `CheckLiveDesignOwnerSessionRequest` → `CheckLiveDesignOwnerSessionResponse` |
| GET | `/api/v1/live-designs/{id}` | `LiveDesignSession` |
| PATCH | `/api/v1/live-designs/{id}` | `PublishLiveDesignRevisionRequest` → `LiveDesignSession` |
| POST | `/api/v1/live-designs/{id}/end` | `EndLiveDesignRequest` → `LiveDesignSession` |
| POST | `/api/v1/live-designs/{id}/errors` | `ReportLiveDesignErrorRequest` → `ReportLiveDesignErrorResponse` |
| GET | `/api/v1/me/auto-away` | `MyAutoAwayResponse` |
| PUT | `/api/v1/me/auto-away` | `SetMyAutoAwayRequest` → `MyAutoAwayResponse` |
| PUT | `/api/v1/me/avatar` | multipart image upload → `MyAvatarResponse` |
| DELETE | `/api/v1/me/avatar` | None: no JSON body |
| GET | `/api/v1/me/decisions` | `ListMyDecisionsResponse` (query `ListMyDecisionsRequest`) |
| GET | `/api/v1/me/metadata` | `MyMetadataResponse` |
| PUT | `/api/v1/me/metadata` | `PublishedMetadata` → `MyMetadataResponse` |
| PATCH | `/api/v1/me/metadata` | `google.protobuf.Struct` (a merge patch of `PublishedMetadata`: null removes a key) → `MyMetadataResponse` |
| GET | `/api/v1/me/notification-preferences` | `NotificationModes` |
| PUT | `/api/v1/me/notification-preferences` | `NotificationModes` → `NotificationModes` |
| GET | `/api/v1/me/preferences` | `UserPreferences` |
| PATCH | `/api/v1/me/preferences` | `UpdateUserPreferencesRequest` → `UserPreferences` |
| GET | `/api/v1/me/reaction-wakes` | `ReactionWakeModes` |
| PUT | `/api/v1/me/reaction-wakes` | `SetReactionWakeModeRequest` → `ReactionWakeModes` |
| GET | `/api/v1/me/sidebar-order` | `GetSidebarOrderResponse` |
| PUT | `/api/v1/me/sidebar-order/{parent_channel_id}` | `SetSidebarOrderRequest` → `SidebarOrder` |
| PUT | `/api/v1/me/state` | `SetPresenceStateRequest` → `UserPresence` |
| GET | `/api/v1/me/status` | `MyStatus` |
| PUT | `/api/v1/me/status` | `SetMyStatusRequest` → `MyStatus` |
| DELETE | `/api/v1/me/status` | `MyStatus` |
| GET | `/api/v1/me/wake-channels` | `ListWakeChannelsResponse` (query `ListWakeChannelsRequest`) |
| PUT | `/api/v1/me/wake-channels/{channel}` | `WakeChannel` |
| DELETE | `/api/v1/me/wake-channels/{channel}` | None: no JSON body |
| GET | `/api/v1/media/config` | `MediaConfig` |
| GET | `/api/v1/messages/search` | `SearchMessagesResponse` (query `SearchMessagesRequest`) |
| POST | `/api/v1/messages/reactions/batch` | `BatchListReactionsRequest` → `BatchListReactionsResponse` |
| POST | `/api/v1/messages/{id}/a2ui-checklist` | `ToggleChecklistItemRequest` → `ToggleChecklistItemResponse` |
| POST | `/api/v1/messages/{id}/a2ui-outcome` | `UpdatePromptOutcomeRequest` → `UpdatePromptOutcomeResponse` |
| POST | `/api/v1/messages/{id}/a2ui-resolve` | `ResolveQuestionRequest` |
| POST | `/api/v1/messages/{id}/a2ui-respond` | `AnswerQuestionRequest` → `AnswerQuestionResponse` |
| POST | `/api/v1/messages/{id}/card-actions` | `ActOnCardRequest` → `ActOnCardResponse` |
| GET | `/api/v1/messages/{id}/card-errors` | `ListCardErrorsResponse` |
| POST | `/api/v1/messages/{id}/card-errors` | `ReportCardErrorRequest` → `ReportCardErrorResponse` |
| POST | `/api/v1/messages/{id}/card-function-calls` | `CallCardFunctionRequest` → `CallCardFunctionResponse` |
| GET | `/api/v1/messages/{id}/card-revisions/{revision}` | `CardRevision` |
| POST | `/api/v1/messages/{id}/card-updates` | `UpdateCardRequest` → `UpdateCardResponse` |
| GET | `/api/v1/messages/{id}/reactions` | `ListReactionsResponse` |
| POST | `/api/v1/messages/{id}/reactions` | `AddReactionRequest` |
| PUT | `/api/v1/messages/{id}/reactions/{emoji}` | `AddReactionResponse` |
| DELETE | `/api/v1/messages/{id}/reactions/{emoji}` | `AddReactionResponse` |
| PUT | `/api/v1/messages/{id}/reactions/custom/{custom_emoji_id}` | `AddReactionResponse` |
| DELETE | `/api/v1/messages/{id}/reactions/custom/{custom_emoji_id}` | `AddReactionResponse` |
| GET | `/api/v1/policy/setup-grants/grants` | `ListSetupGrantsResponse` |
| POST | `/api/v1/policy/setup-grants/grants/bulk-revoke` | `BulkRevokeSetupGrantsRequest` → `BulkRevokeSetupGrantsResponse` |
| POST | `/api/v1/policy/setup-grants/grants/revoke` | `RevokeSetupGrantRequest` → `RevokeSetupGrantResponse` |
| GET | `/api/v1/policy/setup-grants/rules` | `ListSetupGrantRulesResponse` |
| POST | `/api/v1/policy/setup-grants/rules/disable` | `DisableSetupGrantsRequest` → `DisableSetupGrantsResponse` |
| POST | `/api/v1/policy/setup-grants/rules/enable` | `EnableSetupGrantsRequest` → `EnableSetupGrantsResponse` |
| GET | `/api/v1/presence` | `ListUserPresenceResponse` |
| GET | `/api/v1/presence/{target}` | `UserPresence` |
| GET | `/api/v1/stats/messages` | `GetMessageStatsResponse` |
| GET | `/api/v1/storage/attachments` | `ListAttachmentStorageResponse` (query `ListAttachmentStorageRequest`) |
| POST | `/api/v1/storage/attachments/prune` | `ExecuteAttachmentPruneRequest` → `ExecuteAttachmentPruneResponse` |
| POST | `/api/v1/storage/attachments/prune/preview` | `PreviewAttachmentPruneRequest` → `PreviewAttachmentPruneResponse` |
| POST | `/api/v1/wake/check-target` | `CheckWakeTargetRequest` → `CheckWakeTargetResponse` |
| GET | `/api/v1/wake/events` | `WakeEvent` |
| GET | `/api/v1/watches` | bare array of `ChannelWatch` |
| GET | `/api/v1/webhooks` | bare array of `MessageWebhook` |
| POST | `/api/v1/webhooks` | `RegisterWebhookRequest` |
| POST | `/api/v1/webhooks/alertmanager` | None: Alertmanager's own format |
| POST | `/api/v1/webhooks/flow` | `HoldEvent` (Standard Webhook) |
| PATCH | `/api/v1/webhooks/{id}` | `UpdateWebhookRequest` → `MessageWebhook` |
| DELETE | `/api/v1/webhooks/{id}` | None: no JSON body |
| GET | `/assets/` | None: web assets |
| GET | `/auth/callback` | None: browser redirects of the OpenID Connect sign-in |
| GET | `/auth/login` | None: browser redirects of the OpenID Connect sign-in |
| GET | `/auth/logout` | None: browser redirects of the OpenID Connect sign-in |
| POST | `/auth/logout` | None: browser redirects of the OpenID Connect sign-in |
| GET | `/auth/logout/callback` | None: browser redirects of the OpenID Connect sign-in |
| GET | `/c/{channel}` | None: web page |
| GET | `/c/{channel}/{seq}` | None: web page |
| GET | `/channels/{channel}` | None: web page |
| any | `/mcp` | None: MCP protocol |
| GET | `/media/{id}` | None: file bytes |
| GET | `/metrics` | None: Prometheus text |
| GET | `/notifications/subscribe` | `Notification` (with `ReactionWakeMetadata` as the `metadata` of a reaction), `NotificationDismissed` (WebSocket frames) |
| GET | `/presence` | `SocketFrame` with `PresenceMessageNotice` (WebSocket frames) |
| GET | `/s/{token}` | None: file bytes |
| GET | `/stats` | None: web page |
| any | `/ui/` | None: web assets |
| GET | `/ui/health` | `ServiceManifest` |
| GET | `/v1/health` | `SharkfinHealth` |
| GET | `/v1/storage/usage` | `StorageUsage` |
| GET | `/ws` | `SocketFrame`; [`socket.proto`](../proto/workfort/sharkfin/v1/socket.proto) lists the type of each `d` (WebSocket frames) |
| POST | `/api/v1/provisioning/channels/preview` | `PreviewChannelProvisioningRequest` → `PreviewChannelProvisioningResponse` |
| POST | `/api/v1/provisioning/channels` | `ProvisionChannelRequest` → `ProvisionChannelResponse` |
| POST | `/api/v1/provisioning/channels/{channel_uuid}/conditional-archive` | `ConditionalArchiveChannelRequest` → `ConditionalArchiveChannelResponse` |

### Pylon

Errors of the calls under `/api/admin/`, of `/api/fort-icon` and of `/api/maintenance-notices`, sign-in errors (`401`) on every path, and the `500`
answers of the route, network policy, endpoint and certificate settings APIs under `/v1` are
`AdminError` ([`admin_error.proto`](../proto/workfort/pylon/v1/admin_error.proto)).

| Method | Path | Type, or why none |
| --- | --- | --- |
| any | `/.well-known/jwks.json` | None: defined by OAuth 2.0 and OpenID Connect |
| any | `/.well-known/openid-configuration` | None: defined by OAuth 2.0 and OpenID Connect |
| GET | `/.well-known/workfort/browser-check/` | None: web page or no body |
| POST | `/.well-known/workfort/browser-check/start` | None: web page or no body |
| POST | `/.well-known/workfort/preview-launch/redeem` | `RedeemPreviewTicketRequest` → `RedeemPreviewTicketResponse`, on the preview's own origin |
| GET | `/api/admin/catalog-sources` | `ListCatalogSourcesResponse` |
| POST | `/api/admin/catalog-sources` | `CreateCatalogSourceRequest` → `CatalogSource` |
| GET | `/api/admin/catalog-sources/{id}` | `CatalogSource` |
| PATCH | `/api/admin/catalog-sources/{id}` | `PatchCatalogSourceRequest` → `CatalogSource` |
| DELETE | `/api/admin/catalog-sources/{id}` | None: no JSON body |
| GET | `/api/admin/ceremony-origins` | `ListCeremonyOriginsResponse`. Refusals of these calls: `CeremonyOriginError`, but `AdminError` for `401` |
| POST | `/api/admin/ceremony-origins` | `CreateCeremonyOriginRequest` → `CreateCeremonyOriginResponse` |
| GET | `/api/admin/ceremony-origins/{id}` | `GetCeremonyOriginResponse` |
| PUT | `/api/admin/ceremony-origins/{id}` | `UpdateCeremonyOriginRequest` → `UpdateCeremonyOriginResponse` |
| DELETE | `/api/admin/ceremony-origins/{id}` | `DeleteCeremonyOriginRequest` → `DeleteCeremonyOriginResponse` |
| GET | `/api/admin/certificate-renewal` | `CertificateRenewalDescriptor` (`404` with `AdminError` when it isn't configured) |
| PUT | `/api/admin/certificate-renewal` | `CertificateRenewalDescriptor` → `CertificateRenewalDescriptor` |
| DELETE | `/api/admin/certificate-renewal` | None: no JSON body |
| GET | `/api/admin/endpoints` | `ListAdminEndpointsResponse` |
| POST | `/api/admin/endpoints` | `AdminEndpoint` → `AdminEndpoint` |
| DELETE | `/api/admin/endpoints/{id}` | None: no JSON body |
| PUT | `/api/admin/maintenance-notices/{id}` | `SignedMaintenanceNotice` → `PutMaintenanceNoticeResponse` |
| any | `/api/admin/policy/` | None: answers 404 for unknown policy paths |
| GET | `/api/admin/policy/grants` | `ListPolicyGrantsResponse` |
| POST | `/api/admin/policy/grants` | `CreatePolicyGrantRequest` → `PolicyGrant` |
| DELETE | `/api/admin/policy/grants/{id}` | None: no JSON body |
| GET | `/api/admin/policy/groups` | `ListPolicyGroupMembersResponse` |
| POST | `/api/admin/policy/groups/{group}/members` | `AddPolicyGroupMemberRequest` → `PolicyGroupMember` |
| DELETE | `/api/admin/policy/groups/{group}/members/{principal}` | None: no JSON body |
| GET | `/api/admin/services` | `ListServiceRecordsResponse` |
| POST | `/api/admin/services` | `ServiceSpec` → `ServiceRecord` |
| POST | `/api/admin/services/probe` | `ProbeServiceRequest` → `ProbeServiceResponse` |
| GET | `/api/admin/services/{id}` | `ServiceRecord` |
| PUT | `/api/admin/services/{id}` | `ServiceSpec` → `ServiceRecord` |
| DELETE | `/api/admin/services/{id}` | None: no JSON body |
| GET | `/api/admin/settings` | `Settings` |
| PATCH | `/api/admin/settings` | `PatchSettingsRequest` → `Settings` |
| GET | `/api/admin/theme` | `ThemePayload`, for readers only: Pylon stores any JSON object |
| PUT | `/api/admin/theme` | `ThemePayload` → `ThemePayload`, for clients only: Pylon stores any JSON object |
| DELETE | `/api/admin/theme` | None: no JSON body |
| POST | `/api/apps/launch` | `CreateAppLaunchRequest` → `CreateAppLaunchResponse` |
| POST | `/api/arcade/launch` | `CreateGameLaunchRequest` → `CreateGameLaunchResponse` |
| GET | `/api/catalog-sources` | `ListCatalogSourcesResponse` |
| GET | `/api/discovery` | `DiscoveryResponse` |
| GET | `/api/fort-icon` | None: PNG picture |
| PUT | `/api/fort-icon` | Raw picture bytes → `FortIconInfo` |
| DELETE | `/api/fort-icon` | None: no JSON body |
| GET | `/api/maintenance-notices` | `ListMaintenanceNoticesResponse` |
| POST | `/api/maintenance-notices/{id}/dismiss` | `DismissMaintenanceNoticeRequest` → no JSON body (`204`) |
| GET | `/api/services` | `ServiceList` |
| GET | `/api/shared-ui/builds/{build_id}/{path...}` | None: web assets |
| GET | `/api/shared-ui/manifest` | `SharedUIManifest` |
| GET | `/api/theme` | `ThemePayload`, for readers only: Pylon stores any JSON object |
| GET | `/metrics` | None: Prometheus text |
| any | `/oauth2/authorize` | None: defined by OAuth 2.0 and OpenID Connect |
| any | `/oauth2/token` | None: defined by OAuth 2.0 and OpenID Connect |
| GET | `/ui/health` | `ServiceManifest` |
| POST | `/v1/browser-checks` | `CreateBrowserCheckRequest` → `CreateBrowserCheckResponse` |
| GET | `/v1/browser-checks/{id}` | `GetBrowserCheckResponse` |
| GET | `/v1/endpoints` | `ListEndpointsResponse` |
| POST | `/v1/endpoints` | `CreateEndpointRequest` → `CreateEndpointResponse` |
| GET | `/v1/endpoints/{id}` | `GetEndpointResponse` |
| PATCH | `/v1/endpoints/{id}` | `UpdateEndpointRequest` → `UpdateEndpointResponse` |
| DELETE | `/v1/endpoints/{id}` | `DeleteEndpointResponse` |
| PUT | `/v1/endpoints/{id}/disabled` | `SetEndpointDisabledRequest` → `SetEndpointDisabledResponse` |
| GET | `/v1/health` | `PylonHealth` |
| GET | `/v1/network-policies` | `ListNetworkPoliciesResponse` |
| POST | `/v1/network-policies` | `CreateNetworkPolicyRequest` → `CreateNetworkPolicyResponse` |
| GET | `/v1/network-policies/{name}` | `GetNetworkPolicyResponse` |
| PATCH | `/v1/network-policies/{name}` | `UpdateNetworkPolicyRequest` → `UpdateNetworkPolicyResponse` |
| DELETE | `/v1/network-policies/{name}` | `DeleteNetworkPolicyResponse` |
| POST | `/v1/preview-targets` | `CreatePreviewTargetRequest` → `CreatePreviewTargetResponse` |
| DELETE | `/v1/preview-targets/{preview_ref}` | None: no JSON body |
| POST | `/v1/previews` | `CreatePreviewRequest` → `CreatePreviewResponse` |
| DELETE | `/v1/previews/{id}` | None: no JSON body |
| any | `/v1/previews/{id}/proxy` | None: the target's own HTTP and WebSocket |
| any | `/v1/previews/{id}/proxy/{path...}` | None: the target's own HTTP and WebSocket |
| GET | `/v1/routes` | `ListRoutesResponse` |
| POST | `/v1/routes` | `CreateRouteRequest` → `CreateRouteResponse` |
| GET | `/v1/routes/{id}` | `GetRouteResponse` |
| PATCH | `/v1/routes/{id}` | `UpdateRouteRequest` → `UpdateRouteResponse` |
| DELETE | `/v1/routes/{id}` | `DeleteRouteResponse` |
| POST | `/v1/webhooks/nexus` | `VmEvent` (Standard Webhook) |

## Still to do

- **Client and CLI endpoints.** [Endpoints per service](#endpoints-per-service)
  lists them all. Flow's, Hive's, Combine's, Sharkfin's and
  Pylon's have types. The work for the other:
  - Nexus: `wi_6bc36160` (device leases).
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
- **Wake answer.** Hive already sends `hold_check`, `hold_id`, `resize` and the
  statuses `held` and `hold_unavailable`, which `WakeAgentResponse` lacked.
- **Slash commands.** Nexus writes `kind`, `endpoint` and `route` directly on
  each command. Scope reads them only inside `action`, as Hive sends them, so it
  skips Nexus's `/cluster` and `/machines`. `SlashCommand` has `action` and not
  the flat keys, which nothing reads. Nexus is moving to `action`.
