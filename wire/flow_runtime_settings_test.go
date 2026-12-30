package wire_test

import (
	"bytes"
	"encoding/json"
	"math"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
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

	WithoutNexus  bool      `json:"without_nexus"`
	Instance      string    `json:"instance"`
	Project       string    `json:"project"`
	URL           string    `json:"url"`
	GoesTo        *string   `json:"goes_to"`
	Node          string    `json:"node"`
	JobsURL       string    `json:"jobs_url"`
	Subscription  string    `json:"subscription"`
	Name          string    `json:"name"`
	Owners        []string  `json:"owners"`
	Shares        *[]string `json:"shares"`
	Routed        bool      `json:"routed"`
	RoutingShares *[]string `json:"routing_shares"`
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
	URLs []struct {
		ID     string  `json:"id"`
		Value  string  `json:"value"`
		Stored *string `json:"stored"`
	} `json:"urls"`
	Patches []struct {
		ID     string                     `json:"id"`
		Body   map[string]json.RawMessage `json:"body"`
		Status int                        `json:"status"`
	} `json:"patches"`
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

var (
	flowNexusOrigin = regexp.MustCompile(`^([hH][tT][tT][pP][sS]?)://([A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+)*|\[[0-9A-Fa-f:.]+\])(?::([1-9][0-9]{0,4}))?/?$`)
	flowNexusImage  = regexp.MustCompile(`^[A-Za-z0-9]+(?:[._:/-]+[A-Za-z0-9]+)*(?:@sha256:[0-9a-f]{64})?$`)
	flowNexusName   = regexp.MustCompile(`^[A-Za-z0-9][A-Za-z0-9._-]*$`)
	flowNexusShare  = regexp.MustCompile(`^[A-Za-z0-9][A-Za-z0-9._-]*(?:/[A-Za-z0-9_][A-Za-z0-9._-]*)*$`)
	flowNexusScope  = regexp.MustCompile(`^(?:prj|ins)_[A-Za-z0-9_-]+$`)
	flowNexusHook   = regexp.MustCompile(`^wh_[A-Za-z0-9_-]+$`)
)

// canonicalNexusURL returns the form of an origin that Flow stores.
func canonicalNexusURL(value string) (string, bool) {
	m := flowNexusOrigin.FindStringSubmatch(value)
	if m == nil {
		return "", false
	}
	scheme, host, port := strings.ToLower(m[1]), strings.ToLower(m[2]), m[3]
	if n, _ := strconv.Atoi(port); n > 65535 {
		return "", false
	}
	if port == "" || port == map[string]string{"http": "80", "https": "443"}[scheme] {
		return scheme + "://" + host, true
	}
	return scheme + "://" + host + ":" + port, true
}

// eachOnce reports whether all values match and none is there twice.
func eachOnce(values []string, valid *regexp.Regexp) bool {
	seen := map[string]bool{}
	for _, v := range values {
		if seen[v] || !valid.MatchString(v) {
			return false
		}
		seen[v] = true
	}
	return true
}

// checkFlowSettings puts the URLs in their canonical form and reports whether
// the settings are valid by themselves.
func checkFlowSettings(s *flowv1.RuntimeSettings) bool {
	ok := validFlowMode(s.AutoSwitch) &&
		(s.NexusVmImage == "" || flowNexusImage.MatchString(s.NexusVmImage) && !strings.Contains(s.NexusVmImage, "//")) &&
		(s.NexusNetwork == "" || flowNexusName.MatchString(s.NexusNetwork)) &&
		eachOnce(s.NexusWorkerShares, flowNexusShare)
	canonical := func(u *string) {
		c, valid := canonicalNexusURL(*u)
		*u, ok = c, ok && valid
	}
	for i := range s.NexusUrls {
		canonical(&s.NexusUrls[i])
	}
	var jobs, hooks []string
	if s.DefaultNexusJobsUrl != "" {
		canonical(&s.DefaultNexusJobsUrl)
		jobs = append(jobs, s.DefaultNexusJobsUrl)
	}
	for _, d := range s.ScopedNexusJobsUrls {
		canonical(&d.Url)
		jobs = append(jobs, d.Url)
		ok = ok && len(d.Scopes) > 0 && eachOnce(d.Scopes, flowNexusScope)
	}
	for _, h := range s.NexusWebhookSubscriptions {
		hooks = append(hooks, h.SubscriptionId)
	}
	return ok && eachOnce(s.NexusUrls, flowNexusOrigin) && eachOnce(jobs, flowNexusOrigin) && eachOnce(hooks, flowNexusHook)
}

// takesJobs reports whether jobs of the instance may go to url.
func takesJobs(s *flowv1.RuntimeSettings, url, project, instance string) bool {
	return url != "" && url == s.DefaultNexusJobsUrl ||
		slices.ContainsFunc(s.ScopedNexusJobsUrls, func(d *flowv1.NexusJobDestination) bool {
			return d.Url == url && (slices.Contains(d.Scopes, project) || slices.Contains(d.Scopes, instance))
		})
}

func hasSubscription(s *flowv1.RuntimeSettings, id string) bool {
	return slices.ContainsFunc(s.NexusWebhookSubscriptions, func(h *flowv1.NexusWebhookSubscription) bool { return h.SubscriptionId == id })
}

// flowNexusSettings are the settings that came after the first ones.
var flowNexusSettings = []string{
	"nexus_vm_image", "nexus_network", "nexus_worker_shares", "nexus_urls",
	"default_nexus_jobs_url", "scoped_nexus_jobs_urls", "nexus_webhook_subscriptions",
}

// copyNexusSettings sets the Nexus settings of to, and only those, to from's.
func copyNexusSettings(to, from *flowv1.RuntimeSettings) {
	from = proto.Clone(from).(*flowv1.RuntimeSettings)
	for _, name := range flowNexusSettings {
		field := to.ProtoReflect().Descriptor().Fields().ByName(protoreflect.Name(name))
		if from.ProtoReflect().Has(field) {
			to.ProtoReflect().Set(field, from.ProtoReflect().Get(field))
		} else {
			to.ProtoReflect().Clear(field)
		}
	}
}

// flowSettingsJSON has every setting, also the empty ones.
func flowSettingsJSON(s *flowv1.RuntimeSettings) map[string]any {
	raw, err := protojson.MarshalOptions{UseProtoNames: true, EmitUnpopulated: true}.Marshal(s)
	if err != nil {
		panic(err)
	}
	var out map[string]any
	if err := json.Unmarshal(raw, &out); err != nil {
		panic(err)
	}
	return out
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
	nexusSeeded bool
	instances   map[string]flowSettingsStep // by instance
	owners      map[string][]string         // by share, only those with a record
	references  map[string]flowSettingsStep // by id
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

func (s *flowSettingsServer) start(t *testing.T, flags json.RawMessage, withoutNexus bool, reloadError string) bool {
	seed := &flowv1.RuntimeSettings{}
	if err := protojson.Unmarshal(flags, seed); err != nil {
		t.Fatal(err)
	}
	if withoutNexus {
		copyNexusSettings(seed, &flowv1.RuntimeSettings{})
	}
	if !s.initialized {
		if seed.AutoSwitch == flowv1.AutoSwitchMode_AUTO_SWITCH_MODE_UNSPECIFIED {
			seed.AutoSwitch = flowv1.AutoSwitchMode_AUTO_SWITCH_MODE_OFF
		}
		if !checkFlowSettings(seed) {
			return false
		}
		s.settings, s.revision, s.initialized = seed, 1, true
		s.history = map[uint64]*flowv1.RuntimeSettings{1: seed}
		s.held = map[string]bool{}
		s.instances, s.owners, s.references = map[string]flowSettingsStep{}, map[string][]string{}, map[string]flowSettingsStep{}
		s.updatedAt = time.Date(2026, 12, 30, 8, 0, 0, 0, time.UTC)
		s.nexusSeeded = !withoutNexus
	} else if !s.nexusSeeded && !withoutNexus {
		next := proto.Clone(s.settings).(*flowv1.RuntimeSettings)
		copyNexusSettings(next, seed)
		if !checkFlowSettings(next) {
			return false
		}
		s.revision++
		s.settings, s.history[s.revision], s.nexusSeeded = next, next, true
		s.updatedAt, s.updatedBy = time.Date(2026, 12, 30, 8, 0, 0, 0, time.UTC), ""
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

// jobDestination returns where a new job goes, or nil if it is refused.
func (s *flowSettingsServer) jobDestination(job flowSettingsStep) *string {
	url := job.URL
	if url == "" {
		url = s.settings.DefaultNexusJobsUrl
	}
	if !takesJobs(s.settings, url, job.Project, job.Instance) {
		return nil
	}
	return &url
}

// takesAway reports whether next lacks something that is referred to and that
// the settings have now.
func (s *flowSettingsServer) takesAway(next *flowv1.RuntimeSettings) bool {
	for _, ref := range s.references {
		has := func(in *flowv1.RuntimeSettings) [3]bool {
			return [3]bool{
				slices.Contains(in.NexusUrls, ref.Node),
				takesJobs(in, ref.JobsURL, ref.Project, ref.Instance),
				hasSubscription(in, ref.Subscription),
			}
		}
		now, then := has(s.settings), has(next)
		for i := range now {
			if now[i] && !then[i] {
				return true
			}
		}
	}
	return false
}

// sharesAllowed reports whether every instance that gets the default shares may
// use them.
func (s *flowSettingsServer) sharesAllowed(shares []string) bool {
	for _, inst := range s.instances {
		if inst.Shares != nil || inst.Routed && inst.RoutingShares != nil {
			continue
		}
		for _, share := range shares {
			name, _, _ := strings.Cut(share, "/")
			owners, recorded := s.owners[name]
			if recorded && !slices.Contains(owners, inst.Instance) && !slices.Contains(owners, inst.Project) {
				return false
			}
		}
	}
	return true
}

// patch returns the status, the code of a 422 if it has one, and the audit event.
func (s *flowSettingsServer) patch(body json.RawMessage, late bool, reloadError string) (int, string, *flowSettingsAudit) {
	req := &flowv1.PatchRuntimeSettingsRequest{}
	// Strict, unlike wire.Unmarshal: an unknown field is refused.
	if err := protojson.Unmarshal(body, req); err != nil {
		return 422, "", nil
	}
	if req.ExpectedRevision == 0 || req.ExpectedRevision != s.revision {
		return 409, "stale_revision", nil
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
	if req.NexusVmImage != nil {
		next.NexusVmImage = *req.NexusVmImage
	}
	if req.NexusNetwork != nil {
		next.NexusNetwork = *req.NexusNetwork
	}
	if req.NexusWorkerShares != nil {
		next.NexusWorkerShares = req.NexusWorkerShares.Shares
	}
	if req.NexusUrls != nil {
		next.NexusUrls = req.NexusUrls.Urls
	}
	if req.DefaultNexusJobsUrl != nil {
		next.DefaultNexusJobsUrl = *req.DefaultNexusJobsUrl
	}
	if req.ScopedNexusJobsUrls != nil {
		next.ScopedNexusJobsUrls = req.ScopedNexusJobsUrls.Destinations
	}
	if req.NexusWebhookSubscriptions != nil {
		next.NexusWebhookSubscriptions = req.NexusWebhookSubscriptions.Subscriptions
	}
	if !checkFlowSettings(next) {
		return 422, "", nil
	}
	if !slices.Equal(next.NexusWorkerShares, s.settings.NexusWorkerShares) && !s.sharesAllowed(next.NexusWorkerShares) {
		return 422, "", nil
	}
	if s.takesAway(next) {
		return 422, "in_use", nil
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
	was, will := flowSettingsJSON(s.settings), flowSettingsJSON(next)
	for _, name := range flowNexusSettings {
		if !reflect.DeepEqual(was[name], will[name]) {
			changes = append(changes, flowSettingsChange{name, was[name], will[name]})
		}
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
	return 200, "", audit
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
					if ok := s.start(t, step.Flags, step.WithoutNexus, step.ReloadError); ok != step.OK {
						t.Fatalf("step %d: start is %v", i, ok)
					}
				case "patch":
					var status int
					var code string
					status, code, audit = s.patch(step.Body, step.Late, step.ReloadError)
					if status != step.Status {
						t.Fatalf("step %d: status is %d, want %d", i, status, step.Status)
					}
					if code != step.Code || (status == 200) != (step.Answer != nil) {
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
				case "submit":
					if got := s.jobDestination(step); !reflect.DeepEqual(got, step.GoesTo) {
						t.Errorf("step %d: the job goes to %v, want %v", i, got, step.GoesTo)
					}
				case "instance":
					s.instances[step.Instance] = step
				case "resource":
					s.owners[step.Name] = step.Owners
				case "refer":
					s.references[step.ID] = step
				case "unrefer":
					if _, ok := s.references[step.ID]; !ok {
						t.Fatalf("step %d: nothing refers as %q", i, step.ID)
					}
					delete(s.references, step.ID)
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

func TestFlowRuntimeSettingsURLs(t *testing.T) {
	for _, v := range loadFlowSettingsVectors(t).URLs {
		t.Run(v.ID, func(t *testing.T) {
			for name, patch := range map[string]*flowv1.PatchRuntimeSettingsRequest{
				"node":    {NexusUrls: &flowv1.NexusWorkerNodesPatch{Urls: []string{v.Value}}},
				"default": {DefaultNexusJobsUrl: &v.Value},
				"scoped": {ScopedNexusJobsUrls: &flowv1.NexusJobDestinationsPatch{
					Destinations: []*flowv1.NexusJobDestination{{Url: v.Value, Scopes: []string{"prj_1"}}},
				}},
			} {
				s := &flowSettingsServer{}
				s.start(t, json.RawMessage(`{}`), false, "")
				patch.ExpectedRevision = 1
				body, err := wire.Marshal(patch)
				if err != nil {
					t.Fatal(err)
				}
				status, _, _ := s.patch(body, false, "")
				if v.Stored == nil {
					if status != 422 {
						t.Errorf("%s: status is %d", name, status)
					}
					continue
				}
				got := append(slices.Clone(s.settings.NexusUrls), s.settings.DefaultNexusJobsUrl)
				for _, d := range s.settings.ScopedNexusJobsUrls {
					got = append(got, d.Url)
				}
				if status != 200 || !slices.Contains(got, *v.Stored) {
					t.Errorf("%s: status is %d, stored %q, want %q", name, status, got, *v.Stored)
				}
			}
		})
	}
}

func TestFlowRuntimeSettingsPatches(t *testing.T) {
	for _, v := range loadFlowSettingsVectors(t).Patches {
		t.Run(v.ID, func(t *testing.T) {
			s := &flowSettingsServer{}
			s.start(t, json.RawMessage(`{}`), false, "")
			v.Body["expected_revision"] = json.RawMessage(`"1"`)
			body, err := json.Marshal(v.Body)
			if err != nil {
				t.Fatal(err)
			}
			if status, _, _ := s.patch(body, false, ""); status != v.Status {
				t.Errorf("status is %d, want %d", status, v.Status)
			}
		})
	}
}

// No message of the settings has a place for a secret or a path on the host.
func TestFlowRuntimeSettingsHaveNoSecrets(t *testing.T) {
	suspect := regexp.MustCompile(`secret|token|password|credential|key|cert|file|path`)
	var check func(protoreflect.MessageDescriptor)
	check = func(m protoreflect.MessageDescriptor) {
		for i := range m.Fields().Len() {
			f := m.Fields().Get(i)
			if f.Name() != "advertise_notification_path" && suspect.MatchString(string(f.Name())) {
				t.Errorf("%s", f.FullName())
			}
			if f.Message() != nil {
				check(f.Message())
			}
		}
	}
	check((&flowv1.GetRuntimeSettingsResponse{}).ProtoReflect().Descriptor())
	check((&flowv1.PatchRuntimeSettingsRequest{}).ProtoReflect().Descriptor())
	if n := (&flowv1.NexusWebhookSubscription{}).ProtoReflect().Descriptor().Fields().Len(); n != 1 {
		t.Errorf("a subscription has %d fields, want only its ID", n)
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
		`{"expected_revision":"4","nexus_vm_image":"","nexus_network":"","nexus_worker_shares":{},"nexus_urls":{},"default_nexus_jobs_url":"","scoped_nexus_jobs_urls":{},"nexus_webhook_subscriptions":{}}`: {
			ExpectedRevision: 4, NexusVmImage: proto.String(""), NexusNetwork: proto.String(""),
			NexusWorkerShares: &flowv1.NexusWorkerSharesPatch{}, NexusUrls: &flowv1.NexusWorkerNodesPatch{},
			DefaultNexusJobsUrl: proto.String(""), ScopedNexusJobsUrls: &flowv1.NexusJobDestinationsPatch{},
			NexusWebhookSubscriptions: &flowv1.NexusWebhookSubscriptionsPatch{},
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
