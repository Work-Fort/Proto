package wire_test

import (
	"cmp"
	"encoding/json"
	"maps"
	"os"
	"reflect"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	"github.com/Work-Fort/Proto/wire"
)

type orgMemoryGrant struct {
	Capability string `json:"capability"`
	Team       string `json:"team"`
}

type orgMemoryCaller struct {
	Kind        string           `json:"kind"`
	AccessState string           `json:"access_state"`
	Primary     string           `json:"primary"`
	Secondary   []string         `json:"secondary"`
	Grants      []orgMemoryGrant `json:"grants"`
	KeyScopes   []string         `json:"key_scopes"`
}

type orgMemoryTeam struct {
	Name      string `json:"name"`
	Memory    string `json:"memory"`
	OrgMemory string `json:"org_memory"`
}

type orgMemoryDocument struct {
	ID     string `json:"id"`
	Level  string `json:"level"`
	Load   string `json:"load"`
	Tokens int64  `json:"tokens"`
}

// orgMemoryAgent has the fields of an agent that UpdateAgentRequest always sets.
type orgMemoryAgent struct {
	Name    string `json:"name"`
	TeamID  string `json:"team_id"`
	Model   string `json:"model"`
	Runtime string `json:"runtime"`
}

type orgMemoryMove struct {
	ID         string              `json:"id"`
	Policy     bool                `json:"policy"`
	Teams      map[string]string   `json:"teams"`
	Authority  map[string][]string `json:"authority"`
	ReadBefore *struct {
		TeamID string            `json:"team_id"`
		Teams  map[string]string `json:"teams"`
	} `json:"read_before"`
	Before orgMemoryAgent  `json:"before"`
	Body   json.RawMessage `json:"body"`
	Status int             `json:"status"`
	After  orgMemoryAgent  `json:"after"`
}

type orgMemoryLoaded struct {
	DocumentID string `json:"document_id"`
	Number     int32  `json:"number"`
	Kind       string `json:"kind"`
	Title      string `json:"title"`
	Gone       bool   `json:"gone"`
	Purged     bool   `json:"purged"`
	Readable   bool   `json:"readable"`
}

type orgMemoryAnswer struct {
	Status int             `json:"status"`
	Body   json.RawMessage `json:"body"`
}

type orgMemoryVectors struct {
	Values []struct {
		ID    string          `json:"id"`
		Value json.RawMessage `json:"value"`
		Valid bool            `json:"valid"`
	} `json:"values"`
	Readbacks []struct {
		ID        string          `json:"id"`
		Body      json.RawMessage `json:"body"`
		Provision bool            `json:"provision"`
	} `json:"readbacks"`
	Creates []struct {
		ID        string          `json:"id"`
		Route     string          `json:"route"`
		Authority string          `json:"authority"`
		Body      json.RawMessage `json:"body"`
		Status    int             `json:"status"`
		OrgMemory string          `json:"org_memory"`
	} `json:"creates"`
	Patches []struct {
		ID        string          `json:"id"`
		Authority string          `json:"authority"`
		Before    orgMemoryTeam   `json:"before"`
		Body      json.RawMessage `json:"body"`
		Status    int             `json:"status"`
		After     orgMemoryTeam   `json:"after"`
	} `json:"patches"`
	Moves []orgMemoryMove `json:"moves"`
	Reads []struct {
		ID      string          `json:"id"`
		Caller  orgMemoryCaller `json:"caller"`
		Allowed bool            `json:"allowed"`
	} `json:"reads"`
	Sequences []struct {
		ID     string          `json:"id"`
		Caller orgMemoryCaller `json:"caller"`
		Steps  []struct {
			Change  json.RawMessage `json:"change"`
			Allowed bool            `json:"allowed"`
		} `json:"steps"`
	} `json:"sequences"`
	Surfaces []struct {
		Call    string          `json:"call"`
		Type    string          `json:"type"`
		Allowed orgMemoryAnswer `json:"allowed"`
		Refused orgMemoryAnswer `json:"refused"`
	} `json:"surfaces"`
	ByID []struct {
		ID      string          `json:"id"`
		Caller  orgMemoryCaller `json:"caller"`
		Policy  bool            `json:"policy"`
		Answers map[string]int  `json:"answers"`
	} `json:"by_id"`
	Loaded []struct {
		ID        string            `json:"id"`
		Caller    orgMemoryCaller   `json:"caller"`
		Documents []orgMemoryLoaded `json:"documents"`
		Response  json.RawMessage   `json:"response"`
	} `json:"loaded"`
	Tools []struct {
		Tool    string `json:"tool"`
		Refused string `json:"refused"`
	} `json:"tools"`
	Provisioning []struct {
		ID        string              `json:"id"`
		Caller    orgMemoryCaller     `json:"caller"`
		Memory    string              `json:"memory"`
		Documents []orgMemoryDocument `json:"documents"`
		Response  json.RawMessage     `json:"response"`
	} `json:"provisioning"`
}

