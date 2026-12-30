# Project provisioning

Flow sets up a new or imported project for a person, across Hive, Combine,
Sharkfin, Nexus and itself. Each service has its own resources and types; the
rules they share are in `workfort.common.v1`. The `.proto` comments are the
contract. This page says where to find what, and how to test against it.

## Where it is

| File | Contents |
| --- | --- |
| [`common/v1/delegation.proto`](../proto/workfort/common/v1/delegation.proto) | Acting for someone else: the three contexts and what a service checks |
| [`common/v1/delegation_opt_in.proto`](../proto/workfort/common/v1/delegation_opt_in.proto) | Opting in to setup grants for new teams: operations, cutoff, disabling, revoking, order of checks |
| [`common/v1/provisioning.proto`](../proto/workfort/common/v1/provisioning.proto) | Idempotency, conditional cleanup, states, error codes, retained resources, audiences |
| [`common/v1/merge_policy.proto`](../proto/workfort/common/v1/merge_policy.proto) | `MergePolicy`, which Flow and Combine both enforce |
| [`flow/v1/project_provisioning.proto`](../proto/workfort/flow/v1/project_provisioning.proto) | Plan, start, follow, retry and cancel a run; progress events; Flow's projects and boards |
| [`flow/v1/publication.proto`](../proto/workfort/flow/v1/publication.proto) | What may leave the fort, and approvals bound to an exact commit and text |
| [`hive/v1/project_provisioning.proto`](../proto/workfort/hive/v1/project_provisioning.proto) | Projects, teams, roles, agents and their drives |
| [`hive/v1/project_api.proto`](../proto/workfort/hive/v1/project_api.proto) | Who leads a project, and changing it later |
| [`hive/v1/agent_enrollment.proto`](../proto/workfort/hive/v1/agent_enrollment.proto) | Certificates for agents, and signing requests from nodes |
| [`combine/v1/import_source.proto`](../proto/workfort/combine/v1/import_source.proto) | Private import sources and forge grants. The person calls these, never Flow |
| [`combine/v1/repo_provisioning.proto`](../proto/workfort/combine/v1/repo_provisioning.proto) | Repositories, imports, webhooks, contributing through a fork |
| [`combine/v1/workflow_action.proto`](../proto/workfort/combine/v1/workflow_action.proto) | Publishing, upstream pull requests and merges after the setup |
| [`sharkfin/v1/channel_provisioning.proto`](../proto/workfort/sharkfin/v1/channel_provisioning.proto) | Channels with an explicit audience |
| [`nexus/v1/keyed_create_api.proto`](../proto/workfort/nexus/v1/keyed_create_api.proto) | Drives and VMs with an idempotency key |
| [`nexus/v1/drive_credential_api.proto`](../proto/workfort/nexus/v1/drive_credential_api.proto) | Credentials a node makes on a drive |

## Which context

| Call | Context | A run? |
| --- | --- | --- |
| Preview | `DelegatedPreviewContext` | No. Refused by every call that changes something |
| A step of a run: create, status, cancel, cleanup | `DelegatedExecutionContext` | Yes |
| Publish, open or update a pull request, merge | `WorkflowActionContext` | No. The actor is whoever acts now |
| Drives, VMs, drive credentials | None: the caller acts for itself | No |
| Plans, runs, policies, new teams, import sources, grants | None: the person is signed in directly | No |
| Take the rights to publish out of a grant | None: `RevokeForgePublicationRequest` names the person and the instance | No |

## Who acts: people and agents

`WorkflowActionContext` names a person or an agent. The rules are in
[`common/v1/delegation.proto`](../proto/workfort/common/v1/delegation.proto).

| Actor | `actor_kind` | `actor_issuer` | `actor_subject` |
| --- | --- | --- | --- |
| Person | `ACTING_PRINCIPAL_KIND_HUMAN` | Exact verified OIDC `iss` | Exact verified OIDC `sub` |
| Agent of this fort's Hive | `ACTING_PRINCIPAL_KIND_AGENT` | `urn:workfort:hive:agents` | Exact Hive agent ID |

