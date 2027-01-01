package wire_test

import (
	"os"
	"path/filepath"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/durationpb"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	policyv1 "github.com/Work-Fort/Proto/gen/go/workfort/policy/v1"
	"github.com/Work-Fort/Proto/wire"
)

// Samples in ../samples are JSON generated from the Proto types with wire, for
// readers without generated bindings (Scope's Android parser tests,
// #workfort#1996). Regenerate them with:
//
//	UPDATE_SAMPLES=1 go test ./wire -run TestSamples
func sampleMessages(t *testing.T) map[string]proto.Message {
	t.Helper()
	sound := "urgent"
	criticalSound := "critical"
	diagram := "graph TD; dev-->review"
	meta, err := structpb.NewStruct(map[string]any{"seq": "1234"})
	if err != nil {
		t.Fatal(err)
	}
	samples := map[string]proto.Message{
		"common/v1/notification.json": &commonv1.Notification{
			Id:          "98765",
			Channel:     "flow",
			ChannelUuid: "0b7e1a52-2c1d-4c39-9d0e-3f5f2f6c1a10",
			ChannelType: "public",
			From:        "flow-lead",
			FromType:    "agent",
			Title:       "#flow",
			Body:        "@kaz the release is out",
			Urgency:     "active",
			Route:       "/sharkfin?channel=flow&seq=1234",
			SentAt:      timestamppb.New(firedAt),
			Metadata:    meta,
			Sound:       &sound,
		},
		"common/v1/notification_minimal.json": &commonv1.Notification{
			Id:      "98766",
			Channel: "general",
			From:    "kaz",
			Body:    "hello",
			Urgency: "passive",
			SentAt:  timestamppb.New(firedAt),
		},
		"common/v1/notification_critical.json": &commonv1.Notification{
			Id:      "98767",
			Channel: "general",
			From:    "kaz",
			Body:    "approval needed before the deadline",
			Urgency: "critical",
			SentAt:  timestamppb.New(firedAt),
			Sound:   &criticalSound,
		},
		"common/v1/notification_dismissed.json": &commonv1.NotificationDismissed{
			Type:    "dismiss",
			Channel: "flow",
			UpToId:  "98765",
		},
		"common/v1/resolve_refs_response.json": &commonv1.ResolveRefsResponse{
			Refs: map[string]*commonv1.EntityRef{
				"wi_6450fabc": {
					Id: "wi_6450fabc", Kind: "work_item", Title: "Add the missing shared types",
					Url: "/flow/items/wi_6450fabc", Status: "In progress", Subtitle: "proto-sdlc",
					Tone: "info", Diagram: &diagram,
				},
				"doc_0011223344556677": {
					Id: "doc_0011223344556677", Kind: "memory_doc", Title: "Bounded execution",
					Url: "/hive/memory/doc_0011223344556677", Status: "team",
				},
			},
		},
		"common/v1/resolve_refs_response_empty.json": &commonv1.ResolveRefsResponse{},
	}
	for name, msg := range workerEnrollmentSamples() {
		samples[name] = msg
	}
	for name, msg := range commandSamples() {
		samples[name] = msg
	}
	for name, msg := range policySamples(t) {
		samples[name] = msg
	}
	for name, msg := range webBundleSamples() {
		samples[name] = msg
	}
	for name, msg := range gameLaunchSamples() {
		samples[name] = msg
	}
	for name, msg := range routeSamples() {
		samples[name] = msg
	}
	for name, msg := range endpointSamples() {
		samples[name] = msg
	}
	for name, msg := range networkPolicySamples() {
		samples[name] = msg
	}
	for name, msg := range telemetrySamples() {
		samples[name] = msg
	}
	for name, msg := range certificateSettingsSamples() {
		samples[name] = msg
	}
	for name, msg := range browserCheckSamples() {
		samples[name] = msg
	}
	for name, msg := range settingsSamples() {
		samples[name] = msg
	}
	for name, msg := range combineSettingsSamples() {
		samples[name] = msg
	}
	for name, msg := range combineRepoSamples() {
		samples[name] = msg
	}
	for name, msg := range combineUpstreamIssueSamples() {
		samples[name] = msg
	}
	for name, msg := range combinePolicySamples() {
		samples[name] = msg
	}
	for name, msg := range sharkfinClientSamples() {
		samples[name] = msg
	}
	for name, msg := range sharkfinAdminSamples() {
		samples[name] = msg
	}
	for name, msg := range sharkfinShareStatsSamples() {
		samples[name] = msg
	}
	for name, msg := range pylonAdminSamples() {
		samples[name] = msg
	}
	for name, msg := range appAccessSamples() {
		samples[name] = msg
	}
	for name, msg := range arcadeSamples() {
		samples[name] = msg
	}
	for name, msg := range appStateSamples() {
		samples[name] = msg
	}
	for name, msg := range itemDecisionSamples() {
		samples[name] = msg
	}
	for name, msg := range flowClientSamples() {
		samples[name] = msg
	}
	for name, msg := range hiveDocumentSamples() {
		samples[name] = msg
	}
	for name, msg := range hiveSettingsSamples() {
		samples[name] = msg
	}
	for name, msg := range hiveClientSamples() {
		samples[name] = msg
	}
	for name, msg := range nexusAdminSamples() {
		samples[name] = msg
	}
	for name, msg := range nexusVmDaemonSamples() {
		samples[name] = msg
	}
	for name, msg := range nexusSchedulerSamples() {
		samples[name] = msg
	}
	for name, msg := range remoteDeviceTunnelSamples() {
		samples[name] = msg
	}
	for name, msg := range remoteDevicePeerSamples() {
		samples[name] = msg
	}
	for name, msg := range remoteDeviceEndpointSamples() {
		samples[name] = msg
	}
	for name, msg := range sudoApprovalSamples() {
		samples[name] = msg
	}
	for name, msg := range remoteApprovalSamples() {
		samples[name] = msg
	}
	for name, msg := range remoteJobSamples() {
		samples[name] = msg
	}
	for name, msg := range signedDecisionSamples() {
		samples[name] = msg
	}
	for name, msg := range itemAttachmentSamples() {
		samples[name] = msg
	}
	for name, msg := range runtimeAgentSamples() {
		samples[name] = msg
	}
	for name, msg := range workerJobSamples() {
		samples[name] = msg
	}
	for name, msg := range workerToolVMSamples() {
		samples[name] = msg
	}
	for name, msg := range itemSearchSamples() {
		samples[name] = msg
	}
	for name, msg := range itemGateSamples() {
		samples[name] = msg
	}
	for name, msg := range notificationStreamSamples() {
		samples[name] = msg
	}
	for name, msg := range ceremonySamples() {
		samples[name] = msg
	}
	for name, msg := range ceremonyOriginSamples() {
		samples[name] = msg
	}
	for name, msg := range certificateRenewalDescriptorSamples() {
		samples[name] = msg
	}
	for name, msg := range armorySamples() {
		samples[name] = msg
	}
	for name, msg := range preferencesSamples() {
		samples[name] = msg
	}
	for name, msg := range holdSamples() {
		samples[name] = msg
	}
	for name, msg := range hostedServiceSamples() {
		samples[name] = msg
	}
	for name, msg := range runtimeImageSamples() {
		samples[name] = msg
	}
	for name, msg := range toolAccountSamples() {
		samples[name] = msg
	}
	for name, msg := range autoSwitchSamples() {
		samples[name] = msg
	}
	for name, msg := range routingSamples() {
		samples[name] = msg
	}
	for name, msg := range quotaSamples() {
		samples[name] = msg
	}
	for name, msg := range cloudSamples() {
		samples[name] = msg
	}
	for name, msg := range channelSamples() {
		samples[name] = msg
	}
	// Not cardSamples: those files are what Sharkfin sends (card_test.go).
	for name, msg := range webSearchSamples() {
		samples[name] = msg
	}
	return samples
}