func loadOrgMemoryVectors(t *testing.T) orgMemoryVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/hive_team_org_memory.json")
	if err != nil {
		t.Fatal(err)
	}
	var v orgMemoryVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	lists := reflect.ValueOf(v)
	for i := range lists.NumField() {
		if lists.Field(i).Len() == 0 {
			t.Fatalf("no vectors in %s", lists.Type().Field(i).Name)
		}
	}
	return v
}

func validOrgMemory(s string) bool { return s == "full" || s == "none" }

// createOrgMemoryTeam is a reference for creating a team. It returns the status
// and the new team's org_memory.
func createOrgMemoryTeam(route, authority string, body json.RawMessage) (int, string) {
	team := &hivev1.CreateTeamRequest{}
	var req proto.Message = team
	if route == "/v1/provisioning/teams" {
		req = &hivev1.ProvisionTeamRequest{}
	}
	// Strict, unlike wire.Unmarshal: an unknown field is refused.
	if err := protojson.Unmarshal(body, req); err != nil {
		return 422, ""
	}
	if p, ok := req.(*hivev1.ProvisionTeamRequest); ok {
		team = p.Team
	}
	orgMemory := "full"
	if team.OrgMemory != nil {
		orgMemory = *team.OrgMemory
	}
	if !validOrgMemory(orgMemory) {
		return 422, ""
	}
	if authority != "fort" && authority != "no_policy" {
		return 403, ""
	}
	return 201, orgMemory
}

// patchOrgMemoryTeam is a reference for PATCH /v1/teams/{id}.
func patchOrgMemoryTeam(authority string, team orgMemoryTeam, body json.RawMessage) (int, orgMemoryTeam) {
	req := &hivev1.PatchTeamRequest{}
	if err := protojson.Unmarshal(body, req); err != nil {
		return 422, team
	}
	if req.OrgMemory != nil && !validOrgMemory(*req.OrgMemory) {
		return 422, team
	}
	if !slices.Contains([]string{"fort", "team", "no_policy"}, authority) {
		return 403, team
	}
	next := team
	if req.Name != nil {
		next.Name = *req.Name
	}
	if req.Memory != nil {
		next.Memory = *req.Memory
	}
	if req.OrgMemory != nil {
		next.OrgMemory = *req.OrgMemory
	}
	if next.OrgMemory == "full" && team.OrgMemory != "full" && authority != "fort" {
		return 403, team
	}
	return 200, next
}

// moveOrgMemoryAgent is a reference for PUT /v1/agents/{id}. teams has the
// org_memory of each team.
func moveOrgMemoryAgent(v orgMemoryMove, agent orgMemoryAgent, teams map[string]string) (int, orgMemoryAgent) {
	req := &hivev1.UpdateAgentRequest{}
	if err := protojson.Unmarshal(v.Body, req); err != nil {
		return 422, agent
	}
	fortWide := func(capability string) bool { return slices.Contains(v.Authority[capability], "*") }
	may := func(capability, team string) bool {
		return !v.Policy || fortWide(capability) || slices.Contains(v.Authority[capability], team)
	}
	moved := req.TeamId != agent.TeamID
	if !may("agent:manage", agent.TeamID) ||
		moved && !may("agent:manage", req.TeamId) ||
		(moved || req.Name != agent.Name) && !may("team:manage", agent.TeamID) ||
		moved && !may("team:manage", req.TeamId) {
		return 403, agent
	}
	widens := moved && teams[agent.TeamID] != "full" && teams[req.TeamId] != "none"
	if widens && !(v.Policy && fortWide("team:manage")) {
		return 403, agent
	}
	return 200, orgMemoryAgent{Name: req.Name, TeamID: req.TeamId, Model: req.Model, Runtime: req.Runtime}
}

