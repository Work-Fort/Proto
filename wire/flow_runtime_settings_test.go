package wire_test

import (
	"bytes"
	"encoding/json"
	"math"
	"os"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

type flowSettingsChange struct {
	Setting string `json:"setting"`
	From    any    `json:"from"`
	To      any    `json:"to"`
}

type flowSettingsAudit struct {
	Actor    string               `json:"actor"`
	Revision string               `json:"revision"`
	Changes  []flowSettingsChange `json:"changes"`
}

type flowSettingsStep struct {
	Do          string             `json:"do"`
	Flags       json.RawMessage    `json:"flags"`
	OK          bool               `json:"ok"`
	ID          string             `json:"id"`
	Agent       string             `json:"agent"`
	Late        bool               `json:"late"`
	Revision    uint64             `json:"revision,string"`
	Body        json.RawMessage    `json:"body"`
	Status      int                `json:"status"`
	Code        string             `json:"code"`
	ReloadError string             `json:"reload_error"`
	Answer      json.RawMessage    `json:"answer"`
	Audit       *flowSettingsAudit `json:"audit"`
	Running     map[string]int     `json:"running"`
	Started     []string           `json:"started"`
}

type flowSettingsRule struct {
	Principals   []string `json:"principals"`
	Capabilities []string `json:"capabilities"`
	Project      string   `json:"project"`
	Instances    []string `json:"instances"`
}

type flowSettingsPolicy struct {
	Groups map[string][]string `json:"groups"`
	Rules  []flowSettingsRule  `json:"rules"`
}

type flowSettingsVectors struct {
	Modes []struct {
		ID      string          `json:"id"`
		Value   json.RawMessage `json:"value"`
		Number  int32           `json:"number"`
		Written any             `json:"written"`
		PatchOK bool            `json:"patch_ok"`
	} `json:"modes"`
	Snapshots []struct {
		ID    string          `json:"id"`
		State string          `json:"state"`
		Body  json.RawMessage `json:"body"`
	} `json:"snapshots"`
	Sequences []struct {
		ID    string             `json:"id"`
		Steps []flowSettingsStep `json:"steps"`
	} `json:"sequences"`
	Access []struct {
		ID     string             `json:"id"`
		Method string             `json:"method"`
		Caller string             `json:"caller"`
		Rules  []flowSettingsRule `json:"rules"`
		Status int                `json:"status"`
	} `json:"access"`
	Grants []struct {
		ID                 string             `json:"id"`
		CallerCapabilities []string           `json:"caller_capabilities"`
		Before             flowSettingsPolicy `json:"before"`
		After              flowSettingsPolicy `json:"after"`
		Status             int                `json:"status"`
	} `json:"grants"`
}

func loadFlowSettingsVectors(t *testing.T) flowSettingsVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/flow_runtime_settings_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v flowSettingsVectors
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

func validFlowMode(m flowv1.AutoSwitchMode) bool {
	return m >= flowv1.AutoSwitchMode_AUTO_SWITCH_MODE_OFF && m <= flowv1.AutoSwitchMode_AUTO_SWITCH_MODE_ON
}

// flowSettingsServer is a reference for the rules of runtime_settings.proto.
type flowSettingsServer struct {
	// Durable.
	settings    *flowv1.RuntimeSettings
	revision    uint64
	initialized bool
	updatedAt   time.Time
	updatedBy   string
	history     map[uint64]*flowv1.RuntimeSettings
	waiting     []*flowSettingsWake
	held        map[string]bool
	// Of this run of Flow.
	applied    uint64
	connected  map[string]bool
	applyError string
	running    map[string]int
	// Over all runs.
	started []string
}

type flowSettingsWake struct {
	id, agent string
	started   bool
}

func (s *flowSettingsServer) start(t *testing.T, flags json.RawMessage, reloadError string) bool {
	if !s.initialized {
		seed := &flowv1.RuntimeSettings{}
		if err := protojson.Unmarshal(flags, seed); err != nil {
			t.Fatal(err)
		}
		if seed.AutoSwitch == flowv1.AutoSwitchMode_AUTO_SWITCH_MODE_UNSPECIFIED {
			seed.AutoSwitch = flowv1.AutoSwitchMode_AUTO_SWITCH_MODE_OFF
		}
		if !validFlowMode(seed.AutoSwitch) {
			return false
		}
		s.settings, s.revision, s.initialized = seed, 1, true
		s.history = map[uint64]*flowv1.RuntimeSettings{1: seed}
		s.held = map[string]bool{}
		s.updatedAt = time.Date(2026, 12, 30, 8, 0, 0, 0, time.UTC)
	}
	s.applied, s.running = 0, map[string]int{"auto_switch": 0, "wake_controller": 0}
	s.connected = map[string]bool{}
	s.apply(s.revision, reloadError)
	return true
}

// apply is one try to apply a revision. One that is no longer the latest, or is
// applied already, does nothing.
func (s *flowSettingsServer) apply(revision uint64, reloadError string) {
	if revision != s.revision || revision == s.applied {
		return
	}
	settings := s.history[revision]
	if s.applyError = reloadError; reloadError != "" {
		return
	}
	for loop, on := range map[string]bool{
		"auto_switch":     settings.AutoSwitch != flowv1.AutoSwitchMode_AUTO_SWITCH_MODE_OFF,
		"wake_controller": settings.WakeController,
	} {
		if on && s.running[loop] == 0 {
			s.running[loop]++
		} else if !on && s.running[loop] > 0 {
			s.running[loop]--
		}
	}
	s.applied = revision
	s.startAgents()
}

// startAgents starts each agent with a wake that still needs it. One start
// serves all wakes that wait for the agent.
func (s *flowSettingsServer) startAgents() {
	if s.running["wake_controller"] == 0 {
		return
	}
	for _, w := range s.waiting {
		if w.started || s.held[w.agent] || s.connected[w.agent] {
			continue
		}
		s.started = append(s.started, w.agent)
		for _, other := range s.waiting {
			other.started = other.started || other.agent == w.agent
		}
	}
}

func (s *flowSettingsServer) patch(body json.RawMessage, late bool, reloadError string) (int, *flowSettingsAudit) {
	req := &flowv1.PatchRuntimeSettingsRequest{}
	// Strict, unlike wire.Unmarshal: an unknown field is refused.
	if err := protojson.Unmarshal(body, req); err != nil {
		return 422, nil
	}
	if req.ExpectedRevision == 0 || req.ExpectedRevision != s.revision {
		return 409, nil
	}
	next := proto.Clone(s.settings).(*flowv1.RuntimeSettings)
	if req.AutoSwitch != nil {
		next.AutoSwitch = *req.AutoSwitch
	}
	if req.WakeController != nil {
		next.WakeController = *req.WakeController
	}
	if req.AdvertiseNotificationPath != nil {
		next.AdvertiseNotificationPath = *req.AdvertiseNotificationPath
	}
	if !validFlowMode(next.AutoSwitch) {
		return 422, nil
	}
	var changes []flowSettingsChange
	if next.AutoSwitch != s.settings.AutoSwitch {
		changes = append(changes, flowSettingsChange{"auto_switch", s.settings.AutoSwitch.String(), next.AutoSwitch.String()})
	}
	if next.WakeController != s.settings.WakeController {
		changes = append(changes, flowSettingsChange{"wake_controller", s.settings.WakeController, next.WakeController})
	}
	if next.AdvertiseNotificationPath != s.settings.AdvertiseNotificationPath {
		changes = append(changes, flowSettingsChange{"advertise_notification_path", s.settings.AdvertiseNotificationPath, next.AdvertiseNotificationPath})
	}
	var audit *flowSettingsAudit
	if changes != nil {
		s.settings = next
		s.revision++
		s.history[s.revision] = next
		s.updatedAt, s.updatedBy = time.Date(2026, 12, 30, 9, 0, 0, 0, time.UTC), "alice"
		audit = &flowSettingsAudit{"alice", protojsonUint(s.revision), changes}
	}
	if late {
		s.applyError = "revision " + strconv.FormatUint(s.revision, 10) + " is being applied"
	} else {
		s.apply(s.revision, reloadError)
	}
	return 200, audit
}

// protojsonUint is how ProtoJSON writes a uint64.
func protojsonUint(n uint64) string {
	b, _ := json.Marshal(n)
	return string(b)
}

func (s *flowSettingsServer) get() *flowv1.GetRuntimeSettingsResponse {
	return &flowv1.GetRuntimeSettingsResponse{
		Settings: s.settings, SavedRevision: s.revision, AppliedRevision: s.applied, ApplyError: s.applyError,
		Initialized: s.initialized, UpdatedAt: timestamppb.New(s.updatedAt), UpdatedBy: s.updatedBy,
	}
}

// checkFlowSnapshot checks what holds for every answer.
func checkFlowSnapshot(t *testing.T, raw json.RawMessage) *flowv1.GetRuntimeSettingsResponse {
	t.Helper()
	m := decodeStrict(t, "workfort.flow.v1.GetRuntimeSettingsResponse", raw).(*flowv1.GetRuntimeSettingsResponse)
	checkBinary(t, m)
	if m.AppliedRevision > m.SavedRevision {
		t.Errorf("applied %d is above saved %d", m.AppliedRevision, m.SavedRevision)
	}
	if (m.ApplyError != "") != (m.AppliedRevision < m.SavedRevision) {
		t.Errorf("applied %d, saved %d, but apply_error is %q", m.AppliedRevision, m.SavedRevision, m.ApplyError)
	}
	if strings.ContainsAny(m.ApplyError, "/\\\n") {
		t.Errorf("apply_error may show a path or a raw error: %q", m.ApplyError)
	}
	if m.Initialized != (m.SavedRevision > 0) || m.Initialized != (m.Settings != nil) {
		t.Errorf("initialized is %v with revision %d and settings %v", m.Initialized, m.SavedRevision, m.Settings)
	}
	return m
}

func TestFlowRuntimeSettingsModes(t *testing.T) {
	for _, v := range loadFlowSettingsVectors(t).Modes {
		t.Run(v.ID, func(t *testing.T) {
			body, err := json.Marshal(map[string]json.RawMessage{"auto_switch": v.Value})
			if err != nil {
				t.Fatal(err)
			}
			got := &flowv1.RuntimeSettings{}
			if err := wire.Unmarshal(body, got); err != nil {
				t.Fatal(err)
			}
			if int32(got.AutoSwitch) != v.Number {
				t.Errorf("read %d, want %d", got.AutoSwitch, v.Number)
			}
			checkBinary(t, got)
			out, err := wire.Marshal(got)
			if err != nil {
				t.Fatal(err)
			}
			var written map[string]any
			if err := json.Unmarshal(out, &written); err != nil {
				t.Fatal(err)
			}
			if !reflect.DeepEqual(written["auto_switch"], v.Written) {
				t.Errorf("wrote %v, want %v", written["auto_switch"], v.Written)
			}
			req := &flowv1.PatchRuntimeSettingsRequest{}
			err = protojson.Unmarshal(body, req)
			if ok := err == nil && validFlowMode(req.GetAutoSwitch()); ok != v.PatchOK {
				t.Errorf("patch ok is %v, want %v", ok, v.PatchOK)
			}
		})
	}
}

func TestFlowRuntimeSettingsSnapshots(t *testing.T) {
	for _, v := range loadFlowSettingsVectors(t).Snapshots {
		t.Run(v.ID, func(t *testing.T) {
			m := checkFlowSnapshot(t, v.Body)
			state := "applied"
			if !m.Initialized {
				state = "none"
			} else if m.AppliedRevision < m.SavedRevision {
				state = "pending"
			}
			if state != v.State {
				t.Errorf("state is %s, want %s", state, v.State)
			}
			if v.ID == "largest_revision" && m.SavedRevision != math.MaxUint64 {
				t.Errorf("revision is %d", m.SavedRevision)
			}
		})
	}
}

func TestFlowRuntimeSettingsSequences(t *testing.T) {
	for _, v := range loadFlowSettingsVectors(t).Sequences {
		t.Run(v.ID, func(t *testing.T) {
			s := &flowSettingsServer{}
			for i, step := range v.Steps {
				before := s.get()
				var audit *flowSettingsAudit
				switch step.Do {
				case "start":
					if ok := s.start(t, step.Flags, step.ReloadError); ok != step.OK {
						t.Fatalf("step %d: start is %v", i, ok)
					}
				case "patch":
					var status int
					status, audit = s.patch(step.Body, step.Late, step.ReloadError)
					if status != step.Status {
						t.Fatalf("step %d: status is %d, want %d", i, status, step.Status)
					}
					if (status == 409) != (step.Code == "stale_revision") || (status == 200) != (step.Answer != nil) {
						t.Errorf("step %d: code %q and answer %s with status %d", i, step.Code, step.Answer, status)
					}
					if status != 200 && !proto.Equal(before, s.get()) {
						t.Errorf("step %d: a refused PATCH changed the settings", i)
					}
				case "reload":
					s.apply(s.revision, step.ReloadError)
				case "apply":
					s.apply(step.Revision, step.ReloadError)
				case "wake":
					s.waiting = append(s.waiting, &flowSettingsWake{id: step.ID, agent: step.Agent})
					s.startAgents()
				case "ack", "expire":
					n := len(s.waiting)
					s.waiting = slices.DeleteFunc(s.waiting, func(w *flowSettingsWake) bool { return w.id == step.ID })
					if len(s.waiting) != n-1 {
						t.Fatalf("step %d: no wake %q is waiting", i, step.ID)
					}
				case "hold", "release":
					s.held[step.Agent] = step.Do == "hold"
					s.startAgents()
				case "connect":
					s.connected[step.Agent] = true
				case "get":
				default:
					t.Fatalf("step %d: unknown %q", i, step.Do)
				}
				if !reflect.DeepEqual(audit, step.Audit) {
					t.Errorf("step %d: audit is %+v, want %+v", i, audit, step.Audit)
				}
				if step.Answer != nil {
					if want := checkFlowSnapshot(t, step.Answer); !proto.Equal(s.get(), want) {
						t.Errorf("step %d:\n got %v\nwant %v", i, s.get(), want)
					}
				}
				if step.Running != nil && !reflect.DeepEqual(s.running, step.Running) {
					t.Errorf("step %d: running is %v, want %v", i, s.running, step.Running)
				}
				if step.Started != nil && !slices.Equal(s.started, step.Started) {
					t.Errorf("step %d: started is %v, want %v", i, s.started, step.Started)
				}
			}
		})
	}
}

// A PATCH writes an explicit false or OFF and leaves out what is unset.
func TestFlowRuntimeSettingsPatchPresence(t *testing.T) {
	for want, req := range map[string]*flowv1.PatchRuntimeSettingsRequest{
		`{"expected_revision":"4"}`: {ExpectedRevision: 4},
		`{"expected_revision":"4","auto_switch":"AUTO_SWITCH_MODE_OFF","wake_controller":false,"advertise_notification_path":false}`: {
			ExpectedRevision: 4, AutoSwitch: flowv1.AutoSwitchMode_AUTO_SWITCH_MODE_OFF.Enum(),
			WakeController: proto.Bool(false), AdvertiseNotificationPath: proto.Bool(false),
		},
	} {
		checkBinary(t, req)
		got, err := wire.Marshal(req)
		if err != nil {
			t.Fatal(err)
		}
		if !bytes.Equal(got, []byte(want)) {
			t.Errorf("got %s, want %s", got, want)
		}
	}
}

var flowSettingsRights = []string{"settings:read", "settings:write"}

// gives reports whether the rule gives one of flowSettingsRights: only a global
// rule does, by name or with "*".
func (r flowSettingsRule) gives(right string) bool {
	return r.global() && (slices.Contains(r.Capabilities, right) || slices.Contains(r.Capabilities, "*"))
}

func (r flowSettingsRule) global() bool { return r.Project == "*" && len(r.Instances) == 0 }

func (r flowSettingsRule) names() bool {
	return slices.ContainsFunc(flowSettingsRights, func(right string) bool { return slices.Contains(r.Capabilities, right) })
}

// holders returns who has which right: the entries of the rules, and the
// members of their groups.
func (p flowSettingsPolicy) holders() map[string]bool {
	out := map[string]bool{}
	for _, r := range p.Rules {
		for _, right := range flowSettingsRights {
			if !r.gives(right) {
				continue
			}
			for _, entry := range r.Principals {
				out[right+" "+entry] = true
				if group, ok := strings.CutPrefix(entry, "group:"); ok {
					for _, member := range p.Groups[group] {
						out[right+" "+member] = true
					}
				}
			}
		}
	}
	return out
}

// naming returns the rules that name one of the rights.
func (p flowSettingsPolicy) naming() []flowSettingsRule {
	return slices.DeleteFunc(slices.Clone(p.Rules), func(r flowSettingsRule) bool { return !r.names() })
}

func TestFlowRuntimeSettingsAccess(t *testing.T) {
	need := map[string][]string{"GET": {"settings:read"}, "PATCH": {"settings:read", "settings:write"}}
	for _, v := range loadFlowSettingsVectors(t).Access {
		t.Run(v.ID, func(t *testing.T) {
			if need[v.Method] == nil || (v.Caller != "person" && v.Caller != "service") {
				t.Fatalf("unknown method %q or caller %q", v.Method, v.Caller)
			}
			// The kind of caller makes no difference.
			status := 200
			for _, right := range need[v.Method] {
				if !slices.ContainsFunc(v.Rules, func(r flowSettingsRule) bool { return r.gives(right) }) {
					status = 403
				}
			}
			if status != v.Status {
				t.Errorf("status is %d, want %d", status, v.Status)
			}
		})
	}
}

func TestFlowRuntimeSettingsGrants(t *testing.T) {
	for _, v := range loadFlowSettingsVectors(t).Grants {
		t.Run(v.ID, func(t *testing.T) {
			super := slices.Contains(v.CallerCapabilities, "policy:super_admin")
			same := reflect.DeepEqual(v.Before.holders(), v.After.holders()) &&
				reflect.DeepEqual(v.Before.naming(), v.After.naming())
			status := 200
			if !super && (!same || !slices.Contains(v.CallerCapabilities, "policy:operate")) {
				status = 403
			} else if slices.ContainsFunc(v.After.naming(), func(r flowSettingsRule) bool { return !r.global() }) {
				status = 422
			}
			if status != v.Status {
				t.Errorf("status is %d, want %d", status, v.Status)
			}
		})
	}
}