// policySamples are the workfort.policy.v1 bodies Scope's permission editor
// reads (docs/policy-v1.md), shaped like Combine's policy.
func policySamples(t *testing.T) map[string]proto.Message {
	t.Helper()
	// Document keys that aren't grants, shaped like Nexus's.
	settings, err := structpb.NewStruct(map[string]any{
		"acls":   []any{map[string]any{"action": "accept", "src": []any{"group:leads"}, "methods": []any{"GET"}, "paths": []any{"/v1/vms"}}},
		"limits": map[string]any{"group:leads": map[string]any{"memory": "16GiB"}},
	})
	if err != nil {
		t.Fatal(err)
	}
	rev := func(n int64) *int64 { return &n }
	principal := "flow-lead"
	revision := &policyv1.PolicyRevision{
		Revision:  42,
		Sha256:    "9f2c1e0b7d6a5c4b3a29180716253443526170819a8b7c6d5e4f30211203f4e5",
		CreatedBy: "kaz",
		Note:      "Leads may push release branches",
		CreatedAt: timestamppb.New(firedAt),
	}
	policy := &policyv1.Policy{
		Groups: []*policyv1.Group{
			{Name: "leads", Members: []string{"flow-lead", "combine-lead"}},
		},
		BundleAssignments: []*policyv1.BundleAssignment{
			{Id: "everyone-reads", Bundle: "reader", Principals: []string{"*"}},
			{Id: "flow-team-writes", Bundle: "writer", Principals: []string{"team:flow"},
				Scope: map[string]string{"repo": "flow*"}},
		},
		Rules: []*policyv1.Rule{
			{Id: "leads-release", Principals: []string{"group:leads"},
				Description: "Leads push and merge on release branches of every repository",
				Grants: []*policyv1.Grant{
					{Permission: "combine:repo:write", Scope: map[string]string{"branch": "release/*"}},
					{Permission: "combine:pr:merge"},
				}},
			{Id: "kaz-policy", Principals: []string{"kaz"},
				Grants: []*policyv1.Grant{{Permission: "combine:policy:admin"}}},
		},
		Tests: []*policyv1.AssertionTest{
			{Name: "leads cannot push master", Principal: "flow-lead",
				Resource: map[string]string{"repo": "proto", "branch": "master"},
				Allow:    []string{"combine:repo:read"}, Deny: []string{"combine:repo:write"}},
		},
	}
	releaseRule := &policyv1.GrantSource{Kind: "rule", Rule: "leads-release", MatchedPrincipal: "group:leads",
		Grant: &policyv1.Grant{Permission: "combine:repo:write", Scope: map[string]string{"branch": "release/*"}}}
	flowBundle := &policyv1.GrantSource{Kind: "bundle", Bundle: "writer", BundleAssignment: "flow-team-writes", MatchedPrincipal: "team:flow",
		Grant: &policyv1.Grant{Permission: "*:repo:write"}, AssignmentScope: map[string]string{"repo": "flow*"}}
	actForUserRule := &policyv1.Rule{Id: "pylon-acts-for-users", Principals: []string{"pylon"},
		Description: "Pylon opens bundles for the signed-in user",
		Grants:      []*policyv1.Grant{{Permission: "combine:bundle:act-for-user"}}}
	return map[string]proto.Message{
		"policy/v1/capabilities.json": &policyv1.ListCapabilitiesResponse{
			Service: "combine",
			Capabilities: []*policyv1.Capability{
				{Name: "combine:repo:read", Label: "Read repositories",
					Description: "Clone and fetch repositories and browse them in the web UI.",
					Aliases:     []string{"repo:read"}, ScopeKeys: []string{"repo"}, Category: "Repositories"},
				{Name: "combine:repo:write", Label: "Push to repositories",
					Description: "Push commits and create or delete branches and tags.",
					Aliases:     []string{"repo:write"}, ScopeKeys: []string{"repo", "branch"}, Category: "Repositories"},
				{Name: "combine:repo:forge_admin", Label: "Manage forge settings",
					Description: "Change a repository's settings on its upstream forge (GitHub).",
					Aliases:     []string{"repo:forge_admin"}, Privileged: true, ScopeKeys: []string{"repo"}, Category: "Repositories"},
				{Name: "combine:bundle:act-for-user", Label: "Act for a user on bundles",
					Description: "Read bundles as another user. Never included in \"*\": a rule must name it.",
					Aliases:     []string{"bundle:act-for-user"}, Privileged: true, ExplicitOnly: true, Category: "Bundles"},
				{Name: "combine:policy:admin", Label: "Administer permissions",
					Description: "Replace the permission policy and roll it back.",
					Aliases:     []string{"policy:admin"}, Privileged: true, Category: "Permissions"},
			},
			ScopeKeys: []*policyv1.ScopeKey{
				{Key: "repo", Label: "Repository", Description: "Repository name pattern.",
					ValueSyntax: "glob", Examples: []string{"proto", "flow*", "*"}},
				{Key: "branch", Label: "Branch", Description: "Branch name pattern.",
					ValueSyntax: "glob", Examples: []string{"master", "release/*"}},
			},
		},
		// No shared bundles: the explicit false is sent.
		"policy/v1/capabilities_bundles_unsupported.json": &policyv1.ListCapabilitiesResponse{
			Service: "allot",
			Capabilities: []*policyv1.Capability{
				{Name: "allot:usage:read", Label: "Read usage",
					Description: "See token usage and remaining quota.",
					Aliases:     []string{"usage:read"}, Category: "Usage"},
			},
			BundlesSupported: proto.Bool(false),
		},
		"policy/v1/get_policy_response.json": &policyv1.GetPolicyResponse{
			Snapshot: &policyv1.PolicySnapshot{
				Revision: revision,
				Policy:   policy,
				Hujson:   "{\n  // Leads push release branches.\n  \"groups\": {\"leads\": [\"flow-lead\", \"combine-lead\"]},\n}\n",
			},
			CanReplace: true,
		},
		// The caller may read but not save (can_replace absent).
		"policy/v1/get_policy_response_service_settings.json": &policyv1.GetPolicyResponse{
			Snapshot: &policyv1.PolicySnapshot{
				Revision: &policyv1.PolicyRevision{Revision: 7, CreatedBy: "kaz", CreatedAt: timestamppb.New(firedAt)},
				Policy: &policyv1.Policy{
					Rules: []*policyv1.Rule{{Id: "leads-launch", Principals: []string{"group:leads"},
						Grants: []*policyv1.Grant{{Permission: "nexus:vm:launch"}}}},
					ServiceSettings: settings,
				},
			},
		},
		"policy/v1/validate_policy_response_comments_dropped.json": &policyv1.ValidatePolicyResponse{
			Report: &policyv1.ValidationReport{Valid: true, CommentsDropped: 3},
		},
		"policy/v1/replace_policy_request.json": &policyv1.ReplacePolicyRequest{
			Draft:        &policyv1.PolicyDraft{Source: &policyv1.PolicyDraft_Policy{Policy: policy}},
			BaseRevision: rev(41),
			Note:         "Leads may push release branches",
		},
		"policy/v1/replace_policy_response_rejected.json": &policyv1.ReplacePolicyResponse{
			Report: &policyv1.ValidationReport{
				Issues: []*policyv1.ValidationIssue{
					{Severity: "error", Code: "privileged_scoped", Path: "rules[0].grants[1]",
						Message: "combine:policy:admin is privileged, has no scope keys and must not be scoped"},
					{Severity: "warning", Code: "alias", Path: "rules[1].grants[0].permission",
						Message: "repo:write is an alias of combine:repo:write"},
				},
				Tests: []*policyv1.AssertionResult{
					{TestIndex: 0, TestName: "leads cannot push master", Principal: "flow-lead",
						Resource:   map[string]string{"repo": "proto", "branch": "master"},
						Permission: "combine:repo:write", Allowed: true,
						Sources: []*policyv1.GrantSource{{Kind: "rule", Rule: "rules[1]",
							MatchedPrincipal: "group:leads",
							Grant:            &policyv1.Grant{Permission: "repo:write"}}}},
				},
			},
		},
		"policy/v1/eval_request.json": &policyv1.EvalPolicyRequest{
			Principal:  &principal,
			Permission: "combine:repo:write",
			Resource:   map[string]string{"repo": "flow", "branch": "release/1.2"},
		},
		"policy/v1/eval_response.json": &policyv1.EvalPolicyResponse{
			Permission: "combine:repo:write",
			Resource:   map[string]string{"repo": "flow", "branch": "release/1.2"},
			Revision:   rev(42),
			Decisions: []*policyv1.EvalDecision{
				{Principal: "flow-lead", Permission: "combine:repo:write", Allowed: true, Sources: []*policyv1.GrantSource{
					{Kind: "rule", Rule: "leads-release", MatchedPrincipal: "group:leads",
						Grant: &policyv1.Grant{Permission: "combine:repo:write", Scope: map[string]string{"branch": "release/*"}}},
					{Kind: "bundle", Bundle: "writer", BundleAssignment: "flow-team-writes", MatchedPrincipal: "team:flow",
						Grant: &policyv1.Grant{Permission: "*:repo:write"}, AssignmentScope: map[string]string{"repo": "flow*"}},
				}},
			},
		},
		"policy/v1/eval_response_denied.json": &policyv1.EvalPolicyResponse{
			Permission: "combine:policy:admin",
			Revision:   rev(42),
			Decisions:  []*policyv1.EvalDecision{{Principal: "flow-lead", Permission: "combine:policy:admin", DeniedReason: "no_grant"}},
		},
		// No principal in the request; the service can't list team:flow.
		"policy/v1/eval_response_who_may.json": &policyv1.EvalPolicyResponse{
			Permission: "combine:repo:write",
			Resource:   map[string]string{"repo": "flow", "branch": "master"},
			Revision:   rev(42),
			Decisions: []*policyv1.EvalDecision{
				{Principal: "team:flow", Permission: "combine:repo:write", Allowed: true, Sources: []*policyv1.GrantSource{
					{Kind: "bundle", Bundle: "writer", BundleAssignment: "hive:flow-team-writes", MatchedPrincipal: "team:flow",
						Grant: &policyv1.Grant{Permission: "*:repo:write"}, AssignmentScope: map[string]string{"repo": "flow*"}},
				}},
			},
		},
		// The same grant must not authorize a concrete principal.
		"policy/v1/eval_response_team_unknown.json": &policyv1.EvalPolicyResponse{
			Permission: "combine:repo:write",
			Resource:   map[string]string{"repo": "flow", "branch": "master"},
			Revision:   rev(42),
			Decisions:  []*policyv1.EvalDecision{{Principal: "flow-dev", Permission: "combine:repo:write", DeniedReason: "team_membership_unknown"}},
		},
		// Rules that name privileged permissions: one narrowed by its own scope
		// key, one explicit-only.
		"policy/v1/get_policy_response_privileged_rules.json": &policyv1.GetPolicyResponse{
			Snapshot: &policyv1.PolicySnapshot{
				Revision: &policyv1.PolicyRevision{Revision: 44, CreatedBy: "kaz", CreatedAt: timestamppb.New(firedAt)},
				Policy: &policyv1.Policy{
					Rules: []*policyv1.Rule{
						{Id: "flow-forge", Principals: []string{"flow-lead"},
							Description: "Manage the forge settings of Flow's repositories",
							Grants: []*policyv1.Grant{{Permission: "combine:repo:forge_admin",
								Scope: map[string]string{"repo": "flow*"}}}},
						actForUserRule,
					},
				},
			},
			CanReplace: true,
		},
		// "Who may do X" for an explicit-only permission: only the rule that
		// names it, never a holder of "*".
		"policy/v1/eval_response_who_may_explicit_only.json": &policyv1.EvalPolicyResponse{
			Permission: "combine:bundle:act-for-user",
			Revision:   rev(44),
			Decisions: []*policyv1.EvalDecision{
				{Principal: "pylon", Permission: "combine:bundle:act-for-user", Allowed: true, Sources: []*policyv1.GrantSource{
					{Kind: "rule", Rule: actForUserRule.GetId(), MatchedPrincipal: "pylon", Grant: actForUserRule.GetGrants()[0]},
				}},
			},
			Total: proto.Uint32(1),
		},
		// The bare "*": everything in Combine, privileged permissions included
		// and explicit-only ones excluded.
		"policy/v1/get_policy_response_bare_wildcard.json": &policyv1.GetPolicyResponse{
			Snapshot: &policyv1.PolicySnapshot{
				Revision: &policyv1.PolicyRevision{Revision: 43, CreatedBy: "kaz", CreatedAt: timestamppb.New(firedAt)},
				Policy: &policyv1.Policy{
					Rules: []*policyv1.Rule{{Id: "kaz-everything", Principals: []string{"kaz"},
						Description: "Everything in Combine, including privileged permissions, except explicit-only ones",
						Grants:      []*policyv1.Grant{{Permission: "*"}}}},
				},
			},
			CanReplace: true,
		},
		// "Who may do X", filtered and paged: page 2 of 3.
		"policy/v1/eval_request_who_may_page.json": &policyv1.EvalPolicyRequest{
			Permission:     "combine:repo:write",
			Resource:       map[string]string{"repo": "flow", "branch": "release/1.2"},
			Limit:          proto.Uint32(2),
			PageToken:      proto.String("r42.2"),
			PrincipalQuery: proto.String("LEAD"),
		},
		"policy/v1/eval_response_who_may_page.json": &policyv1.EvalPolicyResponse{
			Permission: "combine:repo:write",
			Resource:   map[string]string{"repo": "flow", "branch": "release/1.2"},
			Revision:   rev(42),
			Decisions: []*policyv1.EvalDecision{
				{Principal: "combine-lead", Permission: "combine:repo:write", Allowed: true, Sources: []*policyv1.GrantSource{releaseRule}},
				{Principal: "flow-lead", Permission: "combine:repo:write", Allowed: true, Sources: []*policyv1.GrantSource{releaseRule, flowBundle}},
			},
			NextPageToken: proto.String("r42.4"),
			Total:         proto.Uint32(5),
		},
		// "Everything this person can do" on one resource: a decision for each
		// permission in capabilities.json.
		"policy/v1/eval_request_person.json": &policyv1.EvalPolicyRequest{
			Principal: &principal,
			Resource:  map[string]string{"repo": "flow", "branch": "master"},
		},
		"policy/v1/eval_response_person.json": &policyv1.EvalPolicyResponse{
			Resource: map[string]string{"repo": "flow", "branch": "master"},
			Revision: rev(42),
			Decisions: []*policyv1.EvalDecision{
				{Principal: "flow-lead", Permission: "combine:repo:read", Allowed: true, Sources: []*policyv1.GrantSource{
					{Kind: "bundle", Bundle: "reader", BundleAssignment: "everyone-reads", MatchedPrincipal: "*",
						Grant: &policyv1.Grant{Permission: "*:*:read"}},
				}},
				{Principal: "flow-lead", Permission: "combine:repo:write", Allowed: true, Sources: []*policyv1.GrantSource{flowBundle}},
				{Principal: "flow-lead", Permission: "combine:repo:forge_admin", DeniedReason: "no_grant"},
				{Principal: "flow-lead", Permission: "combine:bundle:act-for-user", DeniedReason: "no_grant"},
				{Principal: "flow-lead", Permission: "combine:policy:admin", DeniedReason: "no_grant"},
			},
		},
		// "Anywhere": no resource, every grant with its scope.
		"policy/v1/eval_request_anywhere.json": &policyv1.EvalPolicyRequest{
			Principal: &principal, Permission: "combine:repo:write", Anywhere: true,
		},
		"policy/v1/eval_response_anywhere.json": &policyv1.EvalPolicyResponse{
			Permission: "combine:repo:write",
			Revision:   rev(42),
			Decisions: []*policyv1.EvalDecision{
				{Principal: "flow-lead", Permission: "combine:repo:write", Allowed: true,
					Sources: []*policyv1.GrantSource{releaseRule, flowBundle}},
			},
		},
		"policy/v1/list_policy_revisions_response.json": &policyv1.ListPolicyRevisionsResponse{
			Revisions: []*policyv1.PolicyRevision{
				revision,
				{Revision: 41, Sha256: "0f1e2d3c4b5a69788796a5b4c3d2e1f00112233445566778899aabbccddeeff0",
					CreatedBy: "kaz", Note: "Roll back to 39", CreatedAt: timestamppb.New(firedAt.Add(-time.Hour)),
					RolledBackFrom: rev(39)},
			},
			NextBefore: rev(41),
		},
		"policy/v1/rollback_policy_request.json": &policyv1.RollbackPolicyRequest{
			Revision: 39, BaseRevision: rev(42), Note: "Undo the release-branch change",
		},
		"policy/v1/list_bundles_response.json": &policyv1.ListBundlesResponse{
			Version: "bv-17",
			MaxAge:  durationpb.New(15 * time.Minute),
			Bundles: []*policyv1.Bundle{
				{Name: "reader", Label: "Read everything", Description: "Read access in every service, except privileged permissions.",
					Grants: []*policyv1.Grant{{Permission: "*:*:read"}}},
				{Name: "writer", Label: "Write repositories and work items",
					Grants: []*policyv1.Grant{{Permission: "*:repo:write"}, {Permission: "flow:item:write"}}},
				{Name: "policy-admins", Label: "Administer permissions", Privileged: true,
					Grants: []*policyv1.Grant{{Permission: "*:policy:admin"}}},
			},
			Assignments: []*policyv1.BundleAssignment{
				{Id: "flow-team-writes", Bundle: "writer", Principals: []string{"team:flow"},
					Scope: map[string]string{"repo": "flow*"}},
				// A role assignment, expanded to the role's holders.
				{Id: "role-policy-admins", Bundle: "policy-admins", Principals: []string{"kaz", "workfort-lead"},
					Description: "Role policy-admin"},
			},
			Revision: 12,
		},
		// GET <manage>/bundles for a caller with policy:manage but not
		// policy:admin: the privileged bundle can't be saved.
		"policy/v1/list_bundles_response_editor.json": &policyv1.ListBundlesResponse{
			Bundles: []*policyv1.Bundle{
				{Name: "writer", Label: "Write repositories and work items", CanReplace: true,
					Grants: []*policyv1.Grant{{Permission: "*:repo:write"}, {Permission: "flow:item:write"}}},
				{Name: "policy-admins", Label: "Administer permissions", Privileged: true,
					Grants: []*policyv1.Grant{{Permission: "*:policy:admin"}}},
			},
			Revision: 12, CanCreate: true,
		},
		"policy/v1/get_bundle_response.json": &policyv1.GetBundleResponse{
			Name: "writer", Label: "Write repositories and work items",
			Grants:     []*policyv1.Grant{{Permission: "*:repo:write"}, {Permission: "flow:item:write"}},
			CanReplace: true, Revision: 12,
		},
		"policy/v1/update_bundle_request.json": &policyv1.UpdateBundleRequest{
			Name: "writer", Label: "Write repositories and work items",
			Grants:       []*policyv1.Grant{{Permission: "*:repo:write"}},
			BaseRevision: rev(12),
		},
		"policy/v1/list_bundle_assignments_response.json": &policyv1.ListBundleAssignmentsResponse{
			Assignments: []*policyv1.BundleAssignment{
				{Id: "flow-team-writes", Bundle: "writer", Principals: []string{"team:flow"},
					Scope: map[string]string{"repo": "flow*"}},
				// As saved: the role is not expanded.
				{Id: "role-policy-admins", Bundle: "policy-admins", Principals: []string{"role:policy-admin"}},
			},
			Revision: 12,
		},
		"policy/v1/create_bundle_assignment_request.json": &policyv1.CreateBundleAssignmentRequest{
			Id: "hive-team-writes", Bundle: "writer", Principals: []string{"team:hive"},
			Scope: map[string]string{"repo": "hive*"}, BaseRevision: rev(12),
		},
	}
}

func TestSamplesUpToDate(t *testing.T) {
	update := os.Getenv("UPDATE_SAMPLES") != ""
	for name, msg := range sampleMessages(t) {
		raw, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		want := append(raw, '\n')
		path := filepath.Join("..", "samples", filepath.FromSlash(name))
		if update {
			if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(path, want, 0o644); err != nil {
				t.Fatal(err)
			}
			continue
		}
		got, err := os.ReadFile(path)
		if err != nil {
			t.Fatalf("%s: %v (run UPDATE_SAMPLES=1 go test ./wire -run TestSamples)", name, err)
		}
		if string(got) != string(want) {
			t.Errorf("samples/%s is out of date (run UPDATE_SAMPLES=1 go test ./wire -run TestSamples):\n got %s\nwant %s", name, got, want)
		}
		// Every sample must decode back to the same message.
		back := msg.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(got, back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(msg, back) {
			t.Errorf("samples/%s does not round-trip", name)
		}
	}
}