func (c orgMemoryCaller) restricted() bool {
	return c.Kind == "agent" && c.Primary != "full"
}

// holds reports whether the caller has one of capabilities for all teams.
func (c orgMemoryCaller) holds(capabilities ...string) bool {
	return slices.ContainsFunc(c.Grants, func(g orgMemoryGrant) bool {
		return g.Team == "*" && slices.Contains(capabilities, g.Capability) &&
			(len(c.KeyScopes) == 0 || slices.Contains(c.KeyScopes, g.Capability))
	})
}

// mayReadOrgMemory is a reference for reading organization memory.
func (c orgMemoryCaller) mayReadOrgMemory() bool {
	if c.Kind == "agent" && c.AccessState != hivev1.AgentAccessState_AGENT_ACCESS_STATE_ACTIVE.String() {
		return false
	}
	if c.holds("memory:read", "agent:read", "agent:manage") {
		return true
	}
	// Every registered agent, unless its primary team is restricted.
	return c.Kind == "agent" && !c.restricted() && (len(c.KeyScopes) == 0 || slices.Contains(c.KeyScopes, "memory:read"))
}

// unknownDocumentStatus is what Hive answers for a document ID that doesn't
// exist. It must not depend on anything else, so that a closed document can
// answer the same.
func (c orgMemoryCaller) unknownDocumentStatus(policy bool, call string) int {
	action := "write"
	if strings.HasPrefix(call, "GET ") {
		action = "read"
	}
	if !policy || strings.Contains(call, "/revisions") || c.holds("role:"+action, "memory:"+action) {
		return 404
	}
	return 403
}

// loadedOrgMemory is a reference for the documents in an AgentLoadedDocuments.
func loadedOrgMemory(c orgMemoryCaller, stored []orgMemoryLoaded) (docs []*hivev1.LoadedDocument, hidden int32) {
	for _, d := range stored {
		if d.Gone || d.Kind == "org_memory" {
			if !c.mayReadOrgMemory() {
				continue
			}
		} else if !d.Readable {
			hidden++
			continue
		}
		docs = append(docs, &hivev1.LoadedDocument{
			DocumentId: d.DocumentID, Number: d.Number, Kind: d.Kind, Title: d.Title, HasContent: !d.Gone && !d.Purged,
		})
	}
	return docs, hidden
}

// provisionOrgMemory is a reference for the memory in a ProvisioningResponse.
func provisionOrgMemory(c orgMemoryCaller, memory, tier string, budget int64, docs []orgMemoryDocument) *hivev1.ProvisioningResponse {
	out := &hivev1.ProvisioningResponse{
		Agent: &hivev1.ProvisionedAgent{Id: "agt_1", TeamId: "tm_testers"},
		Tier:  tier, MemoryBudgetTokens: budget, ReferenceCounts: &hivev1.ProvisionedReferenceCounts{},
	}
	if memory == "disabled" {
		return out
	}
	// Before anything is counted or selected.
	if c.restricted() {
		docs = slices.DeleteFunc(slices.Clone(docs), func(d orgMemoryDocument) bool { return d.Level == "org" })
	}
	// Scaffold documents go in from the most specific level, newest first, until
	// one doesn't fit.
	rank := []string{"agent", "project", "team", "org"}
	var scaffold []orgMemoryDocument
	keep := map[string]bool{}
	for _, d := range docs {
		switch d.Load {
		case "always":
			keep[d.ID] = true
			out.MemoryTokens += d.Tokens
		case "scaffold":
			scaffold = append(scaffold, d)
		}
	}
	slices.SortStableFunc(scaffold, func(a, b orgMemoryDocument) int {
		return cmp.Compare(slices.Index(rank, a.Level), slices.Index(rank, b.Level))
	})
	if tier != "frontier" {
		over := false
		for _, d := range scaffold {
			if over = over || budget > 0 && out.MemoryTokens+d.Tokens > budget; over {
				out.ScaffoldDropped = append(out.ScaffoldDropped, d.ID)
				continue
			}
			keep[d.ID] = true
			out.MemoryTokens += d.Tokens
		}
		slices.Sort(out.ScaffoldDropped)
	}
	for _, d := range docs {
		var list *[]*hivev1.ProvisionedDocument
		var count *int32
		kind := d.Level + "_memory"
		switch d.Level {
		case "org":
			list, count = &out.OrgMemory, &out.ReferenceCounts.Org
		case "team":
			list, count = &out.TeamMemory, &out.ReferenceCounts.Team
		case "project":
			list, count = &out.ProjectMemory, &out.ReferenceCounts.Project
		default:
			list, count, kind = &out.Memory, &out.ReferenceCounts.Memory, "memory"
		}
		if keep[d.ID] {
			*list = append(*list, &hivev1.ProvisionedDocument{Id: d.ID, Kind: kind, Load: d.Load})
		} else {
			*count++
		}
	}
	return out
}

