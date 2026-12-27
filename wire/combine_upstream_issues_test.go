package wire_test

import (
	"testing"
	"time"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
)

// combineUpstreamIssueSamples are bodies of Combine's upstream issue endpoints.
func combineUpstreamIssueSamples() map[string]proto.Message {
	at := timestamppb.New(firedAt)
	later := timestamppb.New(firedAt.Add(time.Hour))
	const url = "https://example.com/acme/sample/issues/12"
	comment := &combinev1.UpstreamIssueComment{
		Id: 9007199254740993, Author: "bob", Body: "Fixed in v1.2.0", Url: url + "#issuecomment-9007199254740993", CreatedAt: later, UpdatedAt: later,
	}
	return map[string]proto.Message{
		"combine/v1/list_upstream_issues_response.json": &combinev1.ListUpstreamIssuesResponse{
			Repo: "sample", Upstream: "github.com/acme/sample", NextCursor: "c2",
			Issues: []*combinev1.UpstreamIssue{
				{
					Number: 13, Title: "Crash on start", Body: "Steps to reproduce", State: "open", StateReason: "reopened", Author: "alice",
					Labels: []string{"bug"}, Assignees: []string{"bob"}, Url: "https://example.com/acme/sample/issues/13", CommentsCount: 2, CreatedAt: at, UpdatedAt: later,
				},
				{Number: 11, Title: "Add a setting", State: "open", Author: "carol", Url: "https://example.com/acme/sample/issues/11", CreatedAt: at, UpdatedAt: at},
			},
		},
		"combine/v1/upstream_issue.json": &combinev1.UpstreamIssue{
			Number: 12, Title: "Wrong total", Body: "The total is off by one", State: "closed", StateReason: "completed", Author: "alice",
			Labels: []string{"bug", "ui"}, Assignees: []string{"bob"}, Url: url, CommentsCount: 1, CreatedAt: at, UpdatedAt: later, ClosedAt: later,
			Comments: []*combinev1.UpstreamIssueComment{comment},
		},
		"combine/v1/upstream_issue_comment.json":         comment,
		"combine/v1/comment_upstream_issue_request.json": &combinev1.CommentUpstreamIssueRequest{Body: "Which version?"},
		"combine/v1/close_upstream_issue_request.json": &combinev1.CloseUpstreamIssueRequest{
			Comment: "Fixed in v1.2.0", Reason: "completed", OnBehalfOf: "alice",
		},
		"combine/v1/reopen_upstream_issue_request.json": &combinev1.ReopenUpstreamIssueRequest{
			Comment: "Still happens in v1.2.1", OnBehalfOf: "alice",
		},
	}
}

// Every field under its agreed JSON name, with numbers as a plain JSON writer
// sends them. Unknown keys fail, so a misspelled field cannot pass.
func TestCombineUpstreamIssueBodies(t *testing.T) {
	const times = `"created_at":"2026-12-24T04:00:00Z","updated_at":"2026-12-24T05:00:00Z"`
	const commentRest = `"author":"a","body":"b","url":"u",` + times + `}`
	const issueRest = `"title":"t","body":"b","state":"closed","state_reason":"not_planned","author":"a","labels":["l"],"assignees":["s"],"url":"u","comments_count":1,` +
		times + `,"closed_at":"2026-12-24T05:00:00Z","comments":[{"id":`

	for _, c := range []struct {
		name, body string
		msg        proto.Message
		want       string // Empty: same as body.
	}{
		{"issue", `{"number":7,` + issueRest + `3,` + commentRest + `]}`, &combinev1.UpstreamIssue{}, `{"number":"7",` + issueRest + `"3",` + commentRest + `]}`},
		{"list", `{"repo":"r","upstream":"u","issues":[{"number":7}],"next_cursor":"c"}`, &combinev1.ListUpstreamIssuesResponse{},
			`{"repo":"r","upstream":"u","issues":[{"number":"7"}],"next_cursor":"c"}`},
		{"comment", `{"id":3,` + commentRest, &combinev1.UpstreamIssueComment{}, `{"id":"3",` + commentRest},
		{"comment request", `{"body":"b"}`, &combinev1.CommentUpstreamIssueRequest{}, ""},
		{"close", `{"comment":"c","reason":"not_planned","on_behalf_of":"o"}`, &combinev1.CloseUpstreamIssueRequest{}, ""},
		{"close, nothing set", `{}`, &combinev1.CloseUpstreamIssueRequest{}, ""},
		{"reopen", `{"comment":"c","on_behalf_of":"o"}`, &combinev1.ReopenUpstreamIssueRequest{}, ""},
		{"reopen, nothing set", `{}`, &combinev1.ReopenUpstreamIssueRequest{}, ""},
	} {
		t.Run(c.name, func(t *testing.T) {
			if err := protojson.Unmarshal([]byte(c.body), c.msg.ProtoReflect().New().Interface()); err != nil {
				t.Fatalf("a key without a field: %v", err)
			}
			if c.want == "" {
				c.want = c.body
			}
			decodeReencode(t, c.body, c.msg, c.want)
		})
	}
}
