# workfort.policy.v1: shared permission model and REST contract

Every WorkFort service has a `permissions.hujson`. Machines read it well, but
people can't. `workfort.policy.v1` is the one model and REST contract that
every service serves, so Scope can show one readable permission editor for all
apps (#workfort-product#227). HuJSON stays the import/export and Git format.

Schema: [`proto/workfort/policy/v1/policy.proto`](../proto/workfort/policy/v1/policy.proto).
JSON samples: [`samples/policy/v1/`](../samples/policy/v1/).

## Model

- **Two layers** (#workfort-product#240):
  1. Shared **bundles** from Hive (wi_1504c7e0), referenced by name.
  2. Each service's own **rules**, which assign bundles (`bundle_assignments`)
     and add app-specific grants (`rules`). Hive's own policy uses the same
     bundles.
- **Grants only add.** There are no deny rules, so a principal's permissions
  are the union of everything granted to it, and `eval` can always name the
  source.
- **Grant** = `{permission, scope?}`. Each service declares its scope keys in
  its capabilities list (Combine: `repo`, `branch`; Flow: `project`; Hive:
  `team` with `team:<id>`, `self` or `*`). A bundle assignment carries a scope
  too. **No scope means everything**, and the editor must say so plainly
  ("all repositories, all branches").
- **Permission names** are `<service>:<resource>:<action>`. `*` is allowed for
  the service and the resource: `*:*:read` is read everywhere,
  `combine:*:read` is every Combine read. Parts never contain `:`.
- **Aliases.** The names services use today stay accepted in their own rules
  and tests for at least one release (no breaking change). Each capability
  lists its aliases explicitly in `Capability.aliases`. Most are two-part
  (`repo:write` → `combine:repo:write`), but Flow `runtime:agents:write` and
  Hive `team:memory:write` already have three parts, so they're looked up,
  never derived. Bundles are cross-service and use canonical names only.
  Validation reports an alias as a warning (`code: "alias"`).
- **Privileged capabilities** (`Capability.privileged`, for example Combine
  `policy:*`, `repo:forge_admin` and `agent-key:manage`, and Hive `policy:admin`
  and `policy:manage`) are valid only unscoped. Only `policy:admin` may put
  them in a bundle (`Bundle.privileged`) or assign such a bundle. API key
  scopes still narrow a bundle (`denied_reason: "api_key_scope"`).
- **Bundle cache.** Services cache Hive's bundles with `version` and `max_age`
  (for example 15 minutes). Past `max_age`, privileged grants from bundles fail
  closed (`denied_reason: "bundles_stale"`), and plain reads keep working.
- **Principals** are open strings: a user or agent name, `group:<name>`,
  `team:<slug>` (a Hive team), `*`, or a service-specific form.
- **Assertion tests** are part of the document (`Policy.tests`): a concrete
  principal on a concrete resource, with `allow` and `deny` permission lists.
  They run on every validate, replace and rollback, and saving is refused if
  any fail.

## REST contract

Every service serves these routes on its own base URL. Bodies are snake_case
ProtoJSON (encode and decode through the `wire` helpers). `int64` revisions are
JSON strings. Reads need the service's policy-read permission; replace and
rollback need policy-admin.

| Route | Request | Response | Notes |
| --- | --- | --- | --- |
| `GET /v1/policy/capabilities` | — | `ListCapabilitiesResponse` | Every permission with a plain-language label and description, plus scope keys. This is what makes the editor readable. |
| `GET /v1/policy` | — | `GetPolicyResponse` | Current revision: structured `policy` plus the `hujson` source (comments kept). |
| `PUT /v1/policy` | `ReplacePolicyRequest` | `ReplacePolicyResponse` | Validates and runs the tests first. `200` + `saved: true` on success. `422` + `saved: false` + `report` when invalid or a test fails. `409` when `base_revision` isn't current. Draft is structured (`draft.policy`) or HuJSON (`draft.hujson`). |
| `POST /v1/policy/validate` | `ValidatePolicyRequest` | `ValidatePolicyResponse` | Same checks, never saves. Always `200` for a well-formed request; read `report.valid`. |
| `POST /v1/policy/eval` | `EvalPolicyRequest` | `EvalPolicyResponse` | With `principal`: may they do X here, and why. Without: who may. Each allowed decision lists every `GrantSource` (rule, bundle and assignment, matched principal, grant as written). `draft` evaluates an unsaved draft. |
| `GET /v1/policy/revisions?before=&limit=` | — | `ListPolicyRevisionsResponse` | Newest first. Page with `next_before`. |
| `GET /v1/policy/revisions/{revision}` | — | `GetPolicyRevisionResponse` | Snapshot at that revision. |
| `POST /v1/policy/rollback` | `RollbackPolicyRequest` | `RollbackPolicyResponse` | Saves an old revision's content as a new revision (`rolled_back_from`), after the same validation and tests. `422` if it no longer validates. |
| `GET /v1/policy/bundles` (Hive only) | — | `ListBundlesResponse` | Shared bundles with `version` and `max_age`. |

Error bodies other than `422` keep each service's existing error format.

### Discovery

A service that serves this contract lists it in its `GET /ui/health`
manifest, and Pylon passes it through to `GET /api/services` (wi_e8a6286d,
#workfort-product#234):

```json
{"name": "combine", "label": "Combine", "route": "/combine", "capabilities": ["workfort.policy.v1"]}
```

That's `workfort.common.v1.ServiceManifest.capabilities` and
`workfort.pylon.v1.ServiceEntry.capabilities`. Scope lists only those
services, without probing. Every per-service adoption item must add this line.

## How each service maps onto it today

Surveyed from each service's `master` on 2026-12-21.

| Service | Policy today | Capabilities (today) | Scope keys | Policy REST today | Revisions / rollback | Tests | Eval with reason |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Combine** | HuJSON `groups` + `combine` rules `{repo, principals, capabilities, branches}`; `super_admin` group | 15 two-part + `*` (`repo:*`, `pr:*`, `issue:*`, `webhook:admin`, `key:manage`, `policy:read/onboard/admin`, `agent-key:manage`, `repo:forge_admin`) | `repo`, `branch` (globs) | `/api/v1/policy`: get, put, revisions, rollback, audit, check, groups/rules CRUD | Yes (sha256, created_by, note) | CLI only, separate file | No (`check` returns allowed only) |
| **Flow** | HuJSON `groups` + `flow` rules `{id, description, project, principals, capabilities}`; `admin` group | 25 + `*`; one already three-part (`runtime:agents:write`) | `project` (`*`, `self`, ID, glob) | `/v1/policy`: get, put, import, revisions, rollback, check, groups/rules CRUD | Yes (sha256, actor, comment) | CLI only, separate file | No |
| **Sharkfin** | HuJSON `groups`, `channels {channel, read, write, manage}`, `public_channels`, `handles`, `wake`, `prompts`, `autocomplete`; separate DB RBAC | None. Actions `read`, `write`, `manage`, `wake_subscribe`, `wake_trigger`, `resolve_prompt` | `channel` (pattern), `handle` | `/api/v1/admin/policy`: get, put, validate (runs tests), import, revisions | Revisions without sha256; no rollback | Yes, on `validate` (not on PUT) | No |
| **Hive** | HuJSON/DB `groups` + `hive` rules `{id, team, principals, capabilities}`; `admin` group; protected groups | 23 + `*`; one already three-part (`team:memory:write`); privileged `*`, `policy:admin`, `policy:manage` | `team` (`*`, `self`, name) | `/v1/policy`: get, evaluate, import, groups/rules CRUD | Revision counter only; no history or rollback | CLI only | Partly (`evaluate` names the rule ID) |
| **Nexus** | HuJSON `groups`, `acls {action, src, methods, paths}`, `nexus {principals, capabilities, limits, vm_scope, job_scope}` | No known list or validation; in use: `vm:launch/exec/delete/privileged`, `build:submit`, `node:admin`, `key:admin`, `drive:create`, `device:attach/use`, `policy:admin/delegate` | VM `owner`/`tags`, job `build_profiles`; plus quota limits | `/v1/admin/policy` (scheduler): get, put (`dry_run`, `expected_revision`), revisions, rollback | Yes (sha256; replicated through raft) | CLI only | No (index known internally, not on REST) |
| **Pylon** | DB grants `{principal_type user/group/mtls, principal, role operator/super_admin}` | None; 3 tiers | None | `/api/admin/policy/grants`, groups/members | No | No | No |
| **Allot** | HuJSON `groups` + `allot` rules `{principals, capabilities}` (hub) | 3 + `*`: `usage:push`, `usage:read`, `readings:push` | None | None (CLI `allot hub policy import/check/show`) | No (single setting) | No | No |
| **Adjutant** | None (agent harness; no authorization policy) | — | — | — | — | — | — |

### Gaps to close in each adoption item

- **All:** serve `GET /v1/policy/capabilities` with labels, descriptions, aliases,
  `privileged` and scope keys (Combine, Flow and Hive can build it from their
  `KnownCapabilities` maps). Add `"capabilities": ["workfort.policy.v1"]` to
  `/ui/health`. Serve the routes at `/v1/policy` (the old paths can stay as
  aliases). Accept `bundle_assignments`, resolving them against Hive's cached
  bundles. Move assertion tests into the document and run them on PUT and
  rollback. Return `GrantSource` from eval.
- **Combine:** rename `check` to `eval` and add sources. `policy:*` and
  `agent-key:manage` are privileged. Map `branches[]` to one grant per branch
  pattern with scope `branch`.
- **Flow:** list `runtime:agents:write` under a canonical name (for example
  `flow:runtime_agents:write`) with the old name as an alias. Add `team:`
  principals (needs Hive teams). `policy:super_admin` is privileged.
- **Sharkfin:** biggest change. Define capabilities for its actions (for example
  `sharkfin:channel:read/write/manage`, `sharkfin:handle:claim`,
  `sharkfin:wake:subscribe/trigger`, `sharkfin:prompt:resolve`) with scope
  keys `channel` and `handle`. Keep `public_channels`, `autocomplete` and
  `hide` as service-specific settings outside the grant model (they aren't
  grants). Decide how the DB RBAC layer relates to the policy. Add sha256 and
  rollback, and run tests on PUT.
- **Hive:** add revision history and rollback. List `team:memory:write` under
  a canonical name with an alias. Serve `GET /v1/policy/bundles`. Its own
  policy uses the same bundles.
- **Nexus:** add a known capability list with validation (today any string is
  accepted). Quota `limits` and method/path `acls` aren't grants: keep them as
  service-specific document keys, shown read-only by the editor until a later
  version models them. Map `vm_scope` and `job_scope` to scope keys
  (`vm_owner`, `vm_tag`, `build_profile`). Rename `expected_revision` to
  `base_revision` (keep the old name as an alias).
- **Pylon:** replace the 3 role tiers with capabilities (for example
  `pylon:fort:operate`, `pylon:policy:admin`), or map each tier to a built-in
  rule. Add revisions.
- **Allot:** add REST routes, revisions and capabilities (`allot:usage:push`,
  `allot:usage:read`, `allot:readings:push`).
- **Adjutant:** nothing until it gets an authorization policy. It doesn't
  advertise the capability.

### Open questions for adoption

- **Super-admin.** The super-admin group and admin capability differ per
  service (Combine `super_admin` + `policy:admin`; Flow `admin` +
  `policy:super_admin`; Hive and Nexus `admin` + `policy:admin`). Eval
  reports it as `kind: "super_admin"`. Aligning the names is left to each
  adoption item.
- **Delegated tiers** (Combine `policy:onboard`, Flow `policy:operate`, Hive
  `policy:manage`, Nexus `policy:delegate`) stay service-specific
  capabilities.
