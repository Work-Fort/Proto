package wire_test

import (
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
)

// networkPolicySamples are Pylon network access policy bodies. The policy
// names are the ones the route samples use in Access.policy_ref.
func networkPolicySamples() map[string]proto.Message {
	created := timestamppb.New(firedAt)
	updated := timestamppb.New(firedAt.Add(time.Minute))

	// The bare address in the request comes back as a /32.
	stored := &pylonv1.NetworkPolicy{
		Name:        "pol_data_clients",
		SourceCidrs: []string{"10.20.0.0/16", "10.0.0.5/32"},
		Revision:    1,
		CreatedAt:   created,
		UpdatedAt:   created,
	}
	lab := &pylonv1.NetworkPolicy{
		Name:        "pol_lab_networks",
		SourceCidrs: []string{"192.168.40.0/24", "fd00:40::/64"},
		Revision:    3,
		CreatedAt:   created,
		UpdatedAt:   updated,
	}
	changed := proto.Clone(stored).(*pylonv1.NetworkPolicy)
	changed.SourceCidrs = []string{"10.20.0.0/16", "fd00:20::/64"}
	changed.Revision = 2
	changed.UpdatedAt = updated

	return map[string]proto.Message{
		"pylon/v1/create_network_policy_request.json": &pylonv1.CreateNetworkPolicyRequest{Policy: &pylonv1.NetworkPolicy{
			Name: "pol_data_clients", SourceCidrs: []string{"10.20.0.0/16", "10.0.0.5"},
		}},
		"pylon/v1/create_network_policy_response.json": &pylonv1.CreateNetworkPolicyResponse{Policy: stored},
		"pylon/v1/list_network_policies_response.json": &pylonv1.ListNetworkPoliciesResponse{
			Policies: []*pylonv1.NetworkPolicy{stored, lab}, NextPageToken: "p2",
		},
		"pylon/v1/update_network_policy_request.json": &pylonv1.UpdateNetworkPolicyRequest{
			Name: "pol_data_clients", SourceCidrs: changed.SourceCidrs, BaseRevision: 1,
		},
		"pylon/v1/update_network_policy_response.json": &pylonv1.UpdateNetworkPolicyResponse{Policy: changed},
		"pylon/v1/network_policy_error_invalid_policy.json": &pylonv1.NetworkPolicyError{
			Code: "invalid_policy", Message: "10.20.0.0/40 isn't a valid IP address or CIDR.", Field: "policy.source_cidrs[0]",
		},
	}
}
