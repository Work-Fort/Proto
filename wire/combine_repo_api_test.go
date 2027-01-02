package wire_test

import (
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	"github.com/Work-Fort/Proto/wire"
)

const searchedSha = "044005971c8b880429ec10f5ed87a73f3e4b713a"

// combineRepoSamples are bodies of Combine's repository, pull request, CI,
// forge, upstream and webhook endpoints.
func combineRepoSamples() map[string]proto.Message {
	list := func(v ...any) *structpb.ListValue {
		l, err := structpb.NewList(v)
		if err != nil {
			panic(err)
		}
		return l
	}
	at := timestamppb.New(firedAt)
	commit := &combinev1.RepoCommit{
		Sha: "00ff", ShortSha: "00ff", Message: "Add a file\n", Author: "Alice", AuthorEmail: "alice@example.com", Date: at, Parents: []string{"00ee"},
	}
	return map[string]proto.Message{
		"combine/v1/import_repo_response.json": &combinev1.ImportRepoResponse{
			Repo: &combinev1.Repo{
				Name: "sample", Description: "Sample", ProjectName: "demo", Private: true,
				UpstreamUrl: "https://example.com/acme/sample.git", UpstreamPublicBranches: []string{"main"}, UpstreamPublicTags: []string{"v*"},
				UpstreamSyncMode: "auto", UpstreamLastSyncAt: at, UpstreamLastSyncStatus: "ok",
				AllowSquashMerge: true, AllowMergeCommit: true, CreatedAt: at, UpdatedAt: at,
			},
			Sync: &combinev1.SyncUpstreamResponse{
				Repo: "sample", UpstreamUrl: "https://example.com/acme/sample.git",
				Branches: []*combinev1.RefSyncChange{{Ref: "refs/heads/main", Action: "created", OldOid: "0000", NewOid: "00ff"}},
			},
		},
		"combine/v1/update_repo_upstream_request.json": &combinev1.UpdateRepoUpstreamRequest{
			PublicBranches: list("main", "release/*"), PublicTags: list(), SyncMode: proto.String("manual"), AllowTrunkPush: proto.Bool(false),
		},
		"combine/v1/patch_upstream_pull_request_request.json": &combinev1.PatchUpstreamPullRequestRequest{
			Base: proto.String("main"), Body: proto.String(""), OnBehalfOf: "alice",
		},
		"combine/v1/compare_refs_response.json": &combinev1.CompareRefsResponse{
			BaseRef: "main", HeadRef: "feat/a", Mode: "three_dot", BaseSha: "00ee", HeadSha: "00ff", MergeBaseSha: "00dd", TotalCommits: 1,
			Commits: []*combinev1.RepoCommit{commit},
			Diff: &combinev1.RepoDiff{
				BaseSha: "00ee", HeadSha: "00ff", MergeBaseSha: "00dd", Truncated: true, TotalFiles: 2,
				Files: []*combinev1.DiffFile{
					{Path: "a.txt", OldPath: "b.txt", Status: "renamed", Additions: 1, Deletions: 1, OldSha: "01", NewSha: "02", Hunks: []*combinev1.DiffHunk{{
						Header: "@@ -1,2 +1,2 @@", OldStart: 1, OldLines: 2, NewStart: 1, NewLines: 2,
						Lines: []*combinev1.DiffLine{
							{Type: "context", OldLine: 1, NewLine: 1, Content: "one"},
							{Type: "del", OldLine: 2, Content: "two"},
							{Type: "add", NewLine: 2, Content: "three"},
						},
					}}},
					{Path: "big.txt", Status: "added", IsTruncated: true, Additions: 90000},
				},
			},
		},
		"combine/v1/list_repo_paths_response.json": &combinev1.ListRepoPathsResponse{
			Ref: "main", CommitSha: "00ff", Paths: []string{"README.md", "docs/read me.md"}, Truncated: true,
		},
		"combine/v1/list_repo_paths_response_empty.json": &combinev1.ListRepoPathsResponse{Ref: "main", CommitSha: "00ff"},
		"combine/v1/search_revision_response.json": &combinev1.SearchRevisionResponse{
			RepoId: "repo_1", CommitSha: searchedSha, NextPageToken: "page_2",
			Matches: []*combinev1.RevisionSearchMatch{
				{Path: "docs/read me.md", PathBytes: []byte("docs/read me.md"), LineNumber: 12, Line: "Say hello to the reader."},
				{Path: "caf\ufffd.txt", PathBytes: []byte("caf\xe9.txt"), LineNumber: 1, Line: "hello"},
			},
		},
		"combine/v1/search_revision_response_empty.json":     &combinev1.SearchRevisionResponse{RepoId: "repo_1", CommitSha: searchedSha},
		"combine/v1/search_revision_response_truncated.json": &combinev1.SearchRevisionResponse{RepoId: "repo_1", CommitSha: searchedSha, Truncated: true},
		"combine/v1/list_pull_requests_response.json": &combinev1.ListPullRequestsResponse{PullRequests: []*combinev1.PullRequest{{
			Number: 7, Title: "Add a file", SourceBranch: "feat/a", TargetBranch: "main", Status: "open",
			Author: &combinev1.UserRef{Id: "usr_1", Username: "alice"}, CreatedAt: at, UpdatedAt: at, BaseSha: "00ee", HeadSha: "00ff",
			Repo: "sample", ReviewState: "approved", CiState: "pending",
		}}},
		"combine/v1/submit_pull_request_review_request.json": &combinev1.SubmitPullRequestReviewRequest{
			State: "changes_requested", Body: "One question", Comments: []*combinev1.NewReviewComment{{Path: "a.txt", Line: 2, Body: "Why?"}},
		},
		"combine/v1/dispatch_ci_workflow_request.json": &combinev1.DispatchCiWorkflowRequest{
			Ref: "main", Inputs: &structpb.Struct{Fields: map[string]*structpb.Value{"debug": structpb.NewBoolValue(true), "version": structpb.NewStringValue("1.10")}},
		},
		"combine/v1/set_forge_desired_request.json": &combinev1.SetForgeDesiredRequest{
			Settings: &combinev1.ForgeDesiredSettings{
				Settings: &combinev1.ForgeRepoSettings{Description: proto.String(""), Topics: list(), MergeMethods: []string{"merge", "squash"}, DeleteBranchOnMerge: proto.Bool(false)},
				BranchRules: list(map[string]any{
					"name": "protect-trunk", "targets": []any{"~DEFAULT_BRANCH"}, "required_approvals": 0, "required_status_checks": []any{},
					"bypass_actors": []any{map[string]any{"type": "app", "id": "42", "mode": "always"}},
				}),
			},
			Note: "Protect trunk",
		},
		"combine/v1/forge_diff.json": &combinev1.ForgeDiff{
			Repo: "sample", DesiredRevision: 3, CheckedAt: at, Forge: "github", Upstream: "github.com/acme/sample",
			LastReport: &combinev1.ForgeDriftReport{CheckedAt: at, DesiredRevision: 3, Drifted: 1},
			Entries: []*combinev1.ForgeDiffEntry{
				{Path: "settings.topics", Status: "match", Desired: structpb.NewListValue(list("a")), Live: structpb.NewListValue(list("a"))},
				{Path: "branch_rules[protect-trunk].block_deletion", Status: "differs", Desired: structpb.NewBoolValue(true), Live: structpb.NewBoolValue(false)},
			},
			Drifted: 1,
		},
		"combine/v1/repo_webhook.json": &combinev1.RepoWebhook{
			Id: 5, Url: "https://example.com/hook", Events: []string{"push", "pull_request_merged"}, ContentType: "json", Format: "standard", Active: true, CreatedAt: at, UpdatedAt: at,
		},
		"combine/v1/clean_up_web_bundles_response.json": &combinev1.CleanUpWebBundlesResponse{
			DryRun: true, KeepUnpromoted: 5, FreedBytes: 2048,
			Removed: []*combinev1.RemovedWebBundle{{ProjectId: "prj_1", AppId: "app", Digest: "00ff", UploadedAt: at, FreedBytes: 2048}},
		},
	}
}

