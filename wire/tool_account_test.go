package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
)

// toolAccountSamples are the bodies of Hive's tool accounts, grants and
// bindings.
func toolAccountSamples() map[string]proto.Message {
	source := func(ref string) *hivev1.ToolCredentialSource {
		return &hivev1.ToolCredentialSource{Kind: "file", Ref: ref}
	}
	const search, tickets = "tac_0011223344556677", "tac_8899aabbccddeeff"
	return map[string]proto.Message{
		"hive/v1/create_tool_account_request.json": &hivev1.ToolAccount{
			Tool: "web-search.example", Name: "research-search", Description: "Search for the research agents",
			CredentialSource: source("research-search"),
		},
		"hive/v1/tool_account.json": &hivev1.ToolAccount{
			Id: search, Tool: "web-search.example", Name: "research-search", Description: "Search for the research agents",
			CredentialSource: source("research-search"),
			CreatedAt:        timestamppb.New(firedAt), UpdatedAt: timestamppb.New(firedAt),
		},
		"hive/v1/tool_grant.json": &hivev1.ToolGrant{
			ToolAccountId: search, AgentId: "agt_1", GrantedBy: "kaz", GrantedAt: timestamppb.New(firedAt),
		},
		"hive/v1/list_tool_bindings_response.json": &hivev1.ListToolBindingsResponse{Bindings: []*hivev1.ToolBinding{
			{Tool: "ticket-tracker.example", ToolAccountId: tickets, CredentialSource: source("team-tickets")},
			{Tool: "web-search.example", ToolAccountId: search, CredentialSource: source("research-search")},
		}},
		"hive/v1/list_tool_bindings_response_empty.json": &hivev1.ListToolBindingsResponse{},
	}
}

func TestHiveToolAccountReadsHiveBodies(t *testing.T) {
	// Hive always writes description and bindings, and its REST layer adds a
	// $schema link.
	var account hivev1.ToolAccount
	decodeReencode(t,
		`{"$schema":"https://hive.example/schemas/ToolAccountResponse.json","id":"tac_0011223344556677","tool":"web-search.example","name":"research-search","description":"","credential_source":{"kind":"file","ref":"research-search"},"created_at":"2026-12-22T10:00:00.5Z","updated_at":"2026-12-22T10:00:00.5Z"}`,
		&account,
		`{"id":"tac_0011223344556677","tool":"web-search.example","name":"research-search","credential_source":{"kind":"file","ref":"research-search"},"created_at":"2026-12-22T10:00:00.500Z","updated_at":"2026-12-22T10:00:00.500Z"}`)

	var none hivev1.ListToolBindingsResponse
	decodeReencode(t, `{"bindings":[]}`, &none, `{}`)
}
