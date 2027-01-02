# JSON samples

JSON generated from the Proto types with the Go `wire` helpers, for readers
that have no generated bindings (Scope's Android parser tests,
#workfort#1996). Each file is one message as compact snake_case ProtoJSON.

| File | Type |
| --- | --- |
| `common/v1/notification.json` | `workfort.common.v1.Notification` (all fields) |
| `common/v1/notification_minimal.json` | `workfort.common.v1.Notification` (no sound, metadata or channel details) |
| `common/v1/notification_critical.json` | `workfort.common.v1.Notification` (`critical` urgency and sound) |
| `common/v1/notification_dismissed.json` | `workfort.common.v1.NotificationDismissed` |
| `common/v1/resolve_refs_response.json` | `workfort.common.v1.ResolveRefsResponse` (`POST /v1/refs`) |
| `common/v1/resolve_refs_response_empty.json` | `workfort.common.v1.ResolveRefsResponse` with no refs |
| `common/v1/slash_command_manifest.json` | `workfort.common.v1.SlashCommandManifest` (`GET <commands_path>`: Nexus's two commands) |
| `common/v1/slash_command_manifest_all_fields.json` | `workfort.common.v1.SlashCommandManifest` (every field and both kinds of action) |
| `common/v1/slash_command_answer.json` | `workfort.common.v1.SlashCommandAnswer` (Nexus `GET /v1/commands/cluster`) |
| `common/v1/slash_command_answer_empty.json` | `workfort.common.v1.SlashCommandAnswer` (empty body, not shareable: both keys stay) |
| `common/v1/slash_command_answer_summary.json` | `workfort.common.v1.SlashCommandAnswer` with a `summary` (a meter without `state` and `target_hint`, and one at `0`, which stays) |
| `common/v1/slash_command_answer_summary_state.json` | `workfort.common.v1.SlashCommandAnswer` with a `summary` (a meter with `state` and `target_hint`, and one without) |
| `common/v1/slash_command_completions.json` | `workfort.common.v1.SlashCommandCompletionsResponse` (`GET <completions_endpoint>?q=<query>&limit=<n>`: the exact match first) |
| `common/v1/theme_payload.json` | `workfort.common.v1.ThemePayload` (`GET /api/theme`, `GET` and `PUT /api/admin/theme`) |
| `policy/v1/capabilities.json` | `workfort.policy.v1.ListCapabilitiesResponse` (`GET <base>/capabilities`) |
| `policy/v1/capabilities_bundles_unsupported.json` | `workfort.policy.v1.ListCapabilitiesResponse` with `bundles_supported: false`: the service refuses shared bundles |
| `policy/v1/get_policy_response.json` | `workfort.policy.v1.GetPolicyResponse` (`GET <base>`) |
| `policy/v1/replace_policy_request.json` | `workfort.policy.v1.ReplacePolicyRequest` (`PUT <base>`, structured draft) |
| `policy/v1/replace_policy_response_rejected.json` | `workfort.policy.v1.ReplacePolicyResponse` (`422`: an issue and a failed test) |
| `policy/v1/eval_request.json` | `workfort.policy.v1.EvalPolicyRequest` (`POST <base>/eval`) |
| `policy/v1/eval_response.json` | `workfort.policy.v1.EvalPolicyResponse` (allowed by a rule and a bundle) |
| `policy/v1/eval_response_denied.json` | `workfort.policy.v1.EvalPolicyResponse` (denied) |
| `policy/v1/get_policy_response_bare_wildcard.json` | `workfort.policy.v1.GetPolicyResponse` with a rule that grants the bare `*` |
| `policy/v1/eval_request_who_may_page.json` | `workfort.policy.v1.EvalPolicyRequest` without a principal: page 2 of a filtered list |
| `policy/v1/eval_response_who_may_page.json` | `workfort.policy.v1.EvalPolicyResponse`: one page, with `next_page_token` and `total` |
| `policy/v1/eval_request_person.json` | `workfort.policy.v1.EvalPolicyRequest` without a permission: everything one person can do on a resource |
| `policy/v1/eval_response_person.json` | `workfort.policy.v1.EvalPolicyResponse`: one decision per capability, denied ones included |
| `policy/v1/eval_request_anywhere.json` | `workfort.policy.v1.EvalPolicyRequest` with `anywhere` |
| `policy/v1/eval_response_anywhere.json` | `workfort.policy.v1.EvalPolicyResponse`: a scoped grant and a bundle grant with `assignment_scope` |
| `policy/v1/list_policy_revisions_response.json` | `workfort.policy.v1.ListPolicyRevisionsResponse` (`GET <base>/revisions`) |
| `policy/v1/rollback_policy_request.json` | `workfort.policy.v1.RollbackPolicyRequest` (`POST <base>/rollback`) |
| `policy/v1/list_bundles_response.json` | `workfort.policy.v1.ListBundlesResponse` (Hive `GET <base>/bundles`: bundles and central assignments) |
| `policy/v1/list_bundles_response_editor.json` | `workfort.policy.v1.ListBundlesResponse` (Hive `GET <manage>/bundles` for a caller with `policy:manage`: `can_create`, and `can_replace` on every bundle but the privileged one) |
| `policy/v1/get_bundle_response.json` | `workfort.policy.v1.GetBundleResponse` (Hive `GET <manage>/bundles/{name}`, with the bundles `revision`) |
| `policy/v1/update_bundle_request.json` | `workfort.policy.v1.UpdateBundleRequest` (`PUT <manage>/bundles/{name}` with `base_revision`) |
| `policy/v1/list_bundle_assignments_response.json` | `workfort.policy.v1.ListBundleAssignmentsResponse` (`GET <manage>/assignments`: a role not expanded) |
| `policy/v1/create_bundle_assignment_request.json` | `workfort.policy.v1.CreateBundleAssignmentRequest` (`POST <manage>/assignments` with `base_revision`) |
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
| `combine/v1/web_bundle_error_job_conflict.json` | `workfort.combine.v1.WebBundleError` (`409`, with the job's existing receipt) |
| `combine/v1/web_bundle_error_test_channel.json` | `workfort.combine.v1.WebBundleError` (`409`, a test channel can't be `signed_in`) |
| `combine/v1/get_web_bundle_visibility_request.json` | `workfort.combine.v1.GetWebBundleVisibilityRequest` |
| `combine/v1/get_web_bundle_visibility_response.json` | `workfort.combine.v1.GetWebBundleVisibilityResponse` (release channel, `signed_in`, caller may change it) |
| `combine/v1/get_web_bundle_visibility_response_default.json` | `workfort.combine.v1.GetWebBundleVisibilityResponse` (never set: test channel, `team`, no last change) |
| `combine/v1/set_web_bundle_visibility_request.json` | `workfort.combine.v1.SetWebBundleVisibilityRequest` (no `kind`: the channel keeps its kind) |
| `combine/v1/set_web_bundle_visibility_request_kind.json` | `workfort.combine.v1.SetWebBundleVisibilityRequest` (makes `beta` a test channel) |
| `combine/v1/set_web_bundle_visibility_response.json` | `workfort.combine.v1.SetWebBundleVisibilityResponse` |
| `combine/v1/list_promoted_web_bundles_request.json` | `workfort.combine.v1.ListPromotedWebBundlesRequest` |
| `combine/v1/list_promoted_web_bundles_request_all_projects.json` | `workfort.combine.v1.ListPromotedWebBundlesRequest` (every project, two teams) |
| `combine/v1/list_promoted_web_bundles_response.json` | `workfort.combine.v1.ListPromotedWebBundlesResponse` (with visibility, project name and owning team) |
| `combine/v1/list_web_bundle_builds_response.json` | `workfort.combine.v1.ListWebBundleBuildsResponse` (two commits, one digest) |
| `combine/v1/list_settings_response.json` | `workfort.combine.v1.ListSettingsResponse` (every value type, and an unusable value with its error) |
| `combine/v1/setting_empty_value.json` | `workfort.combine.v1.Setting` (empty value and default: both keys stay) |
| `combine/v1/update_setting_request.json` | `workfort.combine.v1.UpdateSettingRequest` (`PUT /api/v1/settings/{key}`) |
| `combine/v1/update_setting_request_clear.json` | `workfort.combine.v1.UpdateSettingRequest` (empty value: clears a list) |
| `combine/v1/setting_change.json` | `workfort.combine.v1.SettingChange` |
| `combine/v1/list_setting_changes_response.json` | `workfort.combine.v1.ListSettingChangesResponse` (a change by a person, and a startup import) |
| `combine/v1/setting_error_invalid.json` | `workfort.combine.v1.ApiError` (`400`, `invalid_setting`) |
| `combine/v1/import_repo_response.json` | `workfort.combine.v1.ImportRepoResponse` (`POST /api/v1/repos/import`: a private repository and its first sync) |
| `combine/v1/update_repo_upstream_request.json` | `workfort.combine.v1.UpdateRepoUpstreamRequest` (`PATCH /api/v1/repos/{repo}/upstream`: replaces the branches, empties the tags) |
| `combine/v1/patch_upstream_pull_request_request.json` | `workfort.combine.v1.PatchUpstreamPullRequestRequest` (`PATCH /api/v1/repos/{repo}/upstream/prs/{number}`: changes the base, clears the body, keeps the title) |
| `combine/v1/compare_refs_response.json` | `workfort.combine.v1.CompareRefsResponse` (`GET /api/v1/repos/{repo}/compare`: a renamed file and a truncated one) |
| `combine/v1/list_repo_paths_response.json` | `workfort.combine.v1.ListRepoPathsResponse` (`GET /api/v1/repos/{repo}/paths`: more paths match than the limit) |
| `combine/v1/list_repo_paths_response_empty.json` | `workfort.combine.v1.ListRepoPathsResponse` (no path matches: `paths` and `truncated` are left out) |
| `combine/v1/search_revision_response.json` | `workfort.combine.v1.SearchRevisionResponse` (`GET /api/v1/repos/{repo}/revisions/{commit_sha}/search`: a page with more after it, and a path that isn't valid UTF-8) |
| `combine/v1/search_revision_response_empty.json` | `workfort.combine.v1.SearchRevisionResponse` (everything was searched and nothing matches) |
| `combine/v1/search_revision_response_truncated.json` | `workfort.combine.v1.SearchRevisionResponse` (nothing found before a limit on work: there can be matches) |
| `combine/v1/list_pull_requests_response.json` | `workfort.combine.v1.ListPullRequestsResponse` (the wrapper for `GET /api/v1/pulls`: one open pull request with its review and CI state) |
| `combine/v1/submit_pull_request_review_request.json` | `workfort.combine.v1.SubmitPullRequestReviewRequest` (`POST /api/v1/repos/{repo}/pulls/{number}/reviews`: with a line comment) |
| `combine/v1/dispatch_ci_workflow_request.json` | `workfort.combine.v1.DispatchCiWorkflowRequest` (`POST /api/v1/repos/{repo}/ci/workflows/{workflow}/dispatch`: a text and a boolean input) |
| `combine/v1/set_forge_desired_request.json` | `workfort.combine.v1.SetForgeDesiredRequest` (`PUT /api/v1/repos/{repo}/forge/desired`: empty values that are managed, and one rule) |
| `combine/v1/forge_diff.json` | `workfort.combine.v1.ForgeDiff` (`GET /api/v1/repos/{repo}/forge/diff`: a match and a difference) |
| `combine/v1/repo_webhook.json` | `workfort.combine.v1.RepoWebhook` (`GET /api/v1/repos/{repo}/webhooks/{id}`) |
| `combine/v1/clean_up_web_bundles_response.json` | `workfort.combine.v1.CleanUpWebBundlesResponse` (`GET /api/v1/bundles/cleanup`: a dry run) |
| `combine/v1/list_upstream_issues_response.json` | `workfort.combine.v1.ListUpstreamIssuesResponse` (`GET /api/v1/repos/{repo}/upstream/issues`: more pages follow) |
| `combine/v1/upstream_issue.json` | `workfort.combine.v1.UpstreamIssue` (`GET /api/v1/repos/{repo}/upstream/issues/{number}`: closed, with a comment) |
| `combine/v1/upstream_issue_comment.json` | `workfort.combine.v1.UpstreamIssueComment` (`POST /api/v1/repos/{repo}/upstream/issues/{number}/comments`, `201`) |
| `combine/v1/comment_upstream_issue_request.json` | `workfort.combine.v1.CommentUpstreamIssueRequest` (`POST /api/v1/repos/{repo}/upstream/issues/{number}/comments`) |
| `combine/v1/close_upstream_issue_request.json` | `workfort.combine.v1.CloseUpstreamIssueRequest` (`POST /api/v1/repos/{repo}/upstream/issues/{number}/close`) |
| `combine/v1/reopen_upstream_issue_request.json` | `workfort.combine.v1.ReopenUpstreamIssueRequest` (`POST /api/v1/repos/{repo}/upstream/issues/{number}/reopen`) |
| `combine/v1/combine_policy.json` | `workfort.combine.v1.CombinePolicy` (`GET /api/v1/policy`: both forms of a rule, an empty group, a bundle assignment and a test) |
| `combine/v1/list_combine_policy_rules_response.json` | `workfort.combine.v1.ListCombinePolicyRulesResponse` (`GET /api/v1/policy/rules`: index `0` stays) |
| `combine/v1/check_combine_policy_response_denied.json` | `workfort.combine.v1.CheckCombinePolicyResponse` (`POST /api/v1/policy/check`: denied, asked by an admin) |
| `combine/v1/combine_policy_team_sync.json` | `workfort.combine.v1.CombinePolicyTeamSync` (`GET /api/v1/policy/teams`: just synced) |
| `combine/v1/create_combine_api_key_response.json` | `workfort.combine.v1.CreateCombineApiKeyResponse` (`POST /api/v1/api-keys`: the key is a placeholder) |
| `combine/v1/create_user_token_request.json` | `workfort.combine.v1.CreateUserTokenRequest` (`POST /api/v1/user/tokens`) |
| `combine/v1/list_user_tokens_response.json` | `workfort.combine.v1.ListUserTokensResponse` (the wrapper for `GET /api/v1/user/tokens`: a limited token and a revoked one) |
| `combine/v1/current_user.json` | `workfort.combine.v1.CurrentUser` (`GET /api/v1/user`: a person who may manage the policy) |
| `combine/v1/upstream_network_settings.json` | `workfort.combine.v1.UpstreamNetworkSettings` (`GET /api/v1/network`: a proxy whose credentials are left out) |
| `combine/v1/combine_health.json` | `workfort.combine.v1.CombineHealth` (`GET /v1/health`: degraded) |
| `arcade/v1/list_save_slots_request.json` | `workfort.arcade.v1.ListSaveSlotsRequest` |
| `arcade/v1/list_save_slots_response.json` | `workfort.arcade.v1.ListSaveSlotsResponse` (own, forked, shared and empty slots) |
| `arcade/v1/list_save_snapshots_response.json` | `workfort.arcade.v1.ListSaveSnapshotsResponse` (a conflict and normal history) |
| `arcade/v1/fork_save_snapshot_request.json` | `workfort.arcade.v1.ForkSaveSnapshotRequest` |
| `arcade/v1/fork_save_snapshot_response.json` | `workfort.arcade.v1.ForkSaveSnapshotResponse` |
| `arcade/v1/share_save_snapshot_request.json` | `workfort.arcade.v1.ShareSaveSnapshotRequest` |
| `arcade/v1/list_save_invitations_response.json` | `workfort.arcade.v1.ListSaveInvitationsResponse` (`received`) |
| `arcade/v1/accept_save_invitation_request.json` | `workfort.arcade.v1.AcceptSaveInvitationRequest` |
| `arcade/v1/accept_save_invitation_response.json` | `workfort.arcade.v1.AcceptSaveInvitationResponse` |
| `arcade/v1/decline_save_invitation_response.json` | `workfort.arcade.v1.DeclineSaveInvitationResponse` |
| `arcade/v1/load_save_request.json` | `workfort.arcade.v1.LoadSaveRequest` |
| `arcade/v1/load_save_response.json` | `workfort.arcade.v1.LoadSaveResponse` |
| `arcade/v1/load_save_response_empty.json` | `workfort.arcade.v1.LoadSaveResponse` (empty slot) |
| `arcade/v1/begin_save_request.json` | `workfort.arcade.v1.BeginSaveRequest` |
| `arcade/v1/begin_save_request_first.json` | `workfort.arcade.v1.BeginSaveRequest` (empty slot: revision 0 is sent) |
| `arcade/v1/begin_save_response.json` | `workfort.arcade.v1.BeginSaveResponse` |
| `arcade/v1/complete_save_response.json` | `workfort.arcade.v1.CompleteSaveResponse` |
| `arcade/v1/save_error_not_found.json` | `workfort.arcade.v1.SaveError` (`404`) |
| `arcade/v1/save_error_stale_revision.json` | `workfort.arcade.v1.SaveError` (`409`: kept as a conflict) |
| `arcade/v1/save_error_wrong_game.json` | `workfort.arcade.v1.SaveError` (`422`) |
| `arcade/v1/save_error_too_large.json` | `workfort.arcade.v1.SaveError` (`413`) |
| `arcade/v1/save_error_too_many_requests.json` | `workfort.arcade.v1.SaveError` (`429`) |
| `combine/v1/app_state/list_app_state_slots_request.json` | `workfort.combine.v1.ListAppStateSlotsRequest` |
| `combine/v1/app_state/list_app_state_slots_response.json` | `workfort.combine.v1.ListAppStateSlotsResponse` (own, forked, shared and empty slots) |
| `combine/v1/app_state/list_app_state_snapshots_response.json` | `workfort.combine.v1.ListAppStateSnapshotsResponse` (a conflict and normal history) |
| `combine/v1/app_state/fork_app_state_snapshot_request.json` | `workfort.combine.v1.ForkAppStateSnapshotRequest` |
| `combine/v1/app_state/fork_app_state_snapshot_response.json` | `workfort.combine.v1.ForkAppStateSnapshotResponse` |
| `combine/v1/app_state/share_app_state_snapshot_request.json` | `workfort.combine.v1.ShareAppStateSnapshotRequest` |
| `combine/v1/app_state/list_app_state_invitations_response.json` | `workfort.combine.v1.ListAppStateInvitationsResponse` (`received`) |
| `combine/v1/app_state/accept_app_state_invitation_request.json` | `workfort.combine.v1.AcceptAppStateInvitationRequest` |
| `combine/v1/app_state/accept_app_state_invitation_response.json` | `workfort.combine.v1.AcceptAppStateInvitationResponse` |
| `combine/v1/app_state/decline_app_state_invitation_response.json` | `workfort.combine.v1.DeclineAppStateInvitationResponse` |
| `combine/v1/app_state/load_app_state_request.json` | `workfort.combine.v1.LoadAppStateRequest` |
| `combine/v1/app_state/load_app_state_response.json` | `workfort.combine.v1.LoadAppStateResponse` |
| `combine/v1/app_state/load_app_state_response_empty.json` | `workfort.combine.v1.LoadAppStateResponse` (empty slot) |
| `combine/v1/app_state/begin_app_state_write_request.json` | `workfort.combine.v1.BeginAppStateWriteRequest` |
| `combine/v1/app_state/begin_app_state_write_request_first.json` | `workfort.combine.v1.BeginAppStateWriteRequest` (empty slot: revision 0 is sent) |
| `combine/v1/app_state/begin_app_state_write_response.json` | `workfort.combine.v1.BeginAppStateWriteResponse` |
| `combine/v1/app_state/complete_app_state_write_response.json` | `workfort.combine.v1.CompleteAppStateWriteResponse` |
| `combine/v1/app_state/app_state_error_not_found.json` | `workfort.combine.v1.AppStateError` (`404`) |
| `combine/v1/app_state/app_state_error_stale_revision.json` | `workfort.combine.v1.AppStateError` (`409`: kept as a conflict) |
| `combine/v1/app_state/app_state_error_wrong_app.json` | `workfort.combine.v1.AppStateError` (`422`) |
| `combine/v1/app_state/app_state_error_too_large.json` | `workfort.combine.v1.AppStateError` (`413`) |
| `combine/v1/app_state/app_state_error_too_many_requests.json` | `workfort.combine.v1.AppStateError` (`429`) |
| `flow/v1/work_item_gate.json` | `workfort.flow.v1.WorkItemGate` (deprecated, `GET /v1/items/{id}/gate`) |
| `flow/v1/work_item_gate_no_target.json` | `workfort.flow.v1.WorkItemGate` (deprecated; nothing allowed, no target) |
| `flow/v1/item_gate_web_bundle.json` | `workfort.flow.v1.ItemGate` (`GET /v1/items/{id}/gate`: a web bundle release subject) |
| `flow/v1/item_gate_container_image.json` | `workfort.flow.v1.ItemGate` (a container image deploy subject: the subject is generic) |
| `flow/v1/item_gate_no_subject.json` | `workfort.flow.v1.ItemGate` (nothing allowed, no subject) |
| `flow/v1/search_work_items_request_subject.json` | `workfort.flow.v1.SearchWorkItemsRequest` (query of `GET /v1/items`: two `subject_action`, the second value contains a colon) |
| `flow/v1/search_work_items_response_subject.json` | `workfort.flow.v1.SearchWorkItemsResponse` (`GET /v1/items?include=subject`: a row with `subject`) |
| `flow/v1/search_work_items_response_tags.json` | `workfort.flow.v1.SearchWorkItemsResponse` (`GET /v1/items`: a row with `tags` and one without) |
| `flow/v1/approve_work_item_request_subject.json` | `workfort.flow.v1.ApproveWorkItemRequest` (`POST /v1/items/{id}/approve`: the subject of `item_gate_container_image.json`; a `null` in `fields_patch` deletes the key) |
| `flow/v1/approve_work_item_request_commit.json` | `workfort.flow.v1.ApproveWorkItemRequest` (a new head of the open pull request) |
| `flow/v1/reject_work_item_request.json` | `workfort.flow.v1.RejectWorkItemRequest` (`POST /v1/items/{id}/reject`) |
| `flow/v1/approve_work_item_request_signed.json` | `workfort.flow.v1.ApproveWorkItemRequest` (with a `signature`; `statement` and `signature` are base64) |
| `flow/v1/reject_work_item_request_signed.json` | `workfort.flow.v1.RejectWorkItemRequest` (with a `signature`) |
| `flow/v1/list_work_item_approvals_response.json` | `workfort.flow.v1.ListWorkItemApprovalsResponse` (`GET /v1/items/{id}/approvals`, wrapped: a signed approval and an unsigned rejection) |
| `flow/v1/template_step_signed_gate.json` | `workfort.flow.v1.TemplateStep` (a gate with `require_signature` and `allow_non_approver_close`) |
| `flow/v1/item_gate_signed.json` | `workfort.flow.v1.ItemGate` (a gate that requires a signature) |
| `flow/v1/instance_item_event.json` | `workfort.flow.v1.InstanceItemEvent` (`GET /v1/instances/{id}/events`) |
| `flow/v1/list_work_item_attachments_response.json` | `workfort.flow.v1.ListWorkItemAttachmentsResponse` (`GET /v1/items/{id}/attachments`: an upload with signed URLs, and a Sharkfin copy without them) |
| `flow/v1/work_item.json` | `workfort.flow.v1.WorkItem` (`GET /v1/items/{id}`; approve and reject answer it without the GET-only fields) |
| `flow/v1/get_my_preferences_response.json` | `workfort.flow.v1.GetMyPreferencesResponse` (`GET /v1/me/preferences`: a 24-hour badge window) |
| `flow/v1/get_my_preferences_response_unset.json` | `workfort.flow.v1.GetMyPreferencesResponse` (no preference set) |
| `flow/v1/update_my_preferences_request.json` | `workfort.flow.v1.UpdateMyPreferencesRequest` (`PATCH /v1/me/preferences`: set the window) |
| `flow/v1/update_my_preferences_request_clear.json` | `workfort.flow.v1.UpdateMyPreferencesRequest` (turn the window off) |
| `flow/v1/update_my_preferences_request_notice_mentions.json` | `workfort.flow.v1.UpdateMyPreferencesRequest` (be tagged by notices about comments, never by status notices) |
| `flow/v1/update_my_preferences_request_clear_notice_mentions.json` | `workfort.flow.v1.UpdateMyPreferencesRequest` (back to the defaults) |
| `flow/v1/update_my_preferences_response.json` | `workfort.flow.v1.UpdateMyPreferencesResponse` |
| `flow/v1/action_summary.json` | `workfort.flow.v1.ActionSummary` (`GET /v1/me/action-summary`: no window, so no `due_soon_count`) |
| `flow/v1/action_summary_window.json` | `workfort.flow.v1.ActionSummary` (a window is set and nothing is due within it) |
| `flow/v1/action_summary_ceremonies.json` | `workfort.flow.v1.ActionSummary` (no items, one hardware-key ceremony to confirm) |
| `flow/v1/ceremony_binding.json` | `workfort.flow.v1.CeremonyBinding` (linked to a gate) |
| `flow/v1/ceremony_binding_canonical.txt` | The exact bytes that `subject_digest` of that binding is the SHA-256 of |
| `flow/v1/ceremony_handoff.json` | `workfort.flow.v1.CeremonyHandoff` (part of a pending `CeremonyRequest`) |
| `flow/v1/create_ceremony_request.json` | `workfort.flow.v1.CreateCeremonyRequest` (`POST /v1/ceremonies`) |
| `flow/v1/ceremony_request_pending.json` | `workfort.flow.v1.CeremonyRequest` (`201`, with the handoff) |
| `flow/v1/ceremony_request_ready.json` | `workfort.flow.v1.CeremonyRequest` (`GET /v1/ceremonies/{id}`, claimed and delivered) |
| `flow/v1/ceremony_request_failed.json` | `workfort.flow.v1.CeremonyRequest` (failed before a claim, `PRF_UNSUPPORTED`) |
| `flow/v1/list_ceremonies_response.json` | `workfort.flow.v1.ListCeremoniesResponse` (`GET /v1/ceremonies`, with a next page) |
| `flow/v1/cancel_ceremony_request.json` | `workfort.flow.v1.CancelCeremonyRequest` (`POST /v1/ceremonies/{id}/cancel`) |
| `flow/v1/claim_ceremony_request.json` | `workfort.flow.v1.ClaimCeremonyRequest` (`POST /v1/ceremonies/{id}/claim`) |
| `flow/v1/record_ceremony_receipt_request.json` | `workfort.flow.v1.RecordCeremonyReceiptRequest` (`POST /v1/ceremonies/{id}/receipt`, `READY`) |
| `flow/v1/ceremony_error.json` | `workfort.flow.v1.CeremonyError` (`409`, `CLAIM_CONFLICT`) |
| `flow/v1/ceremony_status_changed.json` | `workfort.flow.v1.CeremonyStatusChanged` (frame of `GET /v1/notifications/subscribe`) |
| `flow/v1/notification_badge.json` | `workfort.flow.v1.NotificationBadge` (a frame of the `GET /v1/notifications/subscribe` WebSocket stream) |
| `flow/v1/notification_badge_zero.json` | `workfort.flow.v1.NotificationBadge` (nothing needs action: `count` is still sent) |
| `flow/v1/notification_keepalive_ping.json` | `workfort.flow.v1.NotificationKeepalive` (Flow → client) |
| `flow/v1/notification_keepalive_pong.json` | `workfort.flow.v1.NotificationKeepalive` (client → Flow) |
| `flow/v1/workflow_instance.json` | `workfort.flow.v1.WorkflowInstance` (`GET /v1/instances/{id}`) |
| `flow/v1/update_workflow_instance_request.json` | `workfort.flow.v1.UpdateWorkflowInstanceRequest` (`PATCH /v1/instances/{id}`: lists that replace the old ones, a move to another team and out of the project) |
| `flow/v1/item_worker.json` | `workfort.flow.v1.ItemWorker` (`GET /v1/items/{id}/worker`) |
| `flow/v1/rule_run.json` | `workfort.flow.v1.RuleRun` (one entry of `GET /v1/instances/{id}/rule-runs`: succeeded with a warning after a retry) |
| `flow/v1/run_worker_job_request.json` | `workfort.flow.v1.RunWorkerJobRequest` (`POST /v1/items/{id}/jobs`: every field set) |
| `flow/v1/run_worker_job_request_minimal.json` | `workfort.flow.v1.RunWorkerJobRequest` (the item's branch and the first profile) |
| `flow/v1/worker_job.json` | `workfort.flow.v1.WorkerJob` (`GET /v1/items/{id}/jobs/{job_id}`: succeeded, with an artifact) |
| `flow/v1/list_worker_jobs_response.json` | `workfort.flow.v1.ListWorkerJobsResponse` (`GET /v1/items/{id}/jobs`: a finished job, one that Nexus refused and one being submitted) |
| `flow/v1/create_worker_tool_vm_request.json` | `workfort.flow.v1.CreateWorkerToolVmRequest` (`POST /v1/items/{id}/worker/tool-vm`) |
| `flow/v1/create_worker_tool_vm_response.json` | `workfort.flow.v1.CreateWorkerToolVmResponse` (the attempt's tool VM; the token is a made-up one) |
| `flow/v1/worker_attempt_lease.json` | `workfort.flow.v1.WorkerAttemptLease` (`GET /v1/worker-attempts/{attempt_id}/lease`: active) |
| `flow/v1/worker_attempt_lease_inactive.json` | `workfort.flow.v1.WorkerAttemptLease` (stopped: `active` is left out) |
| `flow/v1/runtime_agent_started.json` | `workfort.flow.v1.RuntimeAgentResponse` (`POST /v1/runtime/agents/{id}/start`: no `was_running`) |
| `flow/v1/runtime_agent_stopped.json` | `workfort.flow.v1.RuntimeAgentResponse` (`POST /v1/runtime/agents/{id}/stop`: the container was running) |
| `flow/v1/runtime_agent_stopped_not_running.json` | `workfort.flow.v1.RuntimeAgentResponse` (stop of a container that wasn't running: `false` is sent) |
| `flow/v1/flow_policy_document.json` | `workfort.flow.v1.FlowPolicyDocument` (`GET /v1/policy`) |
| `nexus/v1/job_finished_sink_receipt.json` | `workfort.nexus.v1.JobFinished` (with an output sink receipt) |
| `nexus/v1/job_output_sink.json` | `workfort.nexus.v1.JobOutputSink` |
| `pylon/v1/create_app_launch_request_route.json` | `workfort.pylon.v1.CreateAppLaunchRequest` (by ticket route) |
| `pylon/v1/create_app_launch_request_app.json` | `workfort.pylon.v1.CreateAppLaunchRequest` (by project and app, with a digest) |
| `pylon/v1/create_app_launch_request_test_build.json` | `workfort.pylon.v1.CreateAppLaunchRequest` (a build that isn't live, for testing) |
| `pylon/v1/create_app_launch_request_slot.json` | `workfort.pylon.v1.CreateAppLaunchRequest` (with an app state slot) |
| `pylon/v1/create_app_launch_response.json` | `workfort.pylon.v1.CreateAppLaunchResponse` (made-up ticket) |
| `pylon/v1/redeem_app_ticket_request.json` | `workfort.pylon.v1.RedeemAppTicketRequest` (made-up ticket) |
| `pylon/v1/redeem_app_ticket_request_reload.json` | `workfort.pylon.v1.RedeemAppTicketRequest` (reloaded launch page: empty ticket, session cookie) |
| `pylon/v1/redeem_app_ticket_response.json` | `workfort.pylon.v1.RedeemAppTicketResponse` (static bundle metadata) |
| `pylon/v1/redeem_app_ticket_response_slot.json` | `workfort.pylon.v1.RedeemAppTicketResponse` (session bound to an app state slot) |
| `pylon/v1/redeem_app_ticket_response_service.json` | `workfort.pylon.v1.RedeemAppTicketResponse` (service endpoint: title only) |
| `pylon/v1/app_access_error_ticket_invalid.json` | `workfort.pylon.v1.AppAccessError` (`403`) |
| `pylon/v1/app_access_error_people_only.json` | `workfort.pylon.v1.AppAccessError` (`403`, not a person) |
| `pylon/v1/create_game_launch_request.json` | `workfort.pylon.v1.CreateGameLaunchRequest` (deprecated) |
| `pylon/v1/create_game_launch_response.json` | `workfort.pylon.v1.CreateGameLaunchResponse` (made-up ticket) |
| `pylon/v1/redeem_game_ticket_request.json` | `workfort.pylon.v1.RedeemGameTicketRequest` (made-up ticket) |
| `pylon/v1/redeem_game_ticket_response.json` | `workfort.pylon.v1.RedeemGameTicketResponse` |
| `pylon/v1/game_launch_error_ticket_invalid.json` | `workfort.pylon.v1.GameLaunchError` (`403`) |
| `pylon/v1/create_route_request_http_service.json` | `workfort.pylon.v1.CreateRouteRequest` (plain HTTP service on a registered endpoint, no bundle) |
| `pylon/v1/create_route_response_http_service.json` | `workfort.pylon.v1.CreateRouteResponse` (`201`) |
| `pylon/v1/get_route_response_static_site.json` | `workfort.pylon.v1.GetRouteResponse` (static site from a bundle by `app_id` and `digest`, open access with a policy grant, `public` certificate with its expiry) |
| `pylon/v1/get_route_response_tcp_service.json` | `workfort.pylon.v1.GetRouteResponse` (TCP service on a private bind, network policy access, no bundle) |
| `pylon/v1/get_route_response_udp_service.json` | `workfort.pylon.v1.GetRouteResponse` (UDP service, network policy access, pending) |
| `pylon/v1/get_route_response_certificate_denied.json` | `workfort.pylon.v1.GetRouteResponse` (TLS service terminated by Pylon, `internal` certificate denied, failed) |
| `pylon/v1/create_route_request_app_auth.json` | `workfort.pylon.v1.CreateRouteRequest` (open `https` app that signs its callers in itself: `forward_authorization` and `preserve_host`) |
| `pylon/v1/get_route_response_app_auth.json` | `workfort.pylon.v1.GetRouteResponse` (the same route read back, both fields still `true`) |
| `pylon/v1/route_error_forward_authorization.json` | `workfort.pylon.v1.RouteError` (`422`, `forward_authorization` on a route that can't take it) |
| `pylon/v1/create_route_request_internal_tls.json` | `workfort.pylon.v1.CreateRouteRequest` (service reached over TLS, verified by `tls_server_name` against the internal CA bundle only) |
| `pylon/v1/get_route_response_internal_tls.json` | `workfort.pylon.v1.GetRouteResponse` (the same route read back, `tls_server_name` and `tls_ca_source` as set) |
| `pylon/v1/route_error_tls_server_name_required.json` | `workfort.pylon.v1.RouteError` (`422`, the internal CA source without a `tls_server_name`) |
| `pylon/v1/route_error_tls_server_name_plaintext.json` | `workfort.pylon.v1.RouteError` (`422`, `tls_server_name` on a plaintext upstream) |
| `pylon/v1/route_error_tls_ca_source_forbidden.json` | `workfort.pylon.v1.RouteError` (`403`, the internal CA source set by a caller who isn't an operator) |
| `pylon/v1/list_routes_response.json` | `workfort.pylon.v1.ListRoutesResponse` (four routes, one more page) |
| `pylon/v1/update_route_request_disable.json` | `workfort.pylon.v1.UpdateRouteRequest` (turns the TCP route off) |
| `pylon/v1/route_error_invalid_route.json` | `workfort.pylon.v1.RouteError` (`422`, browser access on a raw socket) |
| `pylon/v1/route_error_listener_conflict.json` | `workfort.pylon.v1.RouteError` (`409`, https on a raw tcp address and port) |
| `pylon/v1/route_error_name_not_allowed.json` | `workfort.pylon.v1.RouteError` (`403`, a host name under a suffix not granted to the project) |
| `pylon/v1/route_error_name_quota_exceeded.json` | `workfort.pylon.v1.RouteError` (`429`, no new public certificate names left for now) |
| `pylon/v1/create_route_request_role.json` | `workfort.pylon.v1.CreateRouteRequest` (signed-in callers who hold a Hive role, `internal` certificate) |
| `pylon/v1/create_endpoint_request_nexus.json` | `workfort.pylon.v1.CreateEndpointRequest` (a VM's endpoint, source `nexus`) |
| `pylon/v1/create_endpoint_response_nexus.json` | `workfort.pylon.v1.CreateEndpointResponse` (`201`) |
| `pylon/v1/get_endpoint_response_operator.json` | `workfort.pylon.v1.GetEndpointResponse` (UDP service registered by an operator, source `operator`) |
| `pylon/v1/list_endpoints_response.json` | `workfort.pylon.v1.ListEndpointsResponse` (entries of both sources, one more page) |
| `pylon/v1/update_endpoint_request_stopped.json` | `workfort.pylon.v1.UpdateEndpointRequest` (the VM stopped; same `endpoint_id`, no address) |
| `pylon/v1/set_endpoint_disabled_request.json` | `workfort.pylon.v1.SetEndpointDisabledRequest` (operator turns an endpoint off) |
| `pylon/v1/set_endpoint_disabled_response.json` | `workfort.pylon.v1.SetEndpointDisabledResponse` (still available, but disabled) |
| `pylon/v1/endpoint_error_forbidden.json` | `workfort.pylon.v1.EndpointError` (`403`, an operator editing another source's entry) |
| `pylon/v1/create_network_policy_request.json` | `workfort.pylon.v1.CreateNetworkPolicyRequest` (a CIDR and a bare IP address) |
| `pylon/v1/create_network_policy_response.json` | `workfort.pylon.v1.CreateNetworkPolicyResponse` (`201`, the bare address in CIDR form) |
| `pylon/v1/list_network_policies_response.json` | `workfort.pylon.v1.ListNetworkPoliciesResponse` (two policies, one more page) |
| `pylon/v1/update_network_policy_request.json` | `workfort.pylon.v1.UpdateNetworkPolicyRequest` (replaces the source networks) |
| `pylon/v1/update_network_policy_response.json` | `workfort.pylon.v1.UpdateNetworkPolicyResponse` (next revision) |
| `pylon/v1/network_policy_error_invalid_policy.json` | `workfort.pylon.v1.NetworkPolicyError` (`422`, a CIDR that isn't valid) |
| `pylon/v1/grant_host_suffix_request.json` | `workfort.pylon.v1.GrantHostSuffixRequest` (both certificate sources) |
| `pylon/v1/grant_host_suffix_response.json` | `workfort.pylon.v1.GrantHostSuffixResponse` (the stored grant) |
| `pylon/v1/list_host_suffix_grants_response.json` | `workfort.pylon.v1.ListHostSuffixGrantsResponse` (grants of two projects, one more page) |
| `pylon/v1/revoke_host_suffix_request.json` | `workfort.pylon.v1.RevokeHostSuffixRequest` (names the project and the suffix) |
| `pylon/v1/add_internal_suffix_request.json` | `workfort.pylon.v1.AddInternalSuffixRequest` (marks a suffix as internal) |
| `pylon/v1/add_internal_suffix_response.json` | `workfort.pylon.v1.AddInternalSuffixResponse` (the stored suffix) |
| `pylon/v1/list_internal_suffixes_response.json` | `workfort.pylon.v1.ListInternalSuffixesResponse` (two suffixes, one more page) |
| `pylon/v1/remove_internal_suffix_request.json` | `workfort.pylon.v1.RemoveInternalSuffixRequest` (names the suffix) |
| `pylon/v1/get_certificate_settings_response.json` | `workfort.pylon.v1.GetCertificateSettingsResponse` (every setting set, revision 2) |
| `pylon/v1/get_certificate_settings_response_defaults.json` | `workfort.pylon.v1.GetCertificateSettingsResponse` (never changed: revision 1, public certificates off) |
| `pylon/v1/update_certificate_settings_request.json` | `workfort.pylon.v1.UpdateCertificateSettingsRequest` (sets the directories and the DNS zone, and turns public certificates and the http name check on) |
| `pylon/v1/update_certificate_settings_request_clear.json` | `workfort.pylon.v1.UpdateCertificateSettingsRequest` (sets false, zero and empty values) |
| `pylon/v1/update_certificate_settings_response.json` | `workfort.pylon.v1.UpdateCertificateSettingsResponse` (next revision) |
| `pylon/v1/route_error_invalid_source.json` | `workfort.pylon.v1.RouteError` (`422`, a grant with an unknown certificate source) |
| `pylon/v1/route_error_missing_dns_zone.json` | `workfort.pylon.v1.RouteError` (`422`, a public DNS provider without a zone ID) |
| `pylon/v1/route_error_stale_settings.json` | `workfort.pylon.v1.RouteError` (`409`, certificate settings changed in the meantime) |
| `pylon/v1/create_browser_check_response.json` | `workfort.pylon.v1.CreateBrowserCheckResponse` (`201`, the page hasn't loaded yet) |
| `pylon/v1/get_browser_check_response_passed.json` | `workfort.pylon.v1.GetBrowserCheckResponse` (the browser passed) |
| `pylon/v1/get_browser_check_response_failed.json` | `workfort.pylon.v1.GetBrowserCheckResponse` (failed, `cookie_dropped`) |
| `pylon/v1/get_browser_check_response_expired.json` | `workfort.pylon.v1.GetBrowserCheckResponse` (expired, `not_reached`: the page never loaded) |
| `pylon/v1/settings.json` | `workfort.pylon.v1.Settings` (answer of `GET` and `PATCH /api/admin/settings`, every setting set) |
| `pylon/v1/settings_minimal.json` | `workfort.pylon.v1.Settings` (no fort name, loopback only, app launch off) |
| `pylon/v1/patch_settings_request.json` | `workfort.pylon.v1.PatchSettingsRequest` (`PATCH /api/admin/settings`, changes two settings) |
| `pylon/v1/patch_settings_request_clear.json` | `workfort.pylon.v1.PatchSettingsRequest` (empties the fort name, the address list and the app domain) |
| `pylon/v1/service_spec.json` | `workfort.pylon.v1.ServiceSpec` (`POST` and `PUT /api/admin/services`, every field) |
| `pylon/v1/service_spec_minimal.json` | `workfort.pylon.v1.ServiceSpec` (only the required `url`) |
| `pylon/v1/service_record.json` | `workfort.pylon.v1.ServiceRecord` (answer of `POST`, `GET` and `PUT /api/admin/services/{id}`) |
| `pylon/v1/list_service_records_response.json` | `workfort.pylon.v1.ListServiceRecordsResponse` (`GET /api/admin/services`) |
| `pylon/v1/probe_service_request.json` | `workfort.pylon.v1.ProbeServiceRequest` (`POST /api/admin/services/probe`) |
| `pylon/v1/probe_service_response.json` | `workfort.pylon.v1.ProbeServiceResponse` (connected, with the manifest) |
| `pylon/v1/probe_service_response_failed.json` | `workfort.pylon.v1.ProbeServiceResponse` (no answer from the service: no `status_code` or `manifest`) |
| `pylon/v1/list_policy_grants_response.json` | `workfort.pylon.v1.ListPolicyGrantsResponse` (`GET /api/admin/policy/grants`, with a super admin who has no grant) |
| `pylon/v1/create_policy_grant_request.json` | `workfort.pylon.v1.CreatePolicyGrantRequest` (`POST /api/admin/policy/grants`) |
| `pylon/v1/policy_grant.json` | `workfort.pylon.v1.PolicyGrant` (`201`) |
| `pylon/v1/list_policy_group_members_response.json` | `workfort.pylon.v1.ListPolicyGroupMembersResponse` (`GET /api/admin/policy/groups`) |
| `pylon/v1/add_policy_group_member_request.json` | `workfort.pylon.v1.AddPolicyGroupMemberRequest` (`POST /api/admin/policy/groups/{group}/members`) |
| `pylon/v1/policy_group_member.json` | `workfort.pylon.v1.PolicyGroupMember` (`201`) |
| `pylon/v1/create_admin_endpoint_request.json` | `workfort.pylon.v1.AdminEndpoint` (`POST /api/admin/endpoints`) |
| `pylon/v1/admin_endpoint.json` | `workfort.pylon.v1.AdminEndpoint` (`201`) |
| `pylon/v1/list_admin_endpoints_response.json` | `workfort.pylon.v1.ListAdminEndpointsResponse` (`GET /api/admin/endpoints`) |
| `pylon/v1/admin_error.json` | `workfort.pylon.v1.AdminError` (`403` of a call under `/api/admin/`) |
| `pylon/v1/admin_error_sign_in.json` | `workfort.pylon.v1.AdminError` (`401`, no `Authorization` header) |
| `pylon/v1/pylon_health.json` | `workfort.pylon.v1.PylonHealth` (`GET /v1/health`, degraded, `218`) |
| `pylon/v1/pylon_health_minimal.json` | `workfort.pylon.v1.PylonHealth` (healthy, without version or services) |
| `pylon/v1/service_list_project.json` | `workfort.pylon.v1.ServiceList` (`GET /api/services`, one fort-wide service and one of a project) |
| `pylon/v1/service_list_route.json` | `workfort.pylon.v1.ServiceList` (`GET /api/services`, one project service the caller may launch, with `route_id`, and one without) |
| `pylon/v1/service_list_ceremony_origins.json` | `workfort.pylon.v1.ServiceList` (`GET /api/services`, with a registered ceremony origin) |
| `pylon/v1/service_list_certificate_renewal.json` | `workfort.pylon.v1.ServiceList` (`GET /api/services`, with a certificate renewal descriptor: two signing keys, and two profiles, one without `max_validity_secs`) |
| `pylon/v1/list_ceremony_origins_response.json` | `workfort.pylon.v1.ListCeremonyOriginsResponse` (`GET /api/admin/ceremony-origins`) |
| `pylon/v1/get_ceremony_origin_response.json` | `workfort.pylon.v1.GetCeremonyOriginResponse` (`GET /api/admin/ceremony-origins/{id}`) |
| `pylon/v1/create_ceremony_origin_request.json` | `workfort.pylon.v1.CreateCeremonyOriginRequest` (`POST /api/admin/ceremony-origins`) |
| `pylon/v1/create_ceremony_origin_response.json` | `workfort.pylon.v1.CreateCeremonyOriginResponse` (`201`) |
| `pylon/v1/update_ceremony_origin_request.json` | `workfort.pylon.v1.UpdateCeremonyOriginRequest` (`PUT /api/admin/ceremony-origins/{id}`, based on revision 7) |
| `pylon/v1/update_ceremony_origin_response.json` | `workfort.pylon.v1.UpdateCeremonyOriginResponse` (now revision 8) |
| `pylon/v1/delete_ceremony_origin_request.json` | `workfort.pylon.v1.DeleteCeremonyOriginRequest` (`DELETE /api/admin/ceremony-origins/{id}`) |
| `pylon/v1/ceremony_origin_error.json` | `workfort.pylon.v1.CeremonyOriginError` (`400`, the RP ID isn't the host name) |
| `hive/v1/team_directory.json` | `workfort.hive.v1.TeamDirectory` (`GET /v1/directory/teams`: a team with projects and one without) |
| `hive/v1/list_runtime_images_response.json` | `workfort.hive.v1.ListRuntimeImagesResponse` (`GET /v1/runtime-images`) |
| `hive/v1/resolve_runtime_image_request_tool_set.json` | `workfort.hive.v1.ResolveRuntimeImageRequest` (query of `GET /v1/runtime-images/resolve`, by tool set) |
| `hive/v1/resolve_runtime_image_request_current_image.json` | `workfort.hive.v1.ResolveRuntimeImageRequest` (same, by the image in use) |
| `hive/v1/runtime_image.json` | `workfort.hive.v1.RuntimeImage` (the answer) |
| `hive/v1/begin_worker_attempt_enrollment_request.json` | `workfort.hive.v1.BeginWorkerAttemptEnrollmentRequest` (`POST /v1/worker-enrollments`) |
| `hive/v1/get_worker_attempt_enrollment_response.json` | `workfort.hive.v1.GetWorkerAttemptEnrollmentResponse` (`ENROLLED`, with the fingerprint) |
| `hive/v1/retire_worker_attempt_enrollment_request.json` | `workfort.hive.v1.RetireWorkerAttemptEnrollmentRequest` (`POST /v1/worker-enrollments/{enrollment_id}/retire`) |
| `hive/v1/retire_worker_attempt_enrollment_response.json` | `workfort.hive.v1.RetireWorkerAttemptEnrollmentResponse` (`RETIREMENT_PENDING`) |
| `hive/v1/worker_pool_eligibility.json` | `workfort.hive.v1.WorkerPoolEligibility` (`GET` and `PUT /v1/agents/{agent_id}/worker-pool-eligibility`) |
| `hive/v1/runtime_image_not_found.json` | `workfort.hive.v1.RuntimeImageNotFound` (`404`: no image for this runtime and tool set) |
| `hive/v1/create_tool_account_request.json` | `workfort.hive.v1.ToolAccount` (`POST /v1/tool-accounts`: no ID or timestamps) |
| `hive/v1/tool_account.json` | `workfort.hive.v1.ToolAccount` (`GET /v1/tool-accounts/{id}`) |
| `hive/v1/tool_grant.json` | `workfort.hive.v1.ToolGrant` (`PUT /v1/tool-accounts/{id}/grants/{agent_id}`, the answer) |
| `hive/v1/list_tool_bindings_response.json` | `workfort.hive.v1.ListToolBindingsResponse` (`GET /v1/agents/me/tool-bindings`: two tools) |
| `hive/v1/list_tool_bindings_response_empty.json` | `workfort.hive.v1.ListToolBindingsResponse` (no grant) |
| `hive/v1/list_auto_switch_agents_response.json` | `workfort.hive.v1.ListAutoSwitchAgentsResponse` (`GET /v1/auto-switch/agents`: one agent on a listed account, which is usable and has a reason, one moved outside its list) |
| `hive/v1/list_auto_switch_agents_response_empty.json` | `workfort.hive.v1.ListAutoSwitchAgentsResponse` (no agent has auto switch on) |
| `hive/v1/resolve_candidates_response.json` | `workfort.hive.v1.ResolveCandidatesResponse` (`POST /v1/profiles/resolve-candidates`: one account with a credential share, one with a secret) |
| `hive/v1/document_record.json` | `workfort.hive.v1.DocumentRecord` (`GET /v1/documents/{id}`: a team memory document with review marks) |
| `hive/v1/write_document_request.json` | `workfort.hive.v1.WriteDocumentRequest` (`POST /v1/teams/{id}/memory`: empty content is still sent) |
| `hive/v1/list_document_revisions_response.json` | `workfort.hive.v1.ListDocumentRevisionsResponse` (`GET /v1/documents/{id}/revisions`: one version is purged, and there is a next page) |
| `hive/v1/list_document_attachments_response.json` | `workfort.hive.v1.ListDocumentAttachmentsResponse` (`GET /v1/documents/{id}/attachments`: the uploader of the second file is unknown) |
| `hive/v1/memory_counts.json` | `workfort.hive.v1.MemoryCounts` (`GET /v1/memory/counts`) |
| `hive/v1/set_memory_marks_request.json` | `workfort.hive.v1.SetMemoryMarksRequest` (`PATCH /v1/memory/{id}/marks`: clears `given_by`, replaces `promoted_from`) |
| `hive/v1/update_base_prompt_request.json` | `workfort.hive.v1.UpdateBasePromptRequest` (`PATCH /v1/base-prompts/{id}`: priority 0, off, no team) |
| `hive/v1/update_provider_account_request.json` | `workfort.hive.v1.UpdateProviderAccountRequest` (`PATCH /v1/catalog/accounts/{account}`: clears the keeper, stops routing to it) |
| `hive/v1/put_credential_refs_request.json` | `workfort.hive.v1.PutCredentialRefsRequest` (`PUT /v1/catalog/credentials`: two names, no secrets) |
| `hive/v1/model_preset.json` | `workfort.hive.v1.ModelPreset` (`GET /v1/catalog/presets/{name}`) |
| `hive/v1/create_account_rollout_response.json` | `workfort.hive.v1.CreateAccountRolloutResponse` (`POST /v1/account-rollouts`: the preview and the started rollout, with a pending agent) |
| `hive/v1/tool_set.json` | `workfort.hive.v1.ToolSet` (`GET /v1/tool-sets/{name}`: one image) |
| `hive/v1/hive_policy.json` | `workfort.hive.v1.HivePolicy` (`GET /v1/policy`: a group and a rule) |
| `hive/v1/evaluate_hive_policy_request.json` | `workfort.hive.v1.EvaluateHivePolicyRequest` (`POST /v1/policy/evaluate`: an empty username is still sent) |
| `hive/v1/policy_bundles_snapshot.json` | `workfort.hive.v1.PolicyBundlesSnapshot` (`GET /v1/policy/bundles/revisions/{revision}`: saved by a rollback) |
| `hive/v1/list_preferences_response.json` | `workfort.hive.v1.ListPreferencesResponse` (`GET /v1/me/preferences`: one namespace with settings, one reset to empty) |
| `hive/v1/device_grants.json` | `workfort.hive.v1.DeviceGrants` (`GET /v1/me/devices/{kind}/{serial}/grants`: an agent and a team) |
| `hive/v1/update_agent_request.json` | `workfort.hive.v1.UpdateAgentRequest` (`PUT /v1/agents/{id}`: clears the lead, keeps the VM) |
| `hive/v1/list_agent_replacements_response.json` | `workfort.hive.v1.ListAgentReplacementsResponse` (`GET /v1/agents/{id}/replacements`: one with a refused resize, a lock and the verified state) |
| `hive/v1/agent_profile.json` | `workfort.hive.v1.AgentProfile` (`GET /v1/agents/{id}/profile`: own profile, team default and effective profile) |
| `hive/v1/put_profile_request.json` | `workfort.hive.v1.PutProfileRequest` (`PUT /v1/agents/{id}/profile`: turns auto switch off) |
| `hive/v1/report_applied_profile_request.json` | `workfort.hive.v1.ReportAppliedProfileRequest` (`PUT /v1/agents/me/applied-profile`: an image that serves two runtimes) |
| `hive/v1/team_record.json` | `workfort.hive.v1.TeamRecord` (`GET /v1/teams/{id}`) |
| `hive/v1/project_record.json` | `workfort.hive.v1.ProjectRecord` (`GET /v1/projects/{id}`) |
| `hive/v1/task_record.json` | `workfort.hive.v1.TaskRecord` (`GET /v1/tasks/{id}`) |
| `nexus/v1/replace_vm_env_request.json` | `workfort.nexus.v1.ReplaceVmEnvRequest` (`PUT /v1/vms/{id}/env`: removes every variable) |
| `nexus/v1/set_vm_resources_request.json` | `workfort.nexus.v1.SetVmResourcesRequest` (`PUT /v1/vms/{id}/resources`: no CPU limit, memory unchanged) |
| `nexus/v1/drive_snapshot.json` | `workfort.nexus.v1.DriveSnapshot` (`GET /v1/drive-snapshots/{id}`: a deleted snapshot of a deleted drive) |
| `nexus/v1/update_drive_snapshot_schedule_request.json` | `workfort.nexus.v1.UpdateDriveSnapshotScheduleRequest` (`PATCH /v1/drive-snapshot-schedules/{id}`: paused, new selector, no age limit) |
| `nexus/v1/virtual_network.json` | `workfort.nexus.v1.VirtualNetwork` (`GET /v1/networks/{id}`: with a port range rule) |
| `nexus/v1/image_task.json` | `workfort.nexus.v1.ImageTask` (`GET /v1/images/tasks/{id}`: a finished sync from another node) |
| `allot/v1/list_pools_response_estimated.json` | `workfort.allot.v1.ListPoolsResponse` (`GET /v1/pools`: a recommended pool with the provider's percentages, and one estimated from a token cap) |
| `flow/v1/create_hold_request_delegated.json` | `workfort.flow.v1.CreateHoldRequest` (legacy `POST /v1/holds` from a delegate; a Flow with the `/v1/delegated` routes refuses it) |
| `flow/v1/create_delegated_hold_request.json` | `workfort.flow.v1.CreateDelegatedHoldRequest` (`POST /v1/delegated/holds`) |
| `flow/v1/release_delegated_hold_request.json` | `workfort.flow.v1.ReleaseDelegatedHoldRequest` (`POST /v1/delegated/holds/{hold_id}/release`) |
| `flow/v1/hold_paused_unconfirmed.json` | `workfort.flow.v1.Hold` (worker; Nexus paused, runner unconfirmed) |
| `flow/v1/hold_released.json` | `workfort.flow.v1.Hold` (agent; released) |
| `flow/v1/hold_released_delegated.json` | `workfort.flow.v1.Hold` (held and released through a delegate by people of two issuers) |
| `flow/v1/release_hold_request.json` | `workfort.flow.v1.ReleaseHoldRequest` (`POST /v1/holds/{hold_id}/release`) |
| `flow/v1/active_hold_response.json` | `workfort.flow.v1.ActiveHoldResponse` (open hold) |
| `flow/v1/active_hold_response_none.json` | `workfort.flow.v1.ActiveHoldResponse` (no hold: `active: false`, never 404) |
| `flow/v1/hold_conflict.json` | `workfort.flow.v1.HoldConflict` (`409`: stale generation) |
| `flow/v1/hold_event_released.json` | `workfort.flow.v1.HoldEvent` (`hold.released`) |
| `adjutant/v1/runner_interrupt.json` | `workfort.adjutant.v1.RunnerInterrupt` (Flow → runner, worker attempt) |
| `adjutant/v1/runner_release.json` | `workfort.adjutant.v1.RunnerRelease` (Flow → runner, agent incarnation) |
| `adjutant/v1/runner_control_status_quiesced.json` | `workfort.adjutant.v1.RunnerControlStatus` (quiesced) |
| `adjutant/v1/runner_control_status_refused.json` | `workfort.adjutant.v1.RunnerControlStatus` (refused: stale generation) |
| `adjutant/v1/web_search_response.json` | `workfort.adjutant.v1.WebSearchResponse` (`websearch <query>`; the second result has no title or snippet) |
| `adjutant/v1/web_search_response_empty.json` | `workfort.adjutant.v1.WebSearchResponse` (nothing found: no `results` key) |
| `adjutant/v1/web_search_response_error.json` | `workfort.adjutant.v1.WebSearchResponse` (usage error, empty query) |
| `adjutant/v1/web_search_providers.json` | `workfort.adjutant.v1.WebSearchProviders` (`websearch --providers`; one ready, one without a key) |
| `nexus/v1/hold_vm_request.json` | `workfort.nexus.v1.HoldVmRequest` (`POST /v1/vms/{id}/hold` or `/interrupt`) |
| `nexus/v1/release_vm_request.json` | `workfort.nexus.v1.ReleaseVmRequest` (`DELETE /v1/vms/{id}/hold`) |
| `nexus/v1/vm_event_held.json` | `workfort.nexus.v1.VmEvent` (`vm.held`; typed hold plus the legacy metadata copy) |
| `nexus/v1/vm_event_released_stopped.json` | `workfort.nexus.v1.VmEvent` (`vm.released`, outcome `stopped`) |
| `nexus/v1/vm_ref_held.json` | `workfort.nexus.v1.VmRef` (held and paused) |
| `nexus/v1/vm_ref_endpoints.json` | `workfort.nexus.v1.VmRef` (project, a published endpoint and a metrics endpoint) |
| `nexus/v1/vm_event_moved.json` | `workfort.nexus.v1.VmEvent` (`vm.moved`; `node_id` is the new node) |
| `nexus/v1/vm_log_event.json` | `workfort.nexus.v1.VmLogEvent` (partial line on `stderr`) |
| `nexus/v1/vm_log_event_untagged.json` | `workfort.nexus.v1.VmLogEvent` (older log: no `stream` or `time`) |
| `nexus/v1/list_cloud_pools_response.json` | `workfort.nexus.v1.ListCloudPoolsResponse` (`GET /v1/cloud/pools`) |
| `nexus/v1/cloud_pool_detail.json` | `workfort.nexus.v1.CloudPool` (admin detail, `GET /v1/cloud/pools/{name}`) |
| `nexus/v1/cloud_pool_check.json` | `workfort.nexus.v1.CloudPoolCheck` (`POST /v1/cloud/pools/{name}/check`) |
| `nexus/v1/cloud_usage_response.json` | `workfort.nexus.v1.CloudUsageResponse` (`GET /v1/usage/cloud`) |
| `nexus/v1/job_remote_status.json` | `workfort.nexus.v1.JobRemoteStatus` (`run.build.remote` of a cloud job) |
| `nexus/v1/job_started_cloud.json` | `workfort.nexus.v1.JobStarted` (cloud job) |
| `nexus/v1/job_finished_cloud.json` | `workfort.nexus.v1.JobFinished` (cloud job) |
| `nexus/v1/list_jobs_response.json` | `workfort.nexus.v1.ListJobsResponse` (`GET /v1/jobs`: a running job on an engine and a pending one that waits for it) |
| `nexus/v1/queue_state.json` | `workfort.nexus.v1.QueueState` (`GET /v1/queue`: a running job, a build and a reservation) |
| `nexus/v1/set_job_priority_request.json` | `workfort.nexus.v1.SetJobPriorityRequest` (`PUT /v1/jobs/{id}/priority`: priority 0 is still sent) |
| `nexus/v1/reserve_queue_request.json` | `workfort.nexus.v1.ReserveQueueRequest` (`POST /v1/queue/reservation`: no grace period) |
| `nexus/v1/import_server_states_request.json` | `workfort.nexus.v1.ImportServerStatesRequest` (`POST /v1/state/import`: the baseline becomes the default) |
| `nexus/v1/machine_usage_report.json` | `workfort.nexus.v1.MachineUsageReport` (`GET /v1/usage`: one lane, energy not known) |
| `nexus/v1/list_nexus_api_keys_response.json` | `workfort.nexus.v1.ListNexusApiKeysResponse` (`GET /v1/admin/keys`; one revoked key) |
| `nexus/v1/set_nexus_policy_request.json` | `workfort.nexus.v1.SetNexusPolicyRequest` (`PUT /v1/admin/policy`; dry run, only on top of revision 0) |
| `nexus/v1/create_webhook_subscription_request.json` | `workfort.nexus.v1.CreateWebhookSubscriptionRequest` (`POST /v1/admin/webhooks`; Nexus makes the secret) |
| `nexus/v1/nexus_health.json` | `workfort.nexus.v1.NexusHealth` (`GET /health`; degraded) |
| `nexus/v1/disk_status.json` | `workfort.nexus.v1.DiskStatus` (`GET /v1/disk`; tiering preview) |
| `nexus/v1/evacuate_node_request.json` | `workfort.nexus.v1.EvacuateNodeRequest` (`POST /v1/node/evacuate`; jobs stay) |
| `nexus/v1/node_status.json` | `workfort.nexus.v1.NodeStatus` (`GET /v1/node/status`; a cordoned leader on its fallback link) |
| `nexus/v1/node_publish_settings.json` | `workfort.nexus.v1.NodePublishSettings` (`PUT /v1/node/publish`) |
| `nexus/v1/preview_schedule_request.json` | `workfort.nexus.v1.PreviewScheduleRequest` (`POST /v1/cluster/schedule-preview`) |
| `nexus/v1/import_nexus_config_request.json` | `workfort.nexus.v1.ImportNexusConfigRequest` (`POST /v1/config/import`; replaces everything) |
| `nexus/v1/remote_device_register.json` | `workfort.nexus.v1.RegisterRemoteDevicesFrame` (a text frame of the `GET /v1/remote-devices/connect` WebSocket, sent by the client; one busy device) |
| `nexus/v1/remote_device_registered.json` | `workfort.nexus.v1.RemoteDevicesRegisteredFrame` (a text frame of the `GET /v1/remote-devices/connect` WebSocket, sent by Nexus) |
| `nexus/v1/remote_device_lease_updated.json` | `workfort.nexus.v1.RemoteDeviceLeaseUpdatedFrame` (a text frame of the `GET /v1/remote-devices/connect` WebSocket, sent by Nexus; granted, with the generation of the lease) |
| `nexus/v1/remote_device_lease_ended.json` | `workfort.nexus.v1.RemoteDeviceLeaseUpdatedFrame` (a text frame of the `GET /v1/remote-devices/connect` WebSocket, sent by Nexus; ended, no `lease` but the generation of the one that ended) |
| `nexus/v1/remote_device_stream_open.json` | `workfort.nexus.v1.RemoteDeviceStreamOpenFrame` (a text frame of the `GET /v1/remote-devices/connect` WebSocket, sent by Nexus; bound to its lease and verified recipient) |
| `nexus/v1/remote_device_stream_ready.json` | `workfort.nexus.v1.RemoteDeviceStreamReadyFrame` (a text frame of the `GET /v1/remote-devices/connect` WebSocket, sent by the client) |
| `nexus/v1/remote_device_stream_close.json` | `workfort.nexus.v1.RemoteDeviceStreamCloseFrame` (a text frame of the `GET /v1/remote-devices/connect` WebSocket, sent by either side) |
| `nexus/v1/remote_device_tunnel_error.json` | `workfort.nexus.v1.RemoteDeviceTunnelErrorFrame` (a text frame of the `GET /v1/remote-devices/connect` WebSocket, sent by Nexus) |
| `nexus/v1/remote_device_peer_query_request.json` | `workfort.nexus.v1.QueryLocalRemoteDevicesRequest` (body of `POST /v1/peer/remote-devices/query`; one device, an API key caller with scopes) |
| `nexus/v1/remote_device_peer_query_response.json` | `workfort.nexus.v1.QueryLocalRemoteDevicesResponse` (answer of `POST /v1/peer/remote-devices/query`; a leased and a free device) |
| `nexus/v1/remote_device_peer_resolve_vm_request.json` | `workfort.nexus.v1.ResolveRemoteDevicePeerVmRequest` (body of `POST /v1/peer/remote-devices/resolve-vm`) |
| `nexus/v1/remote_device_peer_resolve_vm_response.json` | `workfort.nexus.v1.ResolveRemoteDevicePeerVmResponse` (answer of `POST /v1/peer/remote-devices/resolve-vm`) |
| `nexus/v1/remote_device_peer_lease_request.json` | `workfort.nexus.v1.PeerLeaseRemoteDeviceRequest` (body of `POST /v1/peer/remote-devices/{id}/lease`; the only message with the caller's `Authorization` header) |
| `nexus/v1/remote_device_peer_extend_request.json` | `workfort.nexus.v1.PeerExtendRemoteDeviceLeaseRequest` (body of `PATCH /v1/peer/remote-devices/{id}/lease`) |
| `nexus/v1/remote_device_peer_unlease_request.json` | `workfort.nexus.v1.PeerUnleaseRemoteDeviceRequest` (body of `DELETE /v1/peer/remote-devices/{id}/lease`) |
| `nexus/v1/remote_device_peer_bridge_create_request.json` | `workfort.nexus.v1.CreateRemoteDevicePeerBridgeRequest` (body of `POST /v1/peer/remote-devices/bridges`) |
| `nexus/v1/remote_device_peer_bridge_create_response.json` | `workfort.nexus.v1.CreateRemoteDevicePeerBridgeResponse` (answer of `POST /v1/peer/remote-devices/bridges`) |
| `nexus/v1/remote_device_peer_bridge_update_request.json` | `workfort.nexus.v1.UpdateRemoteDevicePeerBridgeRequest` (body of `PATCH /v1/peer/remote-devices/bridges/{lease_id}`) |
| `nexus/v1/remote_device_peer_bridge_update_response.json` | `workfort.nexus.v1.UpdateRemoteDevicePeerBridgeResponse` (answer of `PATCH /v1/peer/remote-devices/bridges/{lease_id}`) |
| `nexus/v1/remote_device_peer_bridge_delete_request.json` | `workfort.nexus.v1.DeleteRemoteDevicePeerBridgeRequest` (body of `DELETE /v1/peer/remote-devices/bridges/{lease_id}`) |
| `nexus/v1/remote_device_peer_confirm_request.json` | `workfort.nexus.v1.ConfirmRemoteDevicePeerLeaseRequest` (body of `POST /v1/peer/remote-devices/leases/{lease_id}/confirm`) |
| `nexus/v1/remote_device_peer_confirm_response.json` | `workfort.nexus.v1.ConfirmRemoteDevicePeerLeaseResponse` (answer of `POST /v1/peer/remote-devices/leases/{lease_id}/confirm`; confirmed) |
| `nexus/v1/remote_device_peer_confirm_response_stale.json` | `workfort.nexus.v1.ConfirmRemoteDevicePeerLeaseResponse` (answer of `POST /v1/peer/remote-devices/leases/{lease_id}/confirm`; cancelled create, no `active`) |
| `nexus/v1/remote_device_peer_lease_ended_request.json` | `workfort.nexus.v1.NotifyRemoteDevicePeerLeaseEndedRequest` (body of `DELETE /v1/peer/remote-devices/leases/{lease_id}`) |
| `nexus/v1/remote_device_peer_stream_open_request.json` | `workfort.nexus.v1.RemoteDevicePeerStreamOpenRequest` (first text frame of the `GET /v1/peer/remote-devices/leases/{lease_id}/stream` WebSocket, sent by the VM's node) |
| `nexus/v1/remote_device_peer_stream_open_response.json` | `workfort.nexus.v1.RemoteDevicePeerStreamOpenResponse` (text frame that answers the stream open; accepted, binary frames follow) |
| `nexus/v1/remote_device_peer_stream_open_response_refused.json` | `workfort.nexus.v1.RemoteDevicePeerStreamOpenResponse` (text frame that answers the stream open; refused, no `ok`) |
| `nexus/v1/remote_device_peer_stream_close.json` | `workfort.nexus.v1.RemoteDevicePeerStreamCloseFrame` (optional text frame before a bridged stream closes, sent by either side) |
| `nexus/v1/remote_device_peer_error.json` | `workfort.nexus.v1.RemoteDevicePeerError` (error answer of the `/v1/peer/remote-devices/...` routes) |
| `nexus/v1/remote_device_endpoints_empty.json` | `workfort.nexus.v1.RemoteDeviceEndpointSnapshot` (file `/run/nexus/remote-devices/endpoints.json` in a VM; the empty snapshot written before boot) |
| `nexus/v1/remote_device_endpoints.json` | `workfort.nexus.v1.RemoteDeviceEndpointSnapshot` (file `/run/nexus/remote-devices/endpoints.json` in a VM; two leases, the second with `until_revoked` and no `expires_at`) |
| `nexus/v1/remote_device_peer_error_stale_epoch.json` | `workfort.nexus.v1.RemoteDevicePeerError` (error answer of the `/v1/peer/remote-devices/...` routes; the device was registered anew) |
| `nexus/v1/remote_device_peer_ownership_claim_request.json` | `workfort.nexus.v1.ClaimRemoteDeviceOwnershipRequest` (body of `POST /v1/peer/remote-devices/ownership/claim`; claims a device after an older registration) |
| `nexus/v1/remote_device_peer_ownership_claim_response.json` | `workfort.nexus.v1.ClaimRemoteDeviceOwnershipResponse` (answer of `POST /v1/peer/remote-devices/ownership/claim`; no `projection_revision`, it is 0) |
| `nexus/v1/remote_device_peer_ownership_renew_request.json` | `workfort.nexus.v1.RenewRemoteDeviceOwnershipRequest` (body of `POST /v1/peer/remote-devices/ownership/renew`) |
| `nexus/v1/remote_device_peer_ownership_renew_response.json` | `workfort.nexus.v1.RenewRemoteDeviceOwnershipResponse` (answer of `POST /v1/peer/remote-devices/ownership/renew`) |
| `nexus/v1/remote_device_peer_ownership_release_request.json` | `workfort.nexus.v1.ReleaseRemoteDeviceOwnershipRequest` (body of `POST /v1/peer/remote-devices/ownership/release`) |
| `nexus/v1/remote_device_peer_ownership_release_response.json` | `workfort.nexus.v1.ReleaseRemoteDeviceOwnershipResponse` (answer of `POST /v1/peer/remote-devices/ownership/release`) |
| `nexus/v1/remote_device_peer_ownership_lease_projection_request.json` | `workfort.nexus.v1.SyncRemoteDeviceLeaseProjectionRequest` (body of `POST /v1/peer/remote-devices/ownership/lease-projection`; first lease after a claim, no `expected_projection_revision`) |
| `nexus/v1/remote_device_peer_ownership_lease_projection_clear_request.json` | `workfort.nexus.v1.SyncRemoteDeviceLeaseProjectionRequest` (body of `POST /v1/peer/remote-devices/ownership/lease-projection`; the lease ended, no `lease`) |
| `nexus/v1/remote_device_peer_ownership_lease_projection_response.json` | `workfort.nexus.v1.SyncRemoteDeviceLeaseProjectionResponse` (answer of `POST /v1/peer/remote-devices/ownership/lease-projection`) |
| `nexus/v1/remote_device_peer_ownership_coverage_request.json` | `workfort.nexus.v1.RecordRemoteDeviceCoverageRequest` (body of `POST /v1/peer/remote-devices/ownership/coverage`) |
| `nexus/v1/remote_device_peer_ownership_coverage_response.json` | `workfort.nexus.v1.RecordRemoteDeviceCoverageResponse` (answer of `POST /v1/peer/remote-devices/ownership/coverage`) |
| `nexus/v1/remote_device_peer_attach_request_vm.json` | `workfort.nexus.v1.PeerAttachRemoteDeviceRequest` (body of `POST /v1/peer/remote-devices/{id}/attach`; a VM that runs as the caller, no serial and no `ttl_sec`) |
| `nexus/v1/remote_device_peer_attach_request_job.json` | `workfort.nexus.v1.PeerAttachRemoteDeviceRequest` (body of `POST /v1/peer/remote-devices/{id}/attach`; a job attempt that runs as another principal than the caller) |
| `nexus/v1/remote_device_peer_attach_response.json` | `workfort.nexus.v1.PeerAttachRemoteDeviceResponse` (answer of `POST /v1/peer/remote-devices/{id}/attach`) |
| `nexus/v1/remote_device_peer_bridge_create_request_job.json` | `workfort.nexus.v1.CreateRemoteDevicePeerBridgeRequest` (body of `POST /v1/peer/remote-devices/bridges`; attached job, `target` in place of `vm_id`) |
| `nexus/v1/remote_device_peer_bridge_update_request_job.json` | `workfort.nexus.v1.UpdateRemoteDevicePeerBridgeRequest` (body of `PATCH /v1/peer/remote-devices/bridges/{lease_id}`; attached job) |
| `nexus/v1/remote_device_peer_bridge_delete_request_job.json` | `workfort.nexus.v1.DeleteRemoteDevicePeerBridgeRequest` (body of `DELETE /v1/peer/remote-devices/bridges/{lease_id}`; attached job) |
| `nexus/v1/remote_device_peer_confirm_request_job.json` | `workfort.nexus.v1.ConfirmRemoteDevicePeerLeaseRequest` (body of `POST /v1/peer/remote-devices/leases/{lease_id}/confirm`; attached job) |
| `nexus/v1/remote_device_peer_confirm_response_committed.json` | `workfort.nexus.v1.ConfirmRemoteDevicePeerLeaseResponse` (answer of `POST /v1/peer/remote-devices/leases/{lease_id}/confirm`; the lease is committed, not only reserved) |
| `nexus/v1/remote_device_peer_stream_open_request_job.json` | `workfort.nexus.v1.RemoteDevicePeerStreamOpenRequest` (first text frame of the `/stream` WebSocket; attached job, so no `vm_id`) |
| `nexus/v1/remote_device_peer_lease_ended_request_job.json` | `workfort.nexus.v1.NotifyRemoteDevicePeerLeaseEndedRequest` (body of `DELETE /v1/peer/remote-devices/leases/{lease_id}`; attached job) |
| `nexus/v1/remote_device_peer_error_request_id_conflict.json` | `workfort.nexus.v1.RemoteDevicePeerError` (error answer of `POST /v1/peer/remote-devices/{id}/attach`; the lease of that `request_id` has ended) |
| `nexus/v1/cluster_state_snapshot_remote_devices.json` | `workfort.nexus.v1.ClusterStateSnapshot` (the nodes' own snapshot, not the answer of `GET /v1/cluster/state`; an owned device and a tombstone) |
| `nexus/v1/remote_device_register_session_only.json` | `workfort.nexus.v1.RegisterRemoteDevicesFrame` (a text frame of the `GET /v1/remote-devices/connect` WebSocket, sent by the client; a session-only device) |
| `nexus/v1/remote_device_session.json` | `workfort.nexus.v1.RemoteDevice` (a session-only device in `GET /v1/remote-devices`) |
| `nexus/v1/remote_device_session_grants.json` | `workfort.nexus.v1.RemoteDeviceSessionGrants` (answer of `GET` and `PUT /v1/remote-devices/{id}/session-grants`; an agent and a team) |
| `nexus/v1/remote_device_session_grants_empty.json` | `workfort.nexus.v1.RemoteDeviceSessionGrants` (answer of `GET` and `PUT /v1/remote-devices/{id}/session-grants`; nobody is allowed) |
| `nexus/v1/put_remote_device_session_grants_request.json` | `workfort.nexus.v1.PutRemoteDeviceSessionGrantsRequest` (body of `PUT /v1/remote-devices/{id}/session-grants`) |
| `nexus/v1/remote_device_peer_session_grants_get_request.json` | `workfort.nexus.v1.PeerGetRemoteDeviceSessionGrantsRequest` (body of `POST /v1/peer/remote-devices/{id}/session-grants/query`) |
| `nexus/v1/remote_device_peer_session_grants_put_request.json` | `workfort.nexus.v1.PeerPutRemoteDeviceSessionGrantsRequest` (body of `PUT /v1/peer/remote-devices/{id}/session-grants`) |
| `nexus/v1/remote_device_peer_session_grants_put_request_clear.json` | `workfort.nexus.v1.PeerPutRemoteDeviceSessionGrantsRequest` (body of `PUT /v1/peer/remote-devices/{id}/session-grants`; clears the list, `request` is present and empty) |
| `nexus/v1/remote_device_peer_query_response_session.json` | `workfort.nexus.v1.QueryLocalRemoteDevicesResponse` (answer of `POST /v1/peer/remote-devices/query`; two session-only devices, the second with an empty list) |
| `nexus/v1/remote_device_peer_ownership_claim_request_session.json` | `workfort.nexus.v1.ClaimRemoteDeviceOwnershipRequest` (body of `POST /v1/peer/remote-devices/ownership/claim`; a session-only device that was never registered) |
| `nexus/v1/cluster_state_snapshot_remote_device_session.json` | `workfort.nexus.v1.ClusterStateSnapshot` (the nodes' own snapshot; a session-only device) |
| `sharkfin/v1/create_channel_request.json` | `workfort.sharkfin.v1.CreateChannelRequest` (`POST /api/v1/channels`, with a display name) |
| `sharkfin/v1/create_channel_response.json` | `workfort.sharkfin.v1.CreateChannelResponse` (its answer) |
| `sharkfin/v1/channel_updated.json` | `workfort.sharkfin.v1.ChannelUpdated` (`d` of the `channel.updated` WebSocket event, with a display name) |
| `sharkfin/v1/channel_updated_no_display_name.json` | `workfort.sharkfin.v1.ChannelUpdated` (the channel has no display name: the key is left out) |
| `sharkfin/v1/card_updated.json` | `workfort.sharkfin.v1.CardUpdated` (`d` of the `card.updated` WebSocket event) |
| `sharkfin/v1/card_updated_closed.json` | `workfort.sharkfin.v1.CardUpdated` (the agent closed the card) |
| `sharkfin/v1/a2ui_card_action.json` | `workfort.sharkfin.v1.A2UICardAction` (message metadata `a2ui_card_action`) |
| `sharkfin/v1/list_channels_response.json` | `workfort.sharkfin.v1.ListChannelsResponse` (the wrapper for `GET /api/v1/channels`: a starred sub-channel and an archived channel) |
| `sharkfin/v1/update_channel_request.json` | `workfort.sharkfin.v1.UpdateChannelRequest` (`PATCH /api/v1/channels/{channel}`: `false` stays) |
| `sharkfin/v1/update_channel_request_clear.json` | `workfort.sharkfin.v1.UpdateChannelRequest` (empty `parent`: moves the channel to the top level) |
| `sharkfin/v1/set_channel_notify_request.json` | `workfort.sharkfin.v1.SetChannelNotifyRequest` (`PUT /api/v1/channels/{channel}/notify`: a level for two hours, not critical) |
| `sharkfin/v1/update_webhook_request.json` | `workfort.sharkfin.v1.UpdateWebhookRequest` (`PATCH /api/v1/webhooks/{id}`: switches to the `proto` format) |
| `sharkfin/v1/list_messages_response.json` | `workfort.sharkfin.v1.ListMessagesResponse` (WebSocket `history` reply: an answered question and a checklist) |
| `sharkfin/v1/act_on_card_request.json` | `workfort.sharkfin.v1.ActOnCardRequest` (`POST .../card-actions`, with a data model and an agreed text) |
| `sharkfin/v1/stale_card_error.json` | `workfort.sharkfin.v1.StaleCardError` (`409` of a card action or update, with the latest card) |
| `sharkfin/v1/card_revision.json` | `workfort.sharkfin.v1.CardRevision` (`GET .../card-revisions/{revision}`: an older revision) |
| `sharkfin/v1/new_message.json` | `workfort.sharkfin.v1.NewMessage` (`d` of the `message.new` WebSocket event) |
| `sharkfin/v1/socket_frame_request.json` | `workfort.sharkfin.v1.SocketFrame` (a `channel_star` request) |
| `sharkfin/v1/socket_frame_error.json` | `workfort.sharkfin.v1.SocketFrame` (an `error` answer: `ok` stays) |
| `sharkfin/v1/list_chat_identities_response.json` | `workfort.sharkfin.v1.ListChatIdentitiesResponse` (`GET /api/v1/admin/identities`: an admin and a deactivated agent) |
| `sharkfin/v1/message_seq_map.json` | `workfort.sharkfin.v1.MessageSeqMap` (`GET /api/v1/admin/seq-map`) |
| `sharkfin/v1/rewrite_message_refs_request.json` | `workfort.sharkfin.v1.RewriteMessageRefsRequest` (`POST /api/v1/admin/rewrite-refs`: `false` stays, so it writes) |
| `sharkfin/v1/get_sharkfin_policy_response.json` | `workfort.sharkfin.v1.GetSharkfinPolicyResponse` (`GET /api/v1/admin/policy`: a group without members stays) |
| `sharkfin/v1/validate_sharkfin_policy_request.json` | `workfort.sharkfin.v1.ValidateSharkfinPolicyRequest` (`POST /api/v1/admin/policy/validate`, with a test) |
| `sharkfin/v1/validate_sharkfin_policy_response.json` | `workfort.sharkfin.v1.ValidateSharkfinPolicyResponse` (its `400` answer: the test failed) |
| `sharkfin/v1/create_sharkfin_api_key_request.json` | `workfort.sharkfin.v1.CreateSharkfinApiKeyRequest` (`POST /api/v1/api-keys`) |
| `sharkfin/v1/release_message_sender_hold_request.json` | `workfort.sharkfin.v1.ReleaseMessageSenderHoldRequest` (`POST /api/v1/agent-holds/{id}/release`) |
| `sharkfin/v1/user_presence.json` | `workfort.sharkfin.v1.UserPresence` (`GET /api/v1/presence/{target}` with a handle) |
| `sharkfin/v1/my_metadata_response.json` | `workfort.sharkfin.v1.MyMetadataResponse` (`GET /api/v1/me/metadata`: an empty label stays) |
| `sharkfin/v1/reaction_wake_modes.json` | `workfort.sharkfin.v1.ReactionWakeModes` (`GET /api/v1/me/reaction-wakes`) |
| `sharkfin/v1/list_channel_watches_response.json` | `workfort.sharkfin.v1.ListChannelWatchesResponse` (the wrapper for `GET /api/v1/watches`: a level that ends, and one that doesn't) |
| `sharkfin/v1/sharkfin_health.json` | `workfort.sharkfin.v1.SharkfinHealth` (`GET /v1/health`: degraded) |
| `sharkfin/v1/get_attachment_share_response.json` | `workfort.sharkfin.v1.GetAttachmentShareResponse` (`GET /api/v1/attachments/{id}/share`: an active link) |
| `sharkfin/v1/create_attachment_share_request.json` | `workfort.sharkfin.v1.CreateAttachmentShareRequest` (`POST /api/v1/attachments/{id}/share`: replaces the link) |
| `sharkfin/v1/attachment_share_link.json` | `workfort.sharkfin.v1.AttachmentShareLink` (its answer) |
| `sharkfin/v1/attachment_share_exists_error.json` | `workfort.sharkfin.v1.AttachmentShareExistsError` (its `409` answer: the file has a link) |
| `sharkfin/v1/get_message_stats_response.json` | `workfort.sharkfin.v1.GetMessageStatsResponse` (`GET /api/v1/stats/messages?days=7`: hours without messages stay) |
| `scope/v1/sudo_approval_request.json` | `workfort.scope.v1.SudoApprovalRequestFrame` (a line of the local sudo approval socket, sent by the root service; may be approved from the notification, does not expire, wakes an agent when finished) |
| `scope/v1/sudo_approval_request_script.json` | `workfort.scope.v1.SudoApprovalRequestFrame` (a line of the local sudo approval socket, sent by the root service; a script with warnings, needs Review, expires) |
| `scope/v1/sudo_approval_request_details.json` | `workfort.scope.v1.SudoApprovalRequestFrame` (a line of the local sudo approval socket, sent by the root service; with the output of a preparation step in `details`, needs Review) |
| `scope/v1/sudo_approval_request_fort.json` | `workfort.scope.v1.SudoApprovalRequestFrame` (a line of the local sudo approval socket, sent by the root service; asked by an agent of a Fort, with `fort_requester` and a `reason`, needs Review) |
| `scope/v1/sudo_approval_answer.json` | `workfort.scope.v1.SudoApprovalAnswerFrame` (a line of the local sudo approval socket, sent by WorkFort) |
| `scope/v1/sudo_approval_resolved.json` | `workfort.scope.v1.SudoApprovalResolvedFrame` (a line of the local sudo approval socket, sent by the root service; approved) |
| `scope/v1/sudo_approval_expired.json` | `workfort.scope.v1.SudoApprovalResolvedFrame` (a line of the local sudo approval socket, sent by the root service; nobody answered, no `resolved_by`) |
| `scope/v1/sudo_approval_finished.json` | `workfort.scope.v1.SudoApprovalFinishedFrame` (a line of the local sudo approval socket, sent by the root service; the command ended with exit code 0, which stays) |
| `scope/v1/sudo_approval_finished_not_run.json` | `workfort.scope.v1.SudoApprovalFinishedFrame` (a line of the local sudo approval socket, sent by the root service; approved but not run, no `exit_code`) |
| `scope/v1/sudo_approval_finished_ack.json` | `workfort.scope.v1.SudoApprovalFinishedAckFrame` (a line of the local sudo approval socket, sent by WorkFort) |
| `scope/v1/sudo_approval_error.json` | `workfort.scope.v1.SudoApprovalErrorFrame` (a line of the local sudo approval socket, sent by the root service; a late answer) |
| `scope/v1/sudo_approval_error_unparsed.json` | `workfort.scope.v1.SudoApprovalErrorFrame` (a line of the local sudo approval socket, sent by the root service; the request bytes of a `sign` couldn't be parsed, no `id`) |
| `scope/v1/sudo_approval_device_key.json` | `workfort.scope.v1.SudoApprovalDeviceKeyFrame` (a line of the local sudo approval socket, sent by the root service on connect) |
| `scope/v1/sudo_approval_sign.json` | `workfort.scope.v1.SudoApprovalSignFrame` (a line of the local sudo approval socket, sent by WorkFort; `request` is `remote_approval_request.json` in base64, without the file's final line break) |
| `scope/v1/sudo_approval_signed.json` | `workfort.scope.v1.SudoApprovalSignedFrame` (a line of the local sudo approval socket, sent by the root service; `statement` is `remote_approval_statement.json` in base64, without the file's final line break, and `signature` is valid for the key of `sudo_approval_device_key.json`) |
| `scope/v1/remote_approval_request.json` | `workfort.scope.v1.RemoteApprovalRequest` (what an approver on another device decides on) |
| `scope/v1/remote_approval_request_details.json` | `workfort.scope.v1.RemoteApprovalRequest` (with the output of a preparation step in `details`) |
| `scope/v1/remote_approval_request_fort.json` | `workfort.scope.v1.RemoteApprovalRequest` (`version` 2: asked by an agent of a Fort, with `fort_requester` and a `reason`) |
| `scope/v1/remote_approval_statement.json` | `workfort.scope.v1.RemoteApprovalStatement` (what the approver's device signs) |
| `scope/v1/remote_job_disable_statement.json` | `workfort.scope.v1.RemoteJobDisableStatement` (what an admin's device signs to switch a fixed job off) |
| `scope/v1/sudo_approval_sign_job_off.json` | `workfort.scope.v1.SudoApprovalSignJobOffFrame` (a line of the local sudo approval socket, sent by WorkFort) |
| `scope/v1/sudo_approval_signed_job_off.json` | `workfort.scope.v1.SudoApprovalSignedFrame` (a line of the local sudo approval socket, sent by the root service; `statement` is `remote_job_disable_statement.json` in base64, without the file's final line break, `id` is its `nonce`, and `signature` is valid for a key other than that of `sudo_approval_device_key.json`) |
| `scope/v1/fixed_job_state_on.json` | `workfort.scope.v1.FixedJobState` (on; its `nonce` is the one in `remote_job_disable_statement.json`) |
| `scope/v1/fixed_job_state_off.json` | `workfort.scope.v1.FixedJobState` (the same job after it was switched off: no `enabled`, which means false, and a new `nonce`) |
| `scope/v1/fixed_job_run.json` | `workfort.scope.v1.FixedJobRun` (ended with exit code 0, which stays) |
| `scope/v1/fixed_job_run_running.json` | `workfort.scope.v1.FixedJobRun` (the same run, with the same `id`, while still running: no `result`, `finished_at` or `exit_code`) |
| `scope/v1/fixed_job_run_timed_out.json` | `workfort.scope.v1.FixedJobRun` (stopped at the time limit, no inputs, no `exit_code`) |
| `scope/v1/fixed_job_run_unknown.json` | `workfort.scope.v1.FixedJobRun` (the root service didn't see the end: no `finished_at` or `exit_code`, but not running, because `result` is there) |
| `armory/v1/catalog.json` | `workfort.armory.v1.Catalog` (`GET /catalog.json`: the documented v1 example, with slash commands and an image pinned to a digest) |
| `armory/v1/list_apps_response.json` | `workfort.armory.v1.ListAppsResponse` (`GET /api/v1/apps`, page 2) |
| `armory/v1/get_app_response.json` | `workfort.armory.v1.GetAppResponse` (`GET /api/v1/apps/{id}`) |
| `armory/v1/list_categories_response.json` | `workfort.armory.v1.ListCategoriesResponse` (`GET /api/v1/categories`) |
| `armory/v1/health_response.json` | `workfort.armory.v1.HealthResponse` (`GET /health`) |
| `armory/v1/create_submission_request.json` | `workfort.armory.v1.CreateSubmissionRequest` (`POST /api/v1/submissions`) |
| `armory/v1/update_submission_request.json` | `workfort.armory.v1.UpdateSubmissionRequest` (`PUT /api/v1/submissions/{id}`, based on revision 1) |
| `armory/v1/approve_submission_request.json` | `workfort.armory.v1.ApproveSubmissionRequest` (`POST /api/v1/admin/submissions/{id}/approve`) |
| `armory/v1/approve_submission_request_waiver.json` | `workfort.armory.v1.ApproveSubmissionRequest` (the same, with a waiver of the failed security scan) |
| `armory/v1/reject_submission_request.json` | `workfort.armory.v1.RejectSubmissionRequest` (`POST /api/v1/admin/submissions/{id}/reject`) |
| `armory/v1/delist_app_request.json` | `workfort.armory.v1.DelistAppRequest` (`POST /api/v1/admin/apps/{id}/delist`) |
| `armory/v1/transfer_app_owner_request.json` | `workfort.armory.v1.TransferAppOwnerRequest` (`POST /api/v1/admin/apps/{id}/transfer-owner`) |
| `armory/v1/add_admin_request.json` | `workfort.armory.v1.AddAdminRequest` (`POST /api/v1/admin/admins`) |
| `armory/v1/block_publisher_request.json` | `workfort.armory.v1.BlockPublisherRequest` (`POST /api/v1/admin/blocked-publishers`) |
| `armory/v1/submission_response_pending.json` | `workfort.armory.v1.SubmissionResponse` (revision 2, waiting for review) |
| `armory/v1/submission_response_rejected.json` | `workfort.armory.v1.SubmissionResponse` (revision 2, rejected with a `review_note`) |
| `armory/v1/me_response.json` | `workfort.armory.v1.MeResponse` (`GET /api/v1/me`, signed in as an admin who is not blocked: no `is_blocked`, which means false) |
| `armory/v1/me_response_signed_out.json` | `workfort.armory.v1.MeResponse` (`GET /api/v1/me`, signed out: an empty object, because `authenticated` is false) |
| `armory/v1/list_my_submissions_response.json` | `workfort.armory.v1.ListMySubmissionsResponse` (`GET /api/v1/submissions/mine`) |
| `armory/v1/upload_icon_response.json` | `workfort.armory.v1.UploadIconResponse` (`POST /api/v1/icons`) |
| `armory/v1/list_admin_submissions_response.json` | `workfort.armory.v1.ListAdminSubmissionsResponse` (`GET /api/v1/admin/submissions`: an update with a warning, and a new app without `published_app`) |
| `armory/v1/get_admin_submission_response.json` | `workfort.armory.v1.GetAdminSubmissionResponse` (`GET /api/v1/admin/submissions/{id}`: an update, with the published app to compare with and a failed security scan) |
| `armory/v1/list_admins_response.json` | `workfort.armory.v1.ListAdminsResponse` (`GET /api/v1/admin/admins`: an admin from the configuration and one added later) |
| `armory/v1/list_blocked_publishers_response.json` | `workfort.armory.v1.ListBlockedPublishersResponse` (`GET /api/v1/admin/blocked-publishers`) |
| `armory/v1/list_audit_log_response.json` | `workfort.armory.v1.ListAuditLogResponse` (`GET /api/v1/admin/audit-log`) |
| `armory/v1/problem.json` | `workfort.common.v1.Problem` (an invalid submission: one error about a field and one without `location`) |
| `armory/v1/problem_minimal.json` | `workfort.common.v1.Problem` (signed out: no `code` or `errors`) |

For `policy/v1`, `<base>` is the path the service advertises in
`capability_base_paths` (for example `/v1/policy/shared`), and `<manage>` is
Hive's `/v1/policy`.

The `card_updated*.json` and `a2ui_card_action.json` samples are what Sharkfin
sends, so their `int64` IDs are JSON numbers. Don't regenerate them.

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