- **One value for agents:** the same for an mTLS client certificate and for a key
  bound to the agent. It is local to the fort, never an OIDC claim, and works
  without an OIDC provider.
- **The caller (Flow)** takes the agent ID only from the credential it verified,
  never from the spelling of a login, a person's API key, the issuer text of a
  certificate or a field the client sent.
- **Restricted credentials:** the context doesn't carry the restrictions of a
  credential, for example the scopes of a key. The caller enforces them. If it
  can't keep one across the call, it refuses the action and doesn't call.
- **The receiver** accepts the value only from a caller of the same fort that may
  delegate, and looks up in that fort's Hive that the agent is enabled and has the
  project assignment now. Any other pair of kind and issuer is
  `DELEGATION_DENIED`.
- **Mixed versions:** no fallback. An agent with an OIDC issuer is refused, and a
  refused caller doesn't try another issuer or kind.

## Setup grants for new teams

A receiver lets Flow act in a team only with an explicit permission for that team.
An administrator adds it by hand, or opts in once to grants for teams created from
then on. The rules are in
[`common/v1/delegation_opt_in.proto`](../proto/workfort/common/v1/delegation_opt_in.proto).

- **Separate:** each receiver has its own rules, off by default, for one calling
  service and one operation at a time. Only its policy administrator changes them.
- **New means created after the opt-in**, in the order that Hive proves
  ([`hive/v1/team_directory.proto`](../proto/workfort/hive/v1/team_directory.proto),
  "Creation history"). A team that a receiver only learns of later isn't new.
- **Disabling** stops new grants only. Issued grants stay visible and work until they
  are revoked, one at a time or in bulk. A revoked grant is never issued again.
- **By hand stays by hand:** nothing here changes a permission that was given by hand.
- **Changed history:** if Hive was restored or replaced so that the history up to the
  opt-in differs, the rule is suspended until an administrator opts in again.
- **The person still counts:** a grant is for the calling service. What the person may
  do is checked on every call.

The cases are in
[`contract-tests/delegation_opt_in_v1.json`](../contract-tests/delegation_opt_in_v1.json).

## New routes, not new fields

An older service ignores a field it doesn't know. With a context added to
`POST /v1/projects`, an older Hive would create the project with Flow's own
rights, and with a condition added to a `DELETE` it would delete without
checking. So everything here has a route of its own, which an older service
answers with 404 or 405. The caller then reports the component as unsupported, or
the resource as retained. It never uses the older route instead.

Requests wrap the existing create types (`ProvisionProjectRequest.project` is a
`CreateProjectRequest`), so a resource has one set of fields.

## The order of a setup

1. A new team is created in Hive by the person, before there is a plan. Every
   `team_id` is a real one: nothing is reserved. The team stays when the run is
   cancelled.
2. For a private source, or to create or publish to a repository on a forge, the
   person gives Combine their token directly and gets an `import_ref` or a pending
   `ForgeGrant`. Flow only sees the IDs.
3. The person confirms a plan. Flow creates the project and the agents before the
   resources they can see, so that the audience has the digest that was confirmed.
   A repository is for the team, privately, or for a wider audience that Combine
   can enforce. `AUDIENCE_SCOPE_MEMBERS` is only for channels, which can name
   their members: for a repository it is blocked in the preview and refused after
   that, and never becomes the team.
4. If an audience changed in between, nothing is shown to it. The step waits, and
   the person confirms that step again (`RefreshProjectStepConfirmationRequest`,
   `ConfirmProjectStepRequest`). An import keeps its staged content for up to 24
   hours and is resumed, not fetched again. `RetryProjectStepRequest` is only for
   the same input.