func TestTeamOrgMemoryValues(t *testing.T) {
	for _, v := range loadOrgMemoryVectors(t).Values {
		t.Run(v.ID, func(t *testing.T) {
			body, err := json.Marshal(map[string]json.RawMessage{"org_memory": v.Value})
			if err != nil {
				t.Fatal(err)
			}
			want := map[bool]int{true: 201, false: 422}[v.Valid]
			if status, _ := createOrgMemoryTeam("/v1/teams", "fort", body); status != want {
				t.Errorf("create: %d, want %d", status, want)
			}
			want = map[bool]int{true: 200, false: 422}[v.Valid]
			if status, _ := patchOrgMemoryTeam("fort", orgMemoryTeam{OrgMemory: "none"}, body); status != want {
				t.Errorf("patch: %d, want %d", status, want)
			}
		})
	}
}

func TestTeamOrgMemoryReadback(t *testing.T) {
	for _, v := range loadOrgMemoryVectors(t).Readbacks {
		t.Run(v.ID, func(t *testing.T) {
			got := &hivev1.TeamRecord{}
			if err := wire.Unmarshal(v.Body, got); err != nil {
				t.Fatal(err)
			}
			checkBinary(t, got)
			if ok := got.Id == "tm_testers" && got.OrgMemory == "none"; ok != v.Provision {
				t.Errorf("provision is %v, want %v", ok, v.Provision)
			}
			if !strings.HasPrefix(v.ID, "pascal_case") && got.OrgMemory != "" {
				decodeStrict(t, "workfort.hive.v1.TeamRecord", v.Body)
			}
		})
	}
}

func TestTeamOrgMemoryCreates(t *testing.T) {
	routes := map[string]string{
		"/v1/teams":              "workfort.hive.v1.CreateTeamRequest",
		"/v1/provisioning/teams": "workfort.hive.v1.ProvisionTeamRequest",
	}
	for _, v := range loadOrgMemoryVectors(t).Creates {
		t.Run(v.ID, func(t *testing.T) {
			checkBinary(t, decodeStrict(t, routes[v.Route], v.Body))
			status, orgMemory := createOrgMemoryTeam(v.Route, v.Authority, v.Body)
			if status != v.Status || orgMemory != v.OrgMemory {
				t.Errorf("got %d %q, want %d %q", status, orgMemory, v.Status, v.OrgMemory)
			}
		})
	}
}

func TestTeamOrgMemoryPatches(t *testing.T) {
	for _, v := range loadOrgMemoryVectors(t).Patches {
		t.Run(v.ID, func(t *testing.T) {
			checkBinary(t, decodeStrict(t, "workfort.hive.v1.PatchTeamRequest", v.Body))
			status, after := patchOrgMemoryTeam(v.Authority, v.Before, v.Body)
			if status != v.Status || after != v.After {
				t.Errorf("got %d %+v, want %d %+v", status, after, v.Status, v.After)
			}
			if v.Status != 200 && v.After != v.Before {
				t.Error("a refused call changes the team")
			}
		})
	}
}

