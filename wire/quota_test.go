package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	allotv1 "github.com/Work-Fort/Proto/gen/go/workfort/allot/v1"
)

// quotaSamples are the bodies of Allot's quota API.
func quotaSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"allot/v1/list_pools_response_estimated.json": &allotv1.ListPoolsResponse{
			At: 1797809994014, FreshForSeconds: 21600, Recommended: proto.String("example/team-main"),
			Pools: []*allotv1.QuotaPool{
				{
					Id: "example/team-main", Provider: "example", Account: "team-main",
					Headroom: proto.Float64(62.5), Tightest: "weekly",
					UpdatedAt: 1797809934014, AgeSeconds: 60, Fresh: true,
					Windows: []*allotv1.QuotaWindow{{
						Window: "weekly", Percent: proto.Float64(37.5), Remaining: proto.Float64(62.5),
						ResetsAt: proto.Int64(1797998400000), At: 1797809934014,
						Label: "Weekly", ShortLabel: "7d", Primary: true, Active: true,
					}},
				},
				{
					Id: "example/team-capped", Provider: "example", Account: "team-capped",
					Headroom: proto.Float64(75.5), Tightest: "weekly",
					UpdatedAt: 1797809934014, AgeSeconds: 60, Fresh: true,
					Windows: []*allotv1.QuotaWindow{{
						Window: "weekly", Percent: proto.Float64(24.5), Remaining: proto.Float64(75.5),
						At: 1797809934014, Label: "Weekly", ShortLabel: "7d", Primary: true, Active: true,
						Tokens: proto.Int64(245000), Estimated: true,
					}},
				},
			},
		},
	}
}

func TestQuotaWindowReadsAllotBodies(t *testing.T) {
	var capped allotv1.QuotaWindow
	decodeReencode(t,
		`{"window":"weekly","percent":25,"remaining":75,"tokens":250000,"estimated":true}`,
		&capped,
		`{"window":"weekly","percent":25,"remaining":75,"tokens":"250000","estimated":true}`)
	if !capped.GetEstimated() {
		t.Error("estimated = false, want true")
	}

	// Without a cap the percentages stay unknown; false and absent mean the same.
	var uncapped allotv1.QuotaWindow
	decodeReencode(t,
		`{"window":"weekly","percent":null,"remaining":null,"tokens":250000,"estimated":false}`,
		&uncapped,
		`{"window":"weekly","tokens":"250000"}`)
	if uncapped.Percent != nil || uncapped.Remaining != nil {
		t.Errorf("percent and remaining must be absent: %v", &uncapped)
	}
}
