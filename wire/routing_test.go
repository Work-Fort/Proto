package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
)

// routingSamples are the bodies of Hive's profile candidates.
func routingSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"hive/v1/resolve_candidates_response.json": &hivev1.ResolveCandidatesResponse{
			AgentId: "agt_1", CanonicalModel: "example-model", Strategy: "headroom",
			AvoidColdStart: proto.Bool(false),
			Candidates: []*hivev1.RoutingCandidate{
				{
					Id: "cand_1", Tier: "subscription", CredentialSource: "auth_share",
					Allot: &hivev1.CandidateQuota{Provider: "example", Account: "team-main", Group: "weekly"},
					Profile: &hivev1.ProfileRef{
						Account: "team-main", AccountKind: "subscription", Provider: "example",
						Model: "example-model", CredentialRef: "team-main",
					},
					CredentialShare: "team-main-auth",
				},
				{
					Id: "cand_2", Tier: "overflow", CredentialSource: "secret",
					Allot: &hivev1.CandidateQuota{Provider: "example", Account: "team-api"},
					Profile: &hivev1.ProfileRef{
						Account: "team-api", AccountKind: "api", Provider: "example",
						Model: "example-model", CredentialRef: "team-api-key",
					},
				},
			},
		},
	}
}

func TestHiveCandidateReadsHiveBodies(t *testing.T) {
	var share hivev1.RoutingCandidate
	decodeReencode(t,
		`{"id":"cand_1","credential_source":"auth_share","credential_share":"team-main-auth"}`,
		&share,
		`{"id":"cand_1","credential_source":"auth_share","credential_share":"team-main-auth"}`)
	if share.GetCredentialShare() != "team-main-auth" {
		t.Errorf("credential_share = %q", share.GetCredentialShare())
	}

	// An empty share and an absent one mean the same.
	var secret hivev1.RoutingCandidate
	decodeReencode(t,
		`{"id":"cand_2","credential_source":"secret","credential_share":""}`,
		&secret,
		`{"id":"cand_2","credential_source":"secret"}`)
}