func TestTeamOrgMemoryMoves(t *testing.T) {
	for _, v := range loadOrgMemoryVectors(t).Moves {
		t.Run(v.ID, func(t *testing.T) {
			checkBinary(t, decodeStrict(t, "workfort.hive.v1.UpdateAgentRequest", v.Body))
			status, after := moveOrgMemoryAgent(v, v.Before, v.Teams)
			if status != v.Status || after != v.After {
				t.Errorf("got %d %+v, want %d %+v", status, after, v.Status, v.After)
			}
			if v.Status != 200 && v.After != v.Before {
				t.Error("a refused call changes the agent")
			}
			if v.ReadBefore == nil {
				return
			}
			// Deciding on what was read before the transaction goes wrong.
			stale := v.Before
			stale.TeamID = v.ReadBefore.TeamID
			if status, _ := moveOrgMemoryAgent(v, stale, v.ReadBefore.Teams); status == v.Status {
				t.Errorf("what was read before gives %d as well", status)
			}
		})
	}
}

func TestTeamOrgMemoryByID(t *testing.T) {
	seen := map[int]bool{}
	for _, v := range loadOrgMemoryVectors(t).ByID {
		t.Run(v.ID, func(t *testing.T) {
			if !v.Caller.restricted() || v.Caller.mayReadOrgMemory() {
				t.Fatal("the caller may read organization memory")
			}
			if len(v.Answers) != 12 {
				t.Errorf("%d calls, want 12", len(v.Answers))
			}
			for call, want := range v.Answers {
				if got := v.Caller.unknownDocumentStatus(v.Policy, call); got != want {
					t.Errorf("%s: %d, want %d", call, got, want)
				}
				if strings.HasPrefix(call, "GET /v1/documents/{id}/att") {
					seen[want] = true
				}
			}
		})
	}
	if !seen[403] || !seen[404] {
		t.Errorf("reads answer only %v", seen)
	}
}

func TestTeamOrgMemoryLoadedDocuments(t *testing.T) {
	for _, v := range loadOrgMemoryVectors(t).Loaded {
		t.Run(v.ID, func(t *testing.T) {
			want := decodeStrict(t, "workfort.hive.v1.AgentLoadedDocuments", v.Response).(*hivev1.AgentLoadedDocuments)
			checkBinary(t, want)
			got := proto.Clone(want).(*hivev1.AgentLoadedDocuments)
			got.Documents, got.Hidden = loadedOrgMemory(v.Caller, v.Documents)
			if !proto.Equal(got, want) {
				t.Errorf("got  %v\nwant %v", got, want)
			}
			if v.Caller.mayReadOrgMemory() {
				return
			}
			for _, hint := range []string{"doc_org", "doc_gone", "Fort rule"} {
				if strings.Contains(string(v.Response), hint) {
					t.Errorf("the answer shows %q", hint)
				}
			}
		})
	}
}

func TestTeamOrgMemoryReads(t *testing.T) {
	v := loadOrgMemoryVectors(t)
	for _, v := range v.Reads {
		t.Run(v.ID, func(t *testing.T) {
			if got := v.Caller.mayReadOrgMemory(); got != v.Allowed {
				t.Errorf("allowed is %v, want %v", got, v.Allowed)
			}
		})
	}
	for _, v := range v.Sequences {
		t.Run(v.ID, func(t *testing.T) {
			caller := v.Caller
			for i, step := range v.Steps {
				if step.Change != nil {
					if err := json.Unmarshal(step.Change, &caller); err != nil {
						t.Fatal(err)
					}
				}
				if got := caller.mayReadOrgMemory(); got != step.Allowed {
					t.Errorf("step %d: allowed is %v, want %v", i, got, step.Allowed)
				}
			}
		})
	}
}

