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
- **Scopes intersect.** For a bundle grant, the assignment's scope and the
  grant's own scope both apply. If both have the same key, the value must match
  both patterns ([`anywhere`](#eval) has no value, so it compares the patterns).
  A restriction is never overwritten or dropped: when either
  scope has a key the checked permission doesn't support (it isn't in
  `Capability.scope_keys`), that grant doesn't apply. So assigning `writer`
  with scope `repo: flow*` gives `combine:repo:write` on `flow*`, and gives
  nothing for `flow:item:write`, which has no `repo` key.
- **Permission names** are `<service>:<resource>:<action>`. `*` is allowed for
  the service and the resource: `*:*:read` is every ordinary read everywhere,
  `combine:*:read` is every ordinary Combine read. It's never allowed for the
  action (`combine:policy:*` is invalid). Parts never contain `:`.
- **Wildcards and privileged permissions.** A wildcard resource never matches a
  privileged permission, so `*:*:read` covers only ordinary reads. A wildcard
  service matches one when the resource and action are exact: `*:policy:admin`
  works, makes its bundle privileged, and is meant to cover services added
  later too. The bare `*` is the only other exception.
- **Explicit-only permissions** (`Capability.explicit_only`, for example
  Combine's `bundle:act-for-user`) are granted only by a service's own rule that
  names them, by canonical name or alias. **No wildcard form grants one:** not
  the bare `*`, not a wildcard resource (`*:*:<action>`), not a wildcard service
  (`*:bundle:act-for-user`). A bundle never grants one either, even if it names
  it. Neither admin tier implies one: admins and super-admins alike need the rule
  (see [Admin and super-admin](#admin-and-super-admin)).
  `explicit_only` implies `privileged`; validation refuses a capability that
  sets it without `privileged` (`explicit_only_not_privileged`). Editors must
  show the flag. An older client that ignores it may wrongly show `*` holders as
  having the permission. That's only a display error, because eval runs on the
  server.
- **Bare `*`** means every permission of the service whose policy it's in,
  privileged ones included and explicit-only ones excluded. It's valid only in a
  service's own `rules`, unscoped, and never in a bundle. It's kept as written: a structured get returns `*`, and
  a structured save stores `*`. A scope whose every value is `*` counts as
  unscoped; any other value, including `self`, is scoped. For existing rules
  that give `*` with a scope, see [Gaps to close](#gaps-to-close-in-each-adoption-item).
- **Aliases.** The names services use today stay accepted in their own rules
  and tests for at least one release (no breaking change). Each capability
  lists its aliases explicitly in `Capability.aliases`. Most are two-part
  (`repo:write` → `combine:repo:write`), but Flow `runtime:agents:write` and
  Hive `team:memory:write` already have three parts, so they're looked up,
  never derived. Bundles are cross-service and use canonical names only.
  Validation reports an alias as a warning (`code: "alias"`).
- **Privileged capabilities** (`Capability.privileged`, for example all of
  Combine's `policy` permissions, `repo:forge_admin` and `agent-key:manage`, and Hive `policy:admin`
  and `policy:manage`): the flag is about safe use, not about who may grant one.
  A wildcard resource and a scoped `*` never give a privileged permission, a
  bundle gives one only unscoped (`Bundle.privileged`), and one from a bundle
  fails closed when the bundles are stale. The same goes for `explicit_only`: no
  `*` gives such a permission, not even to an admin or a super-admin, without a
  rule that names it. **Neither flag ever stops an admin** from giving or taking away a
  permission by name; only super-admin rights are reserved (see
  [Admin and super-admin](#admin-and-super-admin)). API key scopes still narrow a
  bundle (`denied_reason: "api_key_scope"`).
- **Scoped privileged permissions.** A privileged permission may declare
  `scope_keys` (Combine's `repo:forge_admin` has `repo`). They're for rules only:
  - A rule may scope it only by naming it (canonical name or alias, no
    wildcard), and only with keys in its `scope_keys`. A rule with any other key
    is refused (`unknown_scope_key`), never widened.
  - A scope narrows the grant but doesn't make it ordinary: a wildcard
    resource still doesn't match it.
  - Bundles never carry a *scoped* privileged grant. A scope on the grant or on
    the assignment means it doesn't apply, even for a key in `scope_keys`.
    Unscoped privileged grants in bundles work as described above.
  - `privileged_scoped` rejects a scope on a privileged permission that declares
    no scope keys, on a wildcard that matches a privileged permission
    (`*:policy:admin`), on a privileged grant in a bundle, and on the assignment
    of a privileged bundle.
- **Bundle cache.** Services cache Hive's bundles with `version` and `max_age`
  (for example 15 minutes). Past `max_age`, until the next successful fetch,
  privileged grants from bundles fail closed (`denied_reason: "bundles_stale"`)
  and ordinary (non-privileged) ones, writes included, keep working.
  - **Limit:** an ordinary bundle grant that Hive has revoked can last until the
    next successful fetch. The service's own rules can't take it away, because
    grants only add. The emergency path during a Hive outage is outside policy:
    revoke the principal's credential (API key, agent key or certificate) at the
    service.
  - **Cold start:** a service with no cached copy applies no bundle grants and no
    central assignments, only its own rules, until the first successful fetch.
    Keeping the last copy across restarts is optional; a kept copy follows the
    same `max_age` rules.
- **Central assignments.** Hive also assigns bundles to teams, roles and agents
  (`ListBundlesResponse.assignments`). Every service applies them together with
  its own `bundle_assignments`; the two only add. `version` changes when a
  bundle, an assignment or a role's holders change. Hive expands roles itself: a role
  assignment arrives with the holders' names as `principals` and the role named
  in `description`, so consumers never resolve roles. There is no `role:`
  principal on the wire, and one that appears anyway matches nobody. Teams stay
  as `team:<slug>`. Eval names a central assignment as `hive:<id>`.
- **Principals** are open strings: a user or agent name, `group:<name>`,
  `team:<slug>` (a Hive team's effective members), `*`, or a service-specific
  form.
- **Unknown team members.** Some services can't resolve a Hive team. When
  listing who may do something, they return `team:<slug>` unexpanded as the
  decision's `principal` and as `matched_principal`. For a concrete principal,
  such a team grant must **not** authorize it: unless another grant allows it,
  the answer is `allowed: false` with
  `denied_reason: "team_membership_unknown"`. Real permission checks and
  assertion tests follow the same rule.
- **Settings that aren't grants.** `Policy.service_settings` shows the service's
  other document keys (Nexus `limits` and `acls`, Sharkfin `public_channels`,
  `autocomplete` and `hide`). It's read-only in the structured form; an admin
  changes these settings through `draft.hujson`.
- **Assertion tests** are part of the document (`Policy.tests`): a concrete
  principal on a concrete resource, with `allow` and `deny` permission lists.
  They run on every validate, replace and rollback, and saving is refused if
  any fail. An admin may add, change and remove tests.

## REST contract

Every service serves these routes under `<base>`, the contract's own prefix:
`<api root>/policy/shared`.

| Service | `<base>` |
| --- | --- |
| Combine | `/api/v1/policy/shared` |
| Flow, Hive | `/v1/policy/shared` |
| Others | `<api root>/policy/shared`, as advertised |

The prefix is separate because services already serve `/v1/policy` or
`/api/v1/policy` with other bodies. Those routes keep working unchanged. Clients
read `<base>` from the manifest (see [Discovery](#discovery)) and never guess it.

Bodies are snake_case
ProtoJSON (encode and decode through the `wire` helpers). `int64` revisions are
JSON strings. Reads need the service's policy-read permission. Replace and
rollback need the service's admin or super-admin tier; only a change of super-admin
rights needs super-admin (see [Admin and super-admin](#admin-and-super-admin)).

| Route | Request | Response | Notes |
| --- | --- | --- | --- |
| `GET <base>/capabilities` | — | `ListCapabilitiesResponse` | Every permission with a plain-language label and description, plus scope keys. This is what makes the editor readable. `bundles_supported` says whether the service accepts shared bundles; see [Bundle support](#bundle-support). |
| `GET <base>` | — | `GetPolicyResponse` | Current revision: structured `policy` plus the `hujson` source (comments kept). `can_replace` says whether the caller may save; for an admin, see [Delegated replace](#delegated-replace). |
| `PUT <base>` | `ReplacePolicyRequest` | `ReplacePolicyResponse` | Validates and runs the tests first. `200` + `saved: true` on success. `422` + `saved: false` + `report` when invalid or a test fails. `409` when `base_revision` isn't current. `403` when an admin's draft changes super-admin rights; see [Delegated replace](#delegated-replace). Draft is structured (`draft.policy`) or HuJSON (`draft.hujson`); see [Structured replace](#structured-replace). |
| `POST <base>/validate` | `ValidatePolicyRequest` | `ValidatePolicyResponse` | Same checks and `comments_dropped`, never saves. Always `200` for a well-formed request; read `report.valid`. |
| `POST <base>/eval` | `EvalPolicyRequest` | `EvalPolicyResponse` | May this person do X, who may do X, or everything a person can do; see [Eval](#eval). Each allowed decision lists every `GrantSource` (rule, bundle and assignment with its scope, matched principal, grant as written). `draft` evaluates an unsaved draft. `400` when both `principal` and `permission` are empty. `409` when the policy revision or the bundle version changed since the `page_token` was issued. |
| `GET <base>/revisions?before=&limit=` | — | `ListPolicyRevisionsResponse` | Newest first. Page with `next_before`. |
| `GET <base>/revisions/{revision}` | — | `GetPolicyRevisionResponse` | Snapshot at that revision. |
| `POST <base>/rollback` | `RollbackPolicyRequest` | `RollbackPolicyResponse` | Saves an old revision's content as a new revision (`rolled_back_from`), after the same validation and tests. `422` if it no longer validates. `403` when an admin's rollback would change super-admin rights. |
| `GET <base>/bundles` (Hive only) | — | `ListBundlesResponse` | Shared bundles and Hive's central assignments, with `version`, `max_age` and the bundles `revision`. `can_replace` on each bundle and `can_create` on the response say what the caller may do; see [Managing bundles](#managing-bundles). |

Error bodies other than `422` keep each service's existing error format.

### Bundle support

`ListCapabilitiesResponse.bundles_supported` says whether a service accepts
shared bundles, so an editor doesn't have to probe `validate` to find out:

- **`true`:** it accepts `bundle_assignments` in its own policy and applies
  Hive's central bundle assignments when it authorizes.
- **`false`:** it refuses `bundle_assignments` (`unknown_bundle`) and ignores the
  central assignments. `false` is sent, not left out.
- **Absent:** an older service, so unknown. Clients may fall back to probing.

### Managing bundles

Hive only. These routes are outside `<base>`, under `<manage>`:
`<api root>/policy` (`/v1/policy`).

| Route | Request | Response |
| --- | --- | --- |
| `GET <manage>/bundles` | — | `ListBundlesResponse` (only `bundles`, `revision` and `can_create`) |
| `GET <manage>/bundles/{name}` | — | `GetBundleResponse` |
| `POST <manage>/bundles` | `CreateBundleRequest` | `CreateBundleResponse` (`201`) |
| `PUT <manage>/bundles/{name}` | `UpdateBundleRequest` | `UpdateBundleResponse` |
| `DELETE <manage>/bundles/{name}` | — (`If-Match`) | `204` |
| `GET <manage>/assignments` | — | `ListBundleAssignmentsResponse` (roles not expanded) |
| `GET <manage>/assignments/{id}` | — | `GetBundleAssignmentResponse` |
| `POST <manage>/assignments` | `CreateBundleAssignmentRequest` | `CreateBundleAssignmentResponse` (`201`) |
| `PUT <manage>/assignments/{id}` | `UpdateBundleAssignmentRequest` | `UpdateBundleAssignmentResponse` |
| `DELETE <manage>/assignments/{id}` | — (`If-Match`) | `204` |

Bodies are flat: the fields of `Bundle` or `BundleAssignment` next to
`revision` or `base_revision`, never nested. Read-only fields sent back in a
write are ignored, `revision` included.

Both bundle listings tell the caller what it may do, so an editor knows when to
offer Save and Create:

- `Bundle.can_replace`: the caller may save (replace or delete) this bundle. It
  needs `policy:manage` or `policy:admin`, and `policy:admin` for a bundle that
  gives super-admin rights in any service, such as one with `*:policy:admin`.
  Assigning such a bundle, or changing its assignments, needs `policy:admin` too.
- `ListBundlesResponse.can_create`: the caller may create bundles. Same check,
  without the part on super-admin rights.

Hive works them out for each request with the check its writes use, API key
scopes included, and still checks every write. ProtoJSON leaves them out when
false. They are per caller and `version` doesn't cover them, so never share a
cached copy of them between callers.

### Revisions and conflicts

`base_revision` means the same in every write of this contract: policy replace
and rollback, bundle and assignment writes, and bundle rollback.

- **Set and current:** the write is saved as a new revision.
- **Set and stale:** `409 Conflict`, and nothing is saved. Read again, merge the
  change and retry with the new revision.
- **Absent:** no check. The write overwrites whatever is there, so an editor
  should always send it.

The policy and the bundles each have their own revision. For bundles:

- One revision covers all bundles and central assignments, so a change to any of
  them makes every older `base_revision` stale.
- List and get return it as `revision` and as `ETag: "42"`. Single-item gets and
  every write send it in `ETag` and `X-Bundles-Revision`; after a write it is the
  new revision.
- `If-Match: "42"` means the same as `base_revision: "42"`, and is the only way
  to send it on a `DELETE`. `If-Match: *` means no check. A malformed `If-Match`
  is `400`. If both are sent and differ, the request is refused with a client
  error other than `409`.
- The `409` carries the current revision in `ETag`, `X-Bundles-Revision` and the
  error detail.
- `revision` is for saving and `version` is for caching: only `version` changes
  when a role's holders change.

For `PUT <base>` and `POST <base>/rollback`, the headers are optional. When a
`409` has no `ETag`, get the current revision from `GET <base>`.

### Validation issue codes

`ValidationIssue.code` is open; clients show `message` for a code they don't
know. The codes of this contract are `unknown_permission`, `unknown_scope_key`,
`privileged_scoped`, `explicit_only_not_privileged`,
`privileged_bundle_not_admin`, `unknown_bundle`, `unknown_group`,
`empty_principals`, `invalid_pattern`, `policy_admin_required` (from validate,
see [Delegated replace](#delegated-replace)) and `alias` (a warning).
`explicit_only_not_privileged` is about the service's own capabilities list, so
its `path` points there (`capabilities[3].explicit_only`).
`privileged_bundle_not_admin` and `policy_admin_required` are only about
super-admin rights, never about other privileged permissions.

### Admin and super-admin

Every service with a policy has two admin tiers, with one difference (#infrastructure#12245):

> **The only thing a super-admin can do that an admin can't is grant or revoke
> super-admin rights.**

Everything else is open to an admin: every other capability, policy section and
policy operation, and every admin endpoint of the service. No service keeps its
own list of capabilities or settings that only a super-admin may touch.

**At runtime the tiers give capabilities by themselves** (#adjutant#2865). No rule has
to name them:

- **Admin:** holding a service's global admin tier authorizes every capability of that
  service, `privileged` ones included, except super-admin rights and `explicit_only`
  ones.
- **Super-admin:** holding global super-admin authorizes every capability that isn't
  `explicit_only`, super-admin rights included.
- **Upgrades need no policy edit.** A capability that a new version adds is covered from
  its first start. For example, Flow's `policy:operate` gives `settings:read` and
  `settings:write`.
- **Only the global tier counts.** An admin or super-admin capability that is limited,
  such as to a project or an instance, isn't the tier and implies no other capability.
- **`explicit_only` is the same for both tiers.** Neither an admin nor a super-admin has
  such a capability without a rule that names it. Either may write that rule. The flag is
  strictly for trust between services, peers and delegates: machine-to-machine
  delegation, worker leases, ceremony delivery, peer intake or acting for a user
  (`bundle:act-for-user`). Never set it on an ordinary admin feature, such as runtime
  settings.
- **Other checks still apply to both tiers.** A handler still checks the caller's
  identity, the target and the scope of the credential. An admin tier never makes its
  holder a service or a peer, and never widens a narrower API key or worker credential.

**Changing super-admin rights** means any of these:

- adding, changing or removing a rule, a grant or a bundle assignment that gives
  super-admin rights, by name, by wildcard, by the bare `*` or through a bundle;
- adding, changing or removing a group that has them, its members included;
- changing a bundle that gives them;
- adding, changing or removing a super-admin, or creating or revoking a credential
  (such as an API key) for one, or one whose scopes or groups give super-admin
  rights.

| Service | Admin | Super-admin |
| --- | --- | --- |
| Combine | `policy:admin` | the `super_admin` group |
| Flow | `policy:operate` | `policy:super_admin` |
| Hive | `policy:manage` | `policy:admin` |
| Nexus | `policy:delegate` | `policy:admin` |
| Sharkfin | `sharkfin:policy:delegate` | `sharkfin:policy:admin` |
| Allot | `allot:policy:operate` | `allot:policy:admin` |
| Pylon | role `operator` | role `super_admin` |

Where super-admin is a capability, a bare `*` that covers it gives super-admin
rights too. Combine's `policy:onboard` is a narrower role for onboarding, not its
admin tier.

### Delegated replace

An admin who isn't a super-admin (a delegated admin) sends the same
`ReplacePolicyRequest`, with `base_revision`. The server compares the draft with the
policy stored at that moment. If the difference changes super-admin rights, the server
**refuses the whole save** with `403` and stores nothing. It never saves only the
allowed part. It saves any other valid draft.

So a delegated admin may:

- **Give and take away every other capability,** also a `privileged` or
  `explicit_only` one, with any scope that is valid for it, and to anyone, themselves
  and other admins included.
- **Change every other group, rule and bundle assignment,** also those that apply to
  admins.
- **Add, change and remove assertion tests.** The tests of the draft still have to
  pass.
- **Change `service_settings` and the other top-level sections** (Sharkfin's
  `public_channels`, Nexus's `limits` and `acls`), through `draft.hujson`.
- **Roll back** to any revision that leaves super-admin rights as they are now.
  Otherwise the rollback is `403`.
- **Create and revoke credentials** for everyone who isn't a super-admin, as long as
  the credential doesn't give super-admin rights.

Also:

- **Rights count, not only text.** The server compares who has super-admin rights
  before and after the change, so a new member of a group that has them counts, even
  if no rule changed.
- **Every way in runs the same check:** this contract, older policy routes, imports,
  MCP tools and the CLI. Use one shared function, so they can't drift apart.
- **`POST <base>/validate` runs it too.** For a delegated admin, a draft that changes
  super-admin rights gets `valid: false` and an issue with the code
  `policy_admin_required`, so the editor can say so before saving.
- **`can_replace` is `true` for a delegated admin.** It doesn't promise that every
  draft is accepted.

Routes for a single group or rule aren't needed. A CLI command for one reads the
policy, changes it, saves with `base_revision`, and starts again after a `409`.

### Structured replace

A replace with `draft.policy` changes only `groups`, `bundle_assignments`,
`rules` and `tests`.

- **Other keys are kept.** The service keeps every key the structured form
  doesn't model: the ones in `service_settings`, sibling services' keys, and any
  key it doesn't recognize. `service_settings` in a structured draft is ignored,
  whether changed or missing. It changes only through `draft.hujson`, or a
  rollback to a revision that had other values.
- **Comments are kept where they can be matched.** Comments attached to a group
  or rule (directly above it, on its line or inside it) stay when the draft has a
  group with the same `name` or a rule with the same non-empty `id`. Kept keys
  keep their comments too. All other comments are dropped, including those on
  rules without an `id`.
- **The editor can warn first.** `ValidationReport.comments_dropped` counts the
  comments that saving would drop. Both validate and replace return it. It's
  always 0 for `draft.hujson`, and it doesn't make a draft invalid.

### Eval

The fields that are set pick the question. Every decision names its `permission`
in canonical form.

| `principal` | `permission` | Answer |
| --- | --- | --- |
| set | set | One decision: may they do X here, and why. |
| empty | set | Who may do X here: one page of the principals that are allowed. |
| set | empty | Everything they can do here: one decision for every permission in the service's capabilities, denied ones included. |
| empty | empty | `400`. |

- **Paging "who may do X".** `limit` sets the page size (the service picks a
  default and a maximum), and `principal_query` keeps only principals whose name
  contains the text, ignoring case. The order is stable, by principal name.
  `total` counts every match of the query, not just the page, and
  `next_page_token` is unset on the last page. Teams the service can't resolve
  are listed as `team:<slug>`.
- **A page token belongs to one policy revision, one bundle version
  (`ListBundlesResponse.version`) and one query.** Send the other fields
  unchanged with it. If the revision or the bundle version has changed since, the
  service answers `409` and the client restarts the list.
- **"Here" is `resource`.** A grant scoped by a key that `resource` lacks, in its
  own scope or its bundle assignment's, does not match. So a scoped grant never
  looks global.
- **"Anywhere" is `anywhere: true`.** `resource` must then be empty (otherwise
  `400`), `allowed` means "allowed on at least one resource", and `sources` lists
  every grant that counts, with its scope. It works with each question above.
- **`anywhere` with two patterns on the same key.** When a grant's own scope and
  its assignment's scope both name a key, the grant counts only when one pattern
  matches everything the other does. That is so in three cases; otherwise it
  doesn't count:
  - the two are equal;
  - one of them is `*`;
  - one is a literal value and the other matches it, as `flow*` matches
    `flow-api`. A literal value has nothing special in the service's own pattern
    syntax: where `{a,b}` is a pattern, `{flow,hive}` is not a literal. `self`
    isn't one either: it stands for the caller's own resource, so `s*` doesn't
    match it here. The match uses the same rules the service enforces with.

  **Limit:** `anywhere` can sometimes say "not allowed", or leave a principal
  out of "who may do X", when a value matching both patterns exists. For
  example, `flow*` and `*-api` both match `flow-api`, but the grant doesn't
  count. It never says "allowed" wrongly. To be sure, ask about the specific
  `resource`.
- **Explicit-only permissions.** "Who may do X" lists only principals of rules
  that name the permission. Every `GrantSource` for it is such a rule
  (`kind: "rule"`), never a wildcard rule, a bundle, an admin tier or the
  super-admin group. A person who holds only `*` or an admin tier gets
  `allowed: false` for it.
- **Show both scopes.** For a bundle grant, `GrantSource.grant.scope` is the
  grant's own scope and `GrantSource.assignment_scope` is the assignment's. Both
  apply, so the editor needs both to show the full restriction.

### Discovery

A service that serves this contract lists it in its `GET /ui/health`
manifest, and Pylon passes it through to `GET /api/services` (wi_e8a6286d,
#workfort-product#234):

```json
{"name": "combine", "label": "Combine", "route": "/combine", "capabilities": ["workfort.policy.v1"], "capability_base_paths": {"workfort.policy.v1": "/api/v1/policy/shared"}}
```

`capabilities` and `capability_base_paths` are fields of both
`workfort.common.v1.ServiceManifest` and `workfort.pylon.v1.ServiceEntry`. The
base path is relative to the service's base URL and is required for
`workfort.policy.v1`. Scope lists only those services, without probing. Every
per-service adoption item must add both fields.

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

- **All:** serve `GET <base>/capabilities` with labels, descriptions, aliases,
  `privileged`, `explicit_only`, scope keys and `bundles_supported` (Combine, Flow and Hive can build it from their
  `KnownCapabilities` maps). Add `capabilities` and
  `capability_base_paths` to `/ui/health`. Serve the routes under
  `<api root>/policy/shared`, next to the existing policy routes. Accept
  `bundle_assignments`, resolving them against Hive's cached bundles, and apply
  Hive's central assignments. Keep unmodeled keys on a structured replace. Move assertion tests into the document and run them on PUT and
  rollback. Return `GrantSource` from eval.
- **All, existing rules with a scoped `*`:** the bare `*` is valid only unscoped.
  Map a rule that gives `*` with a scope (one repository, project or team) to one
  grant per ordinary permission of the service, each with the same scope, and
  never to a privileged one. Such a rule therefore gives no privileged
  permission after adoption. A scope whose every value is `*` (`repo: "*"`,
  `project: "*"`, `team: "*"`) matches every resource and counts as unscoped,
  so its `*` keeps the privileged permissions (never the explicit-only ones).
  Any other value, including `self`, is scoped.
- **Combine:** build `eval` on the existing `check` and add sources. All
  `policy` permissions and `agent-key:manage` are privileged. So are
  `repo:forge_admin` (scope key `repo`), `bundle:read` and `bundle:promote`
  (scope key `bundle`), and `bundle:act-for-user` and `bundle:upload-for-owner`,
  which are also explicit-only. Map `branches[]` to one grant per branch
  pattern with scope `branch`.
- **Flow:** list `runtime:agents:write` under a canonical name (for example
  `flow:runtime_agents:write`) with the old name as an alias. Add `team:`
  principals (needs Hive teams). `policy:super_admin` is privileged.
- **Sharkfin:** biggest change. Define capabilities for its actions (for example
  `sharkfin:channel:read/write/manage`, `sharkfin:handle:claim`,
  `sharkfin:wake:subscribe/trigger`, `sharkfin:prompt:resolve`) with scope
  keys `channel` and `handle`. Keep `public_channels`, `autocomplete` and
  `hide` outside the grant model, in `service_settings` (they aren't
  grants). Decide how the DB RBAC layer relates to the policy. Add sha256 and
  rollback, and run tests on PUT.
- **Hive:** add revision history and rollback. List `team:memory:write` under
  a canonical name with an alias. Serve `GET <base>/bundles` with central
  assignments, roles expanded. Its own
  policy uses the same bundles.
- **Nexus:** add a known capability list with validation (today any string is
  accepted). Quota `limits` and method/path `acls` aren't grants: return them in
  `service_settings`, shown read-only by the editor until a later version models
  them. Map `vm_scope` and `job_scope` to scope keys
  (`vm_owner`, `vm_tag`, `build_profile`). The contract's
  `base_revision` is today's `expected_revision`.
- **Pylon:** replace the 3 role tiers with capabilities (for example
  `pylon:fort:operate`, `pylon:policy:admin`), or map each tier to a built-in
  rule. Add revisions.
- **Allot:** add REST routes, revisions and capabilities (`allot:usage:push`,
  `allot:usage:read`, `allot:readings:push`).
- **Adjutant:** nothing until it gets an authorization policy. It doesn't
  advertise the capability.

### Open questions for adoption

- **Names of the tiers.** What gives admin and super-admin differs per service;
  see the table in [Admin and super-admin](#admin-and-super-admin). Eval reports a
  super-admin group as `kind: "super_admin"`. Aligning the names is left to each
  adoption item. What each tier may do is the same everywhere.
