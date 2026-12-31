package wire_test

import (
	"encoding/json"
	"os"
	"reflect"
	"slices"
	"strconv"
	"testing"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
)

type agentPauseRequestVector struct {
	ID               string          `json:"id"`
	ExpectedRevision *string         `json:"expected_revision"`
	Status           int             `json:"status"`
	Body             json.RawMessage `json:"body"`
}

type agentPauseVectors struct {
	States []struct {
		ID               string                `json:"id"`
		Paused           bool                  `json:"paused"`
		Mode             hivev1.AgentPauseMode `json:"mode"`
		Revision         uint64                `json:"revision,string"`
		LastStopRevision uint64                `json:"last_stop_revision,string"`
		Body             json.RawMessage       `json:"body"`
	} `json:"states"`
	Scoped []struct {
		ID       string          `json:"id"`
		TargetID string          `json:"target_id"`
		Body     json.RawMessage `json:"body"`
	} `json:"scoped"`
	Snapshots []struct {
		ID         string          `json:"id"`
		Revision   uint64          `json:"revision,string"`
		FortPaused bool            `json:"fort_paused"`
		Teams      []string        `json:"teams"`
		Agents     []string        `json:"agents"`
		Body       json.RawMessage `json:"body"`
	} `json:"snapshots"`
	Provisioning []struct {
		ID       string          `json:"id"`
		HasPause bool            `json:"has_pause"`
		Paused   bool            `json:"paused"`
		Body     json.RawMessage `json:"body"`
	} `json:"provisioning"`
	Pauses   []agentPauseRequestVector `json:"pauses"`
	Resumes  []agentPauseRequestVector `json:"resumes"`
	Resolved []struct {
		ID               string                `json:"id"`
		Scopes           []json.RawMessage     `json:"scopes"`
		Paused           bool                  `json:"paused"`
		Mode             hivev1.AgentPauseMode `json:"mode"`
		LastStopRevision uint64                `json:"last_stop_revision,string"`
	} `json:"resolved"`
	Cancels []struct {
		ID            string          `json:"id"`
		StartedAtStop uint64          `json:"started_at_stop,string"`
		State         json.RawMessage `json:"state"`
		Cancel        bool            `json:"cancel"`
	} `json:"cancels"`
}

func loadAgentPauseVectors(t *testing.T) agentPauseVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/hive_agent_pause.json")
	if err != nil {
		t.Fatal(err)
	}
	var v agentPauseVectors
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

func readPauseState(t *testing.T, raw json.RawMessage) *hivev1.AgentPauseState {
	t.Helper()
	s := decodeStrict(t, "workfort.hive.v1.AgentPauseState", raw).(*hivev1.AgentPauseState)
	checkBinary(t, s)
	return s
}

func TestAgentPauseStates(t *testing.T) {
	for _, v := range loadAgentPauseVectors(t).States {
		t.Run(v.ID, func(t *testing.T) {
			s := readPauseState(t, v.Body)
			if s.GetPaused() != v.Paused || s.GetMode() != v.Mode ||
				s.GetRevision() != v.Revision || s.GetLastStopRevision() != v.LastStopRevision {
				t.Errorf("got %v", s)
			}
		})
	}
}

func TestAgentPauseSnapshots(t *testing.T) {
	vectors := loadAgentPauseVectors(t)
	for _, v := range vectors.Scoped {
		t.Run("scoped/"+v.ID, func(t *testing.T) {
			p := decodeStrict(t, "workfort.hive.v1.ScopedAgentPause", v.Body).(*hivev1.ScopedAgentPause)
			checkBinary(t, p)
			if p.GetTargetId() != v.TargetID || !p.GetState().GetPaused() {
				t.Errorf("got %v", p)
			}
		})
	}
	targets := func(pauses []*hivev1.ScopedAgentPause) []string {
		ids := []string{}
		for _, p := range pauses {
			ids = append(ids, p.GetTargetId())
		}
		return ids
	}
	for _, v := range vectors.Snapshots {
		t.Run("snapshot/"+v.ID, func(t *testing.T) {
			s := decodeStrict(t, "workfort.hive.v1.FleetPauseSnapshot", v.Body).(*hivev1.FleetPauseSnapshot)
			checkBinary(t, s)
			if s.GetRevision() != v.Revision || s.GetFort().GetPaused() != v.FortPaused ||
				!slices.Equal(targets(s.GetTeams()), v.Teams) || !slices.Equal(targets(s.GetAgents()), v.Agents) {
				t.Errorf("got %v", s)
			}
		})
	}
}