// Every body as Combine's hand-written structs write or read it today. Unknown
// keys fail, so a misspelled field cannot pass.
func TestCombineRepoBodies(t *testing.T) {
	const at = `"2026-12-24T04:00:00Z"`
	const times = `"created_at":` + at + `,"updated_at":` + at
	const upstream = `"public_branches":["main"],"public_tags":["v*"],"sync_mode":"auto","allow_trunk_push":true,"allow_trunk_force_push":true,"upstream_events":true,"release_workflow":"Release"`
	const repo = `"name":"r","description":"d","project_name":"p","private":true,"mirror":true,"hidden":true,"upstream_url":"u","upstream_public_branches":["b"],"upstream_public_tags":["t"],"upstream_sync_mode":"off","upstream_allow_trunk_push":true,"upstream_last_sync_at":` + at + `,"upstream_last_sync_status":"error","upstream_last_sync_error":"e","upstream_events":true,"allow_squash_merge":true,"allow_merge_commit":true,"allow_rebase_merge":true,` + times + `,"upstream_allow_trunk_force_push":true,"default_branch":"main","http_url":"https://combine.example/r.git","ssh_url":"ssh://combine.example:23231/r.git"`
	const sync = `{"repo":"r","upstream_url":"u","dry_run":true,"branches":[{"ref":"refs/heads/a","action":"conflict","old_oid":"01","new_oid":"02","reason":"diverged"}],"tags":[{"ref":"refs/tags/v1","action":"created","old_oid":"00","new_oid":"02"}]}`
	const commit = `{"sha":"00ff","short_sha":"00","message":"m","author":"a","author_email":"a@example.com","date":` + at + `,"parents":["00ee"]}`
	const diff = `{"base_sha":"01","head_sha":"02","merge_base_sha":"03","truncated":true,"total_files":2,"files":[{"path":"a","old_path":"b","status":"renamed","is_binary":true,"is_truncated":true,"additions":1,"deletions":2,"old_sha":"01","new_sha":"02","hunks":[{"header":"@@","old_start":1,"old_lines":2,"new_start":3,"new_lines":4,"lines":[{"type":"context","old_line":1,"new_line":3,"content":"c"}]}]}]}`
	const comment = `"path":"a","line":2,"side":"left","body":"b"`
	const settings = `{"default_branch":"main","description":"","homepage":"h","topics":[],"merge_methods":["merge"],"delete_branch_on_merge":false,"unknown":["topics"]}`
	const rule = `{"name":"n","targets":["~ALL"],"require_pull_request":false,"required_approvals":0,"required_status_checks":[],"block_force_push":true,"block_deletion":false,"linear_history":true,"bypass_actors":[{"id":"1","mode":"always","type":"app"}],"unknown":["targets"],"unmodeled":["github:update"]}`
	const desired = `{"settings":` + settings + `,"branch_rules":[]}`

	for _, c := range []struct {
		name, today string
		msg         proto.Message
		want        string // Empty: as today.
	}{
		{"repo", `{` + repo + `}`, &combinev1.Repo{}, ""},
		{"repo, nothing set", `{"name":"r","description":"","project_name":"","private":false,"mirror":false,"hidden":false,"upstream_events":false,"allow_squash_merge":false,"allow_merge_commit":true,"allow_rebase_merge":false,` + times + `}`, &combinev1.Repo{},
			`{"name":"r","allow_merge_commit":true,` + times + `}`},
		{"repo create", `{"name":"r","description":"d","private":true,"project_name":"p","upstream":"acme/r",` + upstream + `}`, &combinev1.CreateRepoRequest{}, ""},
		{"repo import", `{"name":"r","upstream_url":"u","description":"d","project_name":"p","private":true,"hidden":true,` + upstream + `}`, &combinev1.ImportRepoRequest{}, ""},
		{"repo import answer", `{"repo":{` + repo + `},"sync":` + sync + `}`, &combinev1.ImportRepoResponse{}, ""},
		{"repo update, cleared", `{"description":"","private":false,"hidden":false,"project_name":"","allow_squash_merge":false,"allow_merge_commit":false,"allow_rebase_merge":false}`, &combinev1.UpdateRepoRequest{}, ""},
		{"repo update, nothing", `{}`, &combinev1.UpdateRepoRequest{}, ""},

		{"upstream", `{"repo":"r","upstream_url":"u","public_branches":["b"],"public_tags":["t"],"sync_mode":"manual","allow_trunk_push":true,"last_sync_at":` + at + `,"last_sync_status":"ok","last_sync_error":"e","allow_trunk_force_push":true,"upstream_events":true,"release_workflow":"w","event_sources":[{"source":"s","status":"ok","error":"e","last_poll_at":` + at + `,"last_success_at":` + at + `}]}`,
			&combinev1.RepoUpstream{}, ""},
		{"upstream update, cleared", `{"upstream_url":"","public_branches":[],"public_tags":[],"sync_mode":"","allow_trunk_push":false,"allow_trunk_force_push":false,"upstream_events":false,"release_workflow":""}`, &combinev1.UpdateRepoUpstreamRequest{}, ""},
		{"upstream update, null lists", `{"public_branches":null,"public_tags":null}`, &combinev1.UpdateRepoUpstreamRequest{}, `{}`},
		{"sync request", `{"dry_run":true}`, &combinev1.SyncUpstreamRequest{}, ""},
		{"sync conflict", `{"error":"e","sync":` + sync + `}`, &combinev1.SyncUpstreamConflict{}, ""},
		{"unpublish", `{"upstream_branch":"b","expected_sha":"00ff","dry_run":true}`, &combinev1.UnpublishBranchRequest{}, ""},
		{"unpublish answer", `{"repo":"r","upstream_branch":"b","upstream_url":"u","commit":"00ff","dry_run":true,"deleted":true,"already_gone":true}`, &combinev1.UnpublishBranchResponse{}, ""},
		{"upstream pull request patch", `{"base":"main","title":"t","body":"b","on_behalf_of":"o"}`, &combinev1.PatchUpstreamPullRequestRequest{}, ""},
		{"upstream pull request patch, body cleared", `{"body":""}`, &combinev1.PatchUpstreamPullRequestRequest{}, ""},
		{"upstream pull request patch, nothing", `{}`, &combinev1.PatchUpstreamPullRequestRequest{}, ""},

		{"branch", `{"name":"main","sha":"00ff","is_default":true}`, &combinev1.RepoBranch{}, ""},
		{"tag", `{"name":"v1","sha":"00ff"}`, &combinev1.RepoTag{}, ""},
		{"commits", `{"ref":"main","page":2,"limit":30,"has_more":true,"commits":[` + commit + `]}`, &combinev1.ListRepoCommitsResponse{}, ""},
		{"commit", `{"commit":` + commit + `,"diff":` + diff + `}`, &combinev1.GetRepoCommitResponse{}, ""},
		{"compare", `{"base_ref":"a","head_ref":"b","mode":"two_dot","base_sha":"01","head_sha":"02","merge_base_sha":"03","total_commits":300,"commits":[` + commit + `],"diff":` + diff + `}`, &combinev1.CompareRefsResponse{}, ""},
		{"file lines", `{"ref":"main","resolved_sha":"00ff","path":"a","total_lines":9,"is_binary":true,"eof":true,"lines":[{"line":1,"content":"c","truncated":true}]}`, &combinev1.ListFileLinesResponse{}, ""},
		{"paths", `{"ref":"main","commit_sha":"00ff","paths":["README.md","docs/a.md"],"truncated":true}`, &combinev1.ListRepoPathsResponse{}, ""},
		{"paths, all listed", `{"ref":"main","commit_sha":"00ff","paths":["README.md"],"truncated":false}`, &combinev1.ListRepoPathsResponse{}, `{"ref":"main","commit_sha":"00ff","paths":["README.md"]}`},
		{"paths, no match", `{"ref":"main","commit_sha":"00ff","paths":[],"truncated":false}`, &combinev1.ListRepoPathsResponse{}, `{"ref":"main","commit_sha":"00ff"}`},

		{"pull request of all", `{"repo":"r","number":7,"title":"t","body":"b","source_branch":"s","target_branch":"m","status":"open","author":{"id":"u","username":"n"},` + times + `,"base_sha":"01","head_sha":"02","review_state":"commented","ci_state":"failing"}`, &combinev1.PullRequest{},
			`{"number":"7","title":"t","body":"b","source_branch":"s","target_branch":"m","status":"open","author":{"id":"u","username":"n"},` + times + `,"base_sha":"01","head_sha":"02","repo":"r","review_state":"commented","ci_state":"failing"}`},
		{"pull request commit", `{"sha":"00ff","message":"m","author":"a","date":` + at + `}`, &combinev1.RepoCommit{}, ""},
		{"pull request file", `{"filename":"a","old_path":"b","additions":1,"deletions":2,"status":"renamed","is_binary":true,"is_truncated":true}`, &combinev1.PullRequestFile{}, ""},
		{"merge", `{"merge_method":"squash","message":"m"}`, &combinev1.MergePullRequestRequest{}, ""},
		{"review submit", `{"state":"approved","body":"b","comments":[{` + comment + `}]}`, &combinev1.SubmitPullRequestReviewRequest{}, ""},
		{"review", `{"id":3,"author":{"id":"u","username":"n"},"state":"approved","body":"b","comments":[{"id":4,` + comment + `,"created_at":` + at + `}],"created_at":` + at + `}`, &combinev1.PullRequestReview{},
			`{"id":"3","author":{"id":"u","username":"n"},"state":"approved","body":"b","comments":[{"id":"4",` + comment + `,"created_at":` + at + `}],"created_at":` + at + `}`},

		{"ci cancel", `{"repo":"r","run_id":9,"force":true}`, &combinev1.CancelCiRunResponse{}, `{"repo":"r","run_id":"9","force":true}`},
		{"ci rerun", `{"repo":"r","run_id":9,"head_sha":"00ff","reruns":1,"max_reruns":3}`, &combinev1.RerunFailedCiJobsResponse{}, `{"repo":"r","run_id":"9","head_sha":"00ff","reruns":1,"max_reruns":3}`},
		{"ci rerun limit", `{"error":"e","reruns":3,"max_reruns":3}`, &combinev1.CiRerunLimitError{}, ""},
		{"ci dispatch", `{"ref":"main","inputs":{"a":"1.10","b":2,"c":false}}`, &combinev1.DispatchCiWorkflowRequest{}, ""},
		{"ci dispatch answer", `{"repo":"r","workflow":"w.yml","ref":"main","run_id":9,"html_url":"h","note":"n"}`, &combinev1.DispatchCiWorkflowResponse{}, `{"repo":"r","workflow":"w.yml","ref":"main","run_id":"9","html_url":"h","note":"n"}`},

		{"forge state", `{"forge":"github","repo":{"host":"h","owner":"o","name":"n"},"settings":` + settings + `,"branch_rules":[` + rule + `],"unknown":["branch_rules"],"fetched_at":` + at + `}`, &combinev1.ForgeState{}, ""},
		{"forge bypass actor", `{"type":"role","id":"5","mode":"pull_request"}`, &combinev1.ForgeBypassActor{}, ""},
		{"forge desired", `{"repo":"r","revision":3,"settings":` + desired + `,"created_by":"a","note":"n","created_at":` + at + `}`, &combinev1.ForgeDesired{},
			`{"repo":"r","revision":"3","settings":` + desired + `,"created_by":"a","note":"n","created_at":` + at + `}`},
		{"forge desired, rules not managed", `{"branch_rules":null}`, &combinev1.ForgeDesiredSettings{}, `{}`},
		{"forge desired set", `{"settings":` + desired + `,"note":"n","allow_lockout":true}`, &combinev1.SetForgeDesiredRequest{}, ""},
		{"forge history", `{"revisions":[{"repo":"r","revision":3}]}`, &combinev1.ListForgeDesiredResponse{}, `{"revisions":[{"repo":"r","revision":"3"}]}`},
		{"forge diff", `{"repo":"r","desired_revision":3,"checked_at":` + at + `,"forge":"github","upstream":"u","last_report":{"checked_at":` + at + `,"desired_revision":2,"drifted":1,"unknown":2,"error":"e"},"entries":[{"path":"p","status":"differs","desired":false,"live":2}],"drifted":1,"unknown":2}`, &combinev1.ForgeDiff{},
			`{"repo":"r","desired_revision":"3","checked_at":` + at + `,"forge":"github","upstream":"u","last_report":{"checked_at":` + at + `,"desired_revision":"2","drifted":1,"unknown":2,"error":"e"},"entries":[{"path":"p","status":"differs","desired":false,"live":2}],"drifted":1,"unknown":2}`},

		{"webhook", `{"id":5,"url":"u","events":["push"],"content_type":"form","format":"legacy","active":true,` + times + `}`, &combinev1.RepoWebhook{}, `{"id":"5","url":"u","events":["push"],"content_type":"form","format":"legacy","active":true,` + times + `}`},
		{"webhook create", `{"url":"u","events":["push"],"content_type":"json","format":"standard","active":false}`, &combinev1.CreateRepoWebhookRequest{}, ""},
		{"webhook update, cleared", `{"url":"","events":[],"content_type":"","format":"","active":false}`, &combinev1.UpdateRepoWebhookRequest{}, ""},
		{"webhook update, nothing", `{}`, &combinev1.UpdateRepoWebhookRequest{}, ""},
		{"redeliver", `{"delivery_id":"a","redelivered_from":"b","success":true,"response_status":204,"error":"e"}`, &combinev1.RedeliverWebhookResponse{}, ""},
		{"redeliver failed", `{"sent":1,"skipped":2,"failed":3,"remaining":4,"error":"e"}`, &combinev1.RedeliverFailedWebhooksResponse{}, ""},

		{"bundle cleanup", `{"dry_run":true,"keep_unpromoted":5,"freed_bytes":7,"removed":[{"project_id":"p","app_id":"a","digest":"00","uploaded_at":` + at + `,"freed_bytes":7}]}`, &combinev1.CleanUpWebBundlesResponse{},
			`{"dry_run":true,"keep_unpromoted":5,"freed_bytes":"7","removed":[{"project_id":"p","app_id":"a","digest":"00","uploaded_at":` + at + `,"freed_bytes":"7"}]}`},
	} {
		t.Run(c.name, func(t *testing.T) {
			if err := protojson.Unmarshal([]byte(c.today), c.msg.ProtoReflect().New().Interface()); err != nil {
				t.Fatalf("a key without a field: %v", err)
			}
			if c.want == "" {
				c.want = c.today
			}
			decodeReencode(t, c.today, c.msg, c.want)
		})
	}
}

// The elements of the desired rules, which are a ListValue, are ForgeBranchRule.
func TestForgeDesiredRulesAreBranchRules(t *testing.T) {
	req := combineRepoSamples()["combine/v1/set_forge_desired_request.json"].(*combinev1.SetForgeDesiredRequest)
	for _, v := range req.Settings.BranchRules.Values {
		raw, err := wire.Marshal(v)
		if err != nil {
			t.Fatal(err)
		}
		rule := &combinev1.ForgeBranchRule{}
		if err := protojson.Unmarshal(raw, rule); err != nil {
			t.Fatal(err)
		}
		if rule.Name != "protect-trunk" || rule.RequiredApprovals == nil || rule.RequiredStatusChecks == nil || len(rule.BypassActors.GetValues()) != 1 {
			t.Errorf("rule = %v", rule)
		}
	}
}

func TestCombineRepoSampleRoundTrip(t *testing.T) {
	for name, want := range combineRepoSamples() {
		raw, err := wire.Marshal(want)
		if err != nil {
			t.Fatal(err)
		}
		got := want.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, got); err != nil || !proto.Equal(got, want) {
			t.Errorf("%s: err %v, got %v", name, err, got)
		}
	}
}