func TestTeamOrgMemorySurfaces(t *testing.T) {
	v := loadOrgMemoryVectors(t)
	seen := map[string]bool{}
	for _, v := range v.Surfaces {
		t.Run(v.Call, func(t *testing.T) {
			seen[v.Call] = true
			for name, answer := range map[string]orgMemoryAnswer{"allowed": v.Allowed, "refused": v.Refused} {
				if (answer.Status == 200 && v.Type != "") != (answer.Body != nil) {
					t.Errorf("%s: status %d with body %s", name, answer.Status, answer.Body)
				}
				if answer.Body == nil {
					continue
				}
				bodies := []json.RawMessage{answer.Body}
				if answer.Body[0] == '[' {
					if err := json.Unmarshal(answer.Body, &bodies); err != nil {
						t.Fatal(err)
					}
				}
				for _, body := range bodies {
					checkBinary(t, decodeStrict(t, v.Type, body))
				}
			}
			if v.Allowed.Status != 200 {
				t.Errorf("allowed answers %d", v.Allowed.Status)
			}
			for _, hint := range []string{"doc_org", "Fort rule", "org_memory", "Organization"} {
				if strings.Contains(string(v.Refused.Body), hint) {
					t.Errorf("the refused answer shows %q", hint)
				}
			}
			if strings.Contains(string(v.Refused.Body), `"hidden"`) {
				t.Error("the refused answer counts what it leaves out")
			}
			if v.Type != "workfort.hive.v1.MemoryCounts" {
				return
			}
			counts := &hivev1.MemoryCounts{}
			if err := wire.Unmarshal(v.Refused.Body, counts); err != nil {
				t.Fatal(err)
			}
			if want := (&hivev1.MemoryLevelCount{Level: "org", Access: "none"}); !proto.Equal(counts.Levels[0], want) {
				t.Errorf("counts show %v", counts.Levels[0])
			}
		})
	}
	if len(seen) != 13 {
		t.Errorf("%d calls, want 13: %v", len(seen), slices.Sorted(maps.Keys(seen)))
	}
	tools := map[string]string{}
	for _, tool := range v.Tools {
		tools[tool.Tool] = tool.Refused
	}
	want := map[string]string{
		"list_memory": "error", "review_memory": "error", "search_memory": "left_out", "get_memory": "not_found",
		"list_document_attachments": "not_found", "get_document_attachment": "not_found", "list_memory_revisions": "not_found", "get_memory_revision": "not_found",
	}
	if !maps.Equal(tools, want) {
		t.Errorf("tools are %v, want %v", tools, want)
	}
}

func TestTeamOrgMemoryProvisioning(t *testing.T) {
	for _, v := range loadOrgMemoryVectors(t).Provisioning {
		t.Run(v.ID, func(t *testing.T) {
			want := decodeStrict(t, "workfort.hive.v1.ProvisioningResponse", v.Response).(*hivev1.ProvisioningResponse)
			checkBinary(t, want)
			got := provisionOrgMemory(v.Caller, v.Memory, want.Tier, want.MemoryBudgetTokens, v.Documents)
			if !proto.Equal(got, want) {
				t.Errorf("got  %v\nwant %v", got, want)
			}
			if !v.Caller.restricted() {
				return
			}
			if want.OrgMemory != nil || want.ReferenceCounts.Org != 0 || strings.Contains(string(v.Response), "doc_o") {
				t.Errorf("shows organization memory: %s", v.Response)
			}
			// What the organization has makes no difference.
			for i := range v.Documents {
				if v.Documents[i].Level == "org" {
					v.Documents[i].Tokens *= 100
				}
			}
			if other := provisionOrgMemory(v.Caller, v.Memory, want.Tier, want.MemoryBudgetTokens, v.Documents); !proto.Equal(other, want) {
				t.Errorf("depends on organization memory: %v", other)
			}
		})
	}
}

func TestTeamOrgMemoryPresence(t *testing.T) {
	none, empty := "none", ""
	for _, v := range []struct {
		m    proto.Message
		want string
	}{
		{&hivev1.CreateTeamRequest{Name: "qa"}, `{"name":"qa"}`},
		{&hivev1.CreateTeamRequest{Name: "qa", OrgMemory: &none}, `{"name":"qa","org_memory":"none"}`},
		{&hivev1.PatchTeamRequest{}, `{}`},
		{&hivev1.PatchTeamRequest{OrgMemory: &none}, `{"org_memory":"none"}`},
		// Sent, so that Hive refuses it instead of taking it for omitted.
		{&hivev1.PatchTeamRequest{OrgMemory: &empty}, `{"org_memory":""}`},
	} {
		got, err := wire.Marshal(v.m)
		if err != nil {
			t.Fatal(err)
		}
		if string(got) != v.want {
			t.Errorf("wrote %s, want %s", got, v.want)
		}
	}
	for m, want := range map[proto.Message]int{
		&hivev1.TeamRecord{}: 10, &hivev1.CreateTeamRequest{}: 5, &hivev1.PatchTeamRequest{}: 6,
	} {
		if f := m.ProtoReflect().Descriptor().Fields().ByName("org_memory"); int(f.Number()) != want {
			t.Errorf("%s.org_memory is %d, want %d", m.ProtoReflect().Descriptor().Name(), f.Number(), want)
		}
	}
}