func TestAgentPauseProvisioning(t *testing.T) {
	for _, v := range loadAgentPauseVectors(t).Provisioning {
		t.Run(v.ID, func(t *testing.T) {
			p := decodeStrict(t, "workfort.hive.v1.ProvisioningResponse", v.Body).(*hivev1.ProvisioningResponse)
			checkBinary(t, p)
			if (p.AgentPause != nil) != v.HasPause || p.GetAgentPause().GetPaused() != v.Paused {
				t.Errorf("got %v", p.GetAgentPause())
			}
		})
	}
}

// checkPauseRequest checks what both requests share: the presence of
// expected_revision, and the refusals in agent_pause.proto.
func checkPauseRequest(t *testing.T, v agentPauseRequestVector, expected *uint64, all bool, targets int, modeOK bool) {
	t.Helper()
	if (expected == nil) != (v.ExpectedRevision == nil) ||
		expected != nil && strconv.FormatUint(*expected, 10) != *v.ExpectedRevision {
		t.Errorf("got expected_revision %v", expected)
	}
	status := 200
	if all == (targets > 0) || !modeOK {
		status = 400
	}
	if status != v.Status {
		t.Errorf("got status %d, want %d", status, v.Status)
	}
}

func TestAgentPauseRequests(t *testing.T) {
	vectors := loadAgentPauseVectors(t)
	for _, v := range vectors.Pauses {
		t.Run("pause/"+v.ID, func(t *testing.T) {
			r := decodeStrict(t, "workfort.hive.v1.PauseAgentsRequest", v.Body).(*hivev1.PauseAgentsRequest)
			checkBinary(t, r)
			modeOK := r.GetMode() == hivev1.AgentPauseMode_AGENT_PAUSE_MODE_AFTER_TURN ||
				r.GetMode() == hivev1.AgentPauseMode_AGENT_PAUSE_MODE_IMMEDIATE
			checkPauseRequest(t, v, r.ExpectedRevision, r.GetAll(), len(r.GetTeamIds())+len(r.GetAgentIds()), modeOK)
		})
	}
	for _, v := range vectors.Resumes {
		t.Run("resume/"+v.ID, func(t *testing.T) {
			r := decodeStrict(t, "workfort.hive.v1.ResumeAgentsRequest", v.Body).(*hivev1.ResumeAgentsRequest)
			checkBinary(t, r)
			checkPauseRequest(t, v, r.ExpectedRevision, r.GetAll(), len(r.GetTeamIds())+len(r.GetAgentIds()), true)
		})
	}
}

// TestAgentPauseRules checks the outcomes against "Resolved state" and "Stops"
// in agent_pause.proto.
func TestAgentPauseRules(t *testing.T) {
	vectors := loadAgentPauseVectors(t)
	for _, v := range vectors.Resolved {
		t.Run("resolved/"+v.ID, func(t *testing.T) {
			var paused bool
			var mode hivev1.AgentPauseMode
			var stop uint64
			for _, raw := range v.Scopes {
				s := readPauseState(t, raw)
				paused = paused || s.GetPaused()
				mode = max(mode, s.GetMode())
				stop = max(stop, s.GetLastStopRevision())
			}
			if paused != v.Paused || mode != v.Mode || stop != v.LastStopRevision {
				t.Errorf("got paused %v, mode %v, last stop %d", paused, mode, stop)
			}
		})
	}
	for _, v := range vectors.Cancels {
		t.Run("cancel/"+v.ID, func(t *testing.T) {
			if got := readPauseState(t, v.State).GetLastStopRevision() > v.StartedAtStop; got != v.Cancel {
				t.Errorf("got cancel %v", got)
			}
		})
	}
}