A service whose copy of Hive's directory doesn't have a new team or project yet
refreshes it once and then answers `UNAVAILABLE`, never `DELEGATION_DENIED`. A caller
without any permission, grant or enabled opt-in for the operation is refused before
that.

## Project Leads

Who leads a project is an explicit assignment in Hive of one agent to one project.
The rules are in [`hive/v1/project_api.proto`](../proto/workfort/hive/v1/project_api.proto).

- **Reading it:** `DirectoryProject.lead_agent_ids`. Empty or missing grants
  nothing. Chat handles, `is_lead`, role names and reporting lines never stand in
  for it, and a Lead of a sibling project in the same team is nobody here.
- **What it proves:** only that the agent is a Lead of that project. Merging and
  publishing still need their own policy and grant. They read the assignment when
  they act, also for queued work, and refuse when it can't be read.
- **In a setup:** the person chooses it (`AgentChoice.is_project_lead`). It is one
  of the few new fields on an existing request, so Flow checks for an older Hive
  twice: `project_lead_assignment_supported` in the preview before it sends
  anything, and `project_lead_assigned` in the answer. If the second check fails,
  the step fails, and the ordinary agent is cleaned up or reported as retained.
- **Staying current:** every change of the Leads changes `TeamDirectory.etag`. Ask
  with `If-None-Match` right before acting. Without a 304 or a new directory from
  that call, refuse: never use an allow from a cached directory.
- **Later:** `GET` and `PUT /v1/projects/{id}/leads`. The `PUT` takes only the
  immutable project ID, which the `GET` returns: a name can belong to another
  project by then. It needs the revision that the edit is based on, so a stale edit
  can't bring back a removed Lead. Removing all Leads needs `clear_all`, because an
  empty list looks like a missing one.
- **Who may assign:** only someone with the explicit right to manage project Leads
  on the owning team. Creating projects or agents doesn't include it, and an agent
  can't assign itself.
- **When it ends:** the agent is disabled, deleted or leaves the team, or the
  project moves to another team. Undoing any of these doesn't restore it. A move
  raises the revision of the Leads even when there are none.

## Two checks before anything is published

Flow checks its `PublicationPolicy.revision`, and Combine checks the `ForgeGrant`
by itself: state, revision, action, actor and target, again when a queued write
runs. Neither replaces the other, and neither passes a `MergePolicy`. Revoking the
consent stops Flow at once, but it is complete only when Combine confirmed that
the grant can't publish any more. Syncing goes on.

## Cleaning up

Conditional cleanup removes only what was **never** used. The first use is final:
an emptied repository or channel stays. The service checks and fences the resource
in one transaction before it revokes or removes anything outside, so a refused
cleanup has no effect at all. A run cleans up in reverse order (Dev before Lead,
agents before the project), and the Hive project stays while anything refers to
it, archived channels included. It also stays while it has a Lead, and for good
once somebody edited its Leads. Only an assignment that the run made itself, and
that ended with the cleanup of its agent, doesn't count.

## Contract vectors

[`contract-tests/project_provisioning.json`](../contract-tests/project_provisioning.json)
has the cases every service has to pass: races, lost answers, revoked rights,
older services, moved heads, late cancels, resources that were emptied. Each
vector has:

| Field | Meaning |
| --- | --- |
| `id`, `title` | Stable ID, and the rule in one sentence |
| `services` | Who has to test it. A vector that shows one service's route stands for the same rule in each of them |
| `given` | State before the first step |
| `steps` | In order: a `call` with its expected answer, a `message` that arrives, or an `event` that happens in between |
| `effects` | What must be true afterwards. Test these too: an answer alone doesn't show that nothing was created |

`unknown_enum_value` marks a request with an enum value that doesn't exist.
`if_none_match` is the `If-None-Match` header of a call. All
IDs, hosts and tokens are made up.

The tests here check that every body is exactly the type it names, in Go
and TypeScript, that each error code has its documented status, and that no
required case is missing. They can't check what a service does: each service
runs the vectors that name it against its own implementation.
