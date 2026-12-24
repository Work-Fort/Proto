package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
)

// autoSwitchSamples are bodies of Hive's list of agents with auto switch on.
func autoSwitchSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"hive/v1/list_auto_switch_agents_response.json": &hivev1.ListAutoSwitchAgentsResponse{Agents: []*hivev1.AutoSwitchAgent{
			{
				Id: "agt_1", Name: "docs-lead", Account: "main", Model: "model-a", Switching: true,
				Accounts: []*hivev1.AutoSwitchTarget{
					{Account: "main", Model: "model-a", Usable: proto.Bool(true), Reason: "already on main with model-a"},
					{Account: "spare", Usable: proto.Bool(false), Reason: `unknown account "spare"`},
				},
			},
			{
				Id: "agt_2", Name: "web-lead", Account: "by-hand", Model: "model-b", OffList: true,
				Accounts: []*hivev1.AutoSwitchTarget{{Account: "main", Model: "model-a", Usable: proto.Bool(true)}},
			},
		}},
		"hive/v1/list_auto_switch_agents_response_empty.json": &hivev1.ListAutoSwitchAgentsResponse{},
	}
}

func TestHiveAutoSwitchAgentsReadsHiveBodies(t *testing.T) {
	// Hive always writes every key but reason, and its REST layer adds a
	// $schema link.
	var list hivev1.ListAutoSwitchAgentsResponse
	decodeReencode(t,
		`{"$schema":"https://hive.example/schemas/AutoSwitchAgentsOutputBody.json","agents":[`+
			`{"id":"agt_1","name":"docs-lead","account":"by-hand","model":"model-b","switching":true,"off_list":true,"accounts":[{"account":"main","model":"model-a","usable":true},{"account":"spare","model":"","usable":false,"reason":"not mounted"}]},`+
			`{"id":"agt_2","name":"web-lead","account":"main","model":"model-a","switching":false,"off_list":false,"accounts":[]}]}`,
		&list,
		`{"agents":[`+
			`{"id":"agt_1","name":"docs-lead","account":"by-hand","model":"model-b","switching":true,"off_list":true,"accounts":[{"account":"main","model":"model-a","usable":true},{"account":"spare","usable":false,"reason":"not mounted"}]},`+
			`{"id":"agt_2","name":"web-lead","account":"main","model":"model-a"}]}`)

	// A Hive from before off_list.
	var old hivev1.ListAutoSwitchAgentsResponse
	decodeReencode(t, `{"agents":[{"id":"agt_1","switching":false}]}`, &old, `{"agents":[{"id":"agt_1"}]}`)
	if old.GetAgents()[0].GetOffList() {
		t.Error("a missing off_list must mean false")
	}

	// An older Hive that doesn't send usable: unset, not false.
	var noUsable hivev1.ListAutoSwitchAgentsResponse
	decodeReencode(t, `{"agents":[{"id":"agt_1","accounts":[{"account":"main"}]}]}`, &noUsable,
		`{"agents":[{"id":"agt_1","accounts":[{"account":"main"}]}]}`)
	if noUsable.GetAgents()[0].GetAccounts()[0].Usable != nil {
		t.Error("a missing usable must stay unset")
	}

	var none hivev1.ListAutoSwitchAgentsResponse
	decodeReencode(t, `{"agents":[]}`, &none, `{}`)
}
