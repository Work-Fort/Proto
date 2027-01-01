package wire_test

import (
	"bytes"
	"cmp"
	"encoding/json"
	"math"
	"net/netip"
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

	WithoutWorkerTimeout bool `json:"without_worker_timeout"`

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

	Credentials         map[string][]string `json:"credentials"`
	ConfigDirURLs       []string            `json:"config_dir_urls"`
	DaemonRoutingShares *[]string           `json:"daemon_routing_shares"`
	Unlimited           bool                `json:"unlimited"`
	Origins             json.RawMessage     `json:"origins"`
	Purpose             string              `json:"purpose"`
	Sends               []string            `json:"sends"`
	Asks                []string            `json:"asks"`
	Unavailable         []string            `json:"unavailable"`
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
	WorkerTimeouts []struct {
		ID      string          `json:"id"`
		Value   json.RawMessage `json:"value"`
		Seconds *uint32         `json:"seconds"`
		Stored  *uint32         `json:"stored"`
	} `json:"worker_timeouts"`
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
	OriginAccess []struct {
		ID     string             `json:"id"`
		Method string             `json:"method"`
		Rules  []flowSettingsRule `json:"rules"`
		Status int                `json:"status"`
	} `json:"origin_access"`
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
	flowNexusOrigin = regexp.MustCompile(`^([hH][tT][tT][pP][sS]?)://(\[[0-9A-Fa-f:.]+\]|[A-Za-z0-9._-]+)(?::([1-9][0-9]{0,4}))?/?$`)
	flowNexusHost   = regexp.MustCompile(`^[a-z0-9_](?:[a-z0-9_-]{0,61}[a-z0-9_])?(?:\.[a-z0-9_](?:[a-z0-9_-]{0,61}[a-z0-9_])?)*$`)
	flowNumericHost = regexp.MustCompile(`(?:^|\.)(?:[0-9]+|0x[0-9a-f]*)$`)
	flowFolder      = regexp.MustCompile(`^[a-z0-9][a-z0-9._-]{0,127}$`)
	flowNexusImage  = regexp.MustCompile(`^[A-Za-z0-9]+(?:[._:/-]+[A-Za-z0-9]+)*(?:@sha256:[0-9a-f]{64})?$`)
	flowNexusName   = regexp.MustCompile(`^[A-Za-z0-9][A-Za-z0-9._-]*$`)
	flowNexusShare  = regexp.MustCompile(`^[A-Za-z0-9][A-Za-z0-9._-]*(?:/[A-Za-z0-9_][A-Za-z0-9._-]*)*$`)
	flowNexusScope  = regexp.MustCompile(`^(?:prj|ins)_[A-Za-z0-9_-]+$`)
	flowNexusHook   = regexp.MustCompile(`^wh_[A-Za-z0-9_-]+$`)
)

// canonicalNexusHost returns the form of a lowercase host that Flow stores.
func canonicalNexusHost(host string) (string, bool) {
	if literal, ok := strings.CutPrefix(host, "["); ok {
		ip, err := netip.ParseAddr(strings.TrimSuffix(literal, "]"))
		return "[" + ip.String() + "]", err == nil && ip.Is6() && !ip.Is4In6()
	}
	if flowNumericHost.MatchString(host) {
		ip, err := netip.ParseAddr(host)
		return host, err == nil && ip.Is4()
	}
	return host, len(host) <= 253 && flowNexusHost.MatchString(host)
}

// canonicalNexusURL returns the form of an origin that Flow stores.
func canonicalNexusURL(value string) (string, bool) {
	m := flowNexusOrigin.FindStringSubmatch(value)
	if m == nil {
		return "", false
	}
	scheme, port := strings.ToLower(m[1]), m[3]
	host, ok := canonicalNexusHost(strings.ToLower(m[2]))
	if n, _ := strconv.Atoi(port); !ok || n > 65535 {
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
	// worker_timeout_seconds is seeded.
	timeoutSeeded bool
	instances     map[string]flowSettingsStep // by instance
	owners        map[string][]string         // by share, only those with a record
	references    map[string]flowSettingsStep // by id
	trusted       []*flowv1.TrustedNexusOrigin
	trustedRev    uint64
	trustedAt     time.Time
	trustedBy     string
	// Of this run of Flow.
	applied    uint64
	connected  map[string]bool
	applyError string
	running    map[string]int
	uses       map[flowv1.NexusPurpose][]flowv1.NexusCredential
	routing    *[]string // --nexus-routing-shares
	approveAll bool      // for the tests of single values
	// Over all runs.
	started []string
}

type flowSettingsWake struct {
	id, agent string
	started   bool
}

func (s *flowSettingsServer) start(t *testing.T, step flowSettingsStep) bool {
	flags, withoutNexus, reloadError := step.Flags, step.WithoutNexus, step.ReloadError
	seed := &flowv1.RuntimeSettings{}
	if err := protojson.Unmarshal(flags, seed); err != nil {
		t.Fatal(err)
	}
	if len(seed.NexusUrls) == 0 {
		seed.NexusUrls = step.ConfigDirURLs
	}
	if withoutNexus {
		copyNexusSettings(seed, &flowv1.RuntimeSettings{})
	}
	knowsTimeout := !withoutNexus && !step.WithoutWorkerTimeout
	if !knowsTimeout {
		seed.WorkerTimeoutSeconds = nil
	} else if seed.WorkerTimeoutSeconds == nil {
		seed.WorkerTimeoutSeconds = proto.Uint32(7200)
	}
	uses := map[flowv1.NexusPurpose][]flowv1.NexusCredential{
		flowv1.NexusPurpose_NEXUS_PURPOSE_WORKERS: {flowv1.NexusCredential_NEXUS_CREDENTIAL_WORKER_KEY},
		flowv1.NexusPurpose_NEXUS_PURPOSE_JOBS:    {flowv1.NexusCredential_NEXUS_CREDENTIAL_JOBS_KEY},
	}
	for name, credentials := range step.Credentials {
		purpose := flowv1.NexusPurpose(flowv1.NexusPurpose_value[name])
		if uses[purpose] == nil {
			t.Fatalf("no credentials are given for %q", name)
		}
		uses[purpose] = nil
		for _, c := range credentials {
			uses[purpose] = append(uses[purpose], flowv1.NexusCredential(flowv1.NexusCredential_value[c]))
		}
	}
	uses[flowv1.NexusPurpose_NEXUS_PURPOSE_WEBHOOK_REPLAY] = uses[flowv1.NexusPurpose_NEXUS_PURPOSE_JOBS]
	importsNexus := !s.nexusSeeded && !withoutNexus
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
		s.nexusSeeded, s.timeoutSeeded = !withoutNexus, knowsTimeout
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
	if knowsTimeout && !s.timeoutSeeded {
		next := proto.Clone(s.settings).(*flowv1.RuntimeSettings)
		next.WorkerTimeoutSeconds = seed.WorkerTimeoutSeconds
		s.revision++
		s.settings, s.history[s.revision], s.timeoutSeeded = next, next, true
		s.updatedAt, s.updatedBy = time.Date(2026, 12, 30, 8, 0, 0, 0, time.UTC), ""
	}
	s.uses, s.routing = uses, step.DaemonRoutingShares
	if importsNexus {
		s.seedTrusted()
	}
	s.applied, s.running = 0, map[string]int{"auto_switch": 0, "wake_controller": 0}
	s.connected = map[string]bool{}
	s.apply(s.revision, reloadError)
	return true
}

// seedTrusted approves the servers of the first import, for what they are used for
// there. A node gets no approval that would give it the credential for jobs.
func (s *flowSettingsServer) seedTrusted() {
	for _, url := range s.settings.NexusUrls {
		s.approve(url, flowv1.NexusPurpose_NEXUS_PURPOSE_WORKERS)
	}
	for _, url := range jobURLs(s.settings) {
		s.approve(url, flowv1.NexusPurpose_NEXUS_PURPOSE_JOBS)
		s.approve(url, flowv1.NexusPurpose_NEXUS_PURPOSE_WEBHOOK_REPLAY)
	}
	sortTrusted(s.trusted)
	s.trustedRev, s.trustedAt = 1, time.Date(2026, 12, 30, 8, 0, 0, 0, time.UTC)
}

func (s *flowSettingsServer) approve(url string, purpose flowv1.NexusPurpose) {
	for _, c := range s.uses[purpose] {
		s.trusted = append(s.trusted, &flowv1.TrustedNexusOrigin{Url: url, Credential: c, Purpose: purpose})
	}
}

func sortTrusted(origins []*flowv1.TrustedNexusOrigin) {
	slices.SortFunc(origins, func(a, b *flowv1.TrustedNexusOrigin) int {
		return cmp.Or(cmp.Compare(a.Url, b.Url), cmp.Compare(a.Purpose, b.Purpose), cmp.Compare(a.Credential, b.Credential))
	})
}

func hasTrusted(origins []*flowv1.TrustedNexusOrigin, o *flowv1.TrustedNexusOrigin) bool {
	return slices.ContainsFunc(origins, func(have *flowv1.TrustedNexusOrigin) bool { return proto.Equal(have, o) })
}

// jobURLs returns the job destinations, the default first.
func jobURLs(s *flowv1.RuntimeSettings) []string {
	var out []string
	if s.DefaultNexusJobsUrl != "" {
		out = append(out, s.DefaultNexusJobsUrl)
	}
	for _, d := range s.ScopedNexusJobsUrls {
		out = append(out, d.Url)
	}
	return out
}

// mayContact reports whether url is approved for the purpose with everything that
// Flow would send.
func (s *flowSettingsServer) mayContact(url string, purpose flowv1.NexusPurpose) bool {
	return len(s.missing(url, purpose)) == 0
}

// missing returns the credentials in use for the purpose that url isn't approved for.
func (s *flowSettingsServer) missing(url string, purpose flowv1.NexusPurpose) []flowv1.NexusCredential {
	if s.approveAll {
		return nil
	}
	return slices.DeleteFunc(slices.Clone(s.uses[purpose]), func(c flowv1.NexusCredential) bool {
		return hasTrusted(s.trusted, &flowv1.TrustedNexusOrigin{Url: url, Credential: c, Purpose: purpose})
	})
}

// untrusted returns the settings with a server that isn't approved for its use.
func (s *flowSettingsServer) untrusted(settings *flowv1.RuntimeSettings) []string {
	var scoped []string
	for _, d := range settings.ScopedNexusJobsUrls {
		scoped = append(scoped, d.Url)
	}
	var out []string
	check := func(setting string, purpose flowv1.NexusPurpose, urls []string) {
		if slices.ContainsFunc(urls, func(url string) bool { return url != "" && !s.mayContact(url, purpose) }) {
			out = append(out, setting)
		}
	}
	check("nexus_urls", flowv1.NexusPurpose_NEXUS_PURPOSE_WORKERS, settings.NexusUrls)
	check("default_nexus_jobs_url", flowv1.NexusPurpose_NEXUS_PURPOSE_JOBS, []string{settings.DefaultNexusJobsUrl})
	check("scoped_nexus_jobs_urls", flowv1.NexusPurpose_NEXUS_PURPOSE_JOBS, scoped)
	return out
}

// blocked returns the servers in use that Flow may send nothing to.
func (s *flowSettingsServer) blocked() []*flowv1.NexusBlockedUse {
	if s.settings == nil {
		return nil
	}
	workers, jobs := slices.Clone(s.settings.NexusUrls), jobURLs(s.settings)
	replays := slices.Concat(jobs, workers)
	pinned := map[flowv1.NexusPurpose]map[string]uint32{
		flowv1.NexusPurpose_NEXUS_PURPOSE_WORKERS: {},
		flowv1.NexusPurpose_NEXUS_PURPOSE_JOBS:    {},
	}
	for _, ref := range s.references {
		if ref.Node != "" {
			workers = append(workers, ref.Node)
			pinned[flowv1.NexusPurpose_NEXUS_PURPOSE_WORKERS][ref.Node]++
		}
		if ref.JobsURL != "" {
			jobs = append(jobs, ref.JobsURL)
			pinned[flowv1.NexusPurpose_NEXUS_PURPOSE_JOBS][ref.JobsURL]++
		}
	}
	var out []*flowv1.NexusBlockedUse
	for purpose, urls := range map[flowv1.NexusPurpose][]string{
		flowv1.NexusPurpose_NEXUS_PURPOSE_WORKERS:        workers,
		flowv1.NexusPurpose_NEXUS_PURPOSE_JOBS:           jobs,
		flowv1.NexusPurpose_NEXUS_PURPOSE_WEBHOOK_REPLAY: replays,
	} {
		slices.Sort(urls)
		for _, url := range slices.Compact(urls) {
			if missing := s.missing(url, purpose); len(missing) > 0 {
				out = append(out, &flowv1.NexusBlockedUse{
					Url: url, Purpose: purpose, MissingApprovals: missing, BlockedReferences: pinned[purpose][url],
				})
			}
		}
	}
	slices.SortFunc(out, func(a, b *flowv1.NexusBlockedUse) int {
		return cmp.Or(cmp.Compare(a.Url, b.Url), cmp.Compare(a.Purpose, b.Purpose))
	})
	return out
}

// patchTrusted is patch for the trusted origins.
func (s *flowSettingsServer) patchTrusted(body json.RawMessage) (int, string, *flowSettingsAudit) {
	req := &flowv1.PatchTrustedNexusOriginsRequest{}
	if err := protojson.Unmarshal(body, req); err != nil {
		return 422, "", nil
	}
	for _, o := range slices.Concat(req.Add, req.Remove) {
		url, ok := canonicalNexusURL(o.Url)
		if !ok || o.Credential <= 0 || flowv1.NexusCredential_name[int32(o.Credential)] == "" ||
			o.Purpose <= 0 || flowv1.NexusPurpose_name[int32(o.Purpose)] == "" {
			return 422, "", nil
		}
		o.Url = url
	}
	if slices.ContainsFunc(req.Add, func(o *flowv1.TrustedNexusOrigin) bool { return hasTrusted(req.Remove, o) }) {
		return 422, "", nil
	}
	if req.ExpectedRevision == 0 || req.ExpectedRevision != s.trustedRev {
		return 409, "stale_revision", nil
	}
	var next []*flowv1.TrustedNexusOrigin
	for _, o := range s.trusted {
		if !hasTrusted(req.Remove, o) {
			next = append(next, o)
		}
	}
	changed := len(next) != len(s.trusted)
	for _, o := range req.Add {
		if !hasTrusted(next, o) {
			next, changed = append(next, o), true
		}
	}
	var audit *flowSettingsAudit
	if changed {
		sortTrusted(next)
		was := trustedJSON(s.trusted)
		s.trusted = next
		s.trustedRev++
		s.trustedAt, s.trustedBy = time.Date(2026, 12, 30, 9, 0, 0, 0, time.UTC), "root"
		audit = &flowSettingsAudit{"root", protojsonUint(s.trustedRev), []flowSettingsChange{{"trusted_nexus_origins", was, trustedJSON(next)}}}
	}
	s.apply(s.revision, "")
	return 200, "", audit
}

// trustedJSON is the list in an audit event.
func trustedJSON(origins []*flowv1.TrustedNexusOrigin) any {
	raw, err := protojson.MarshalOptions{UseProtoNames: true, EmitUnpopulated: true}.Marshal(&flowv1.GetTrustedNexusOriginsResponse{Origins: origins})
	if err != nil {
		panic(err)
	}
	var out map[string]any
	if err := json.Unmarshal(raw, &out); err != nil {
		panic(err)
	}
	return out["origins"]
}

func (s *flowSettingsServer) getTrusted() *flowv1.GetTrustedNexusOriginsResponse {
	out := &flowv1.GetTrustedNexusOriginsResponse{
		Origins: s.trusted, Revision: s.trustedRev, UpdatedAt: timestamppb.New(s.trustedAt), UpdatedBy: s.trustedBy,
		Blocked: s.blocked(),
	}
	for purpose := flowv1.NexusPurpose_NEXUS_PURPOSE_WORKERS; purpose <= flowv1.NexusPurpose_NEXUS_PURPOSE_WEBHOOK_REPLAY; purpose++ {
		out.CredentialsInUse = append(out.CredentialsInUse, &flowv1.NexusCredentialUse{Purpose: purpose, Credentials: s.uses[purpose]})
	}
	return out
}

// contact returns what Flow sends to url for the purpose: nil if it sends nothing.
func (s *flowSettingsServer) contact(url, purpose string) []string {
	p := flowv1.NexusPurpose(flowv1.NexusPurpose_value[purpose])
	if !s.mayContact(url, p) {
		return nil
	}
	var out []string
	for _, c := range s.uses[p] {
		out = append(out, c.String())
	}
	return out
}

// replay returns whom Flow asks for missed webhook events, and whose are unavailable.
func (s *flowSettingsServer) replay() (asks, unavailable []string) {
	for _, url := range slices.Concat(jobURLs(s.settings), s.settings.NexusUrls) {
		if slices.Contains(asks, url) || slices.Contains(unavailable, url) {
			continue
		}
		if s.mayContact(url, flowv1.NexusPurpose_NEXUS_PURPOSE_WEBHOOK_REPLAY) {
			asks = append(asks, url)
		} else {
			unavailable = append(unavailable, url)
		}
	}
	return asks, unavailable
}

// reconcile returns the server that Flow contacts for a run or job, only ever the one
// it is pinned to, or nil if that is blocked.
func (s *flowSettingsServer) reconcile(id string) *string {
	ref := s.references[id]
	url, purpose := ref.Node, flowv1.NexusPurpose_NEXUS_PURPOSE_WORKERS
	if url == "" {
		url, purpose = ref.JobsURL, flowv1.NexusPurpose_NEXUS_PURPOSE_JOBS
	}
	if !s.mayContact(url, purpose) {
		return nil
	}
	return &url
}

// admit records a new reference, unless the settings lack what it refers to.
func (s *flowSettingsServer) admit(ref flowSettingsStep) bool {
	if ref.Node != "" && !(slices.Contains(s.settings.NexusUrls, ref.Node) && s.mayContact(ref.Node, flowv1.NexusPurpose_NEXUS_PURPOSE_WORKERS)) ||
		ref.JobsURL != "" && !(takesJobs(s.settings, ref.JobsURL, ref.Project, ref.Instance) && s.mayContact(ref.JobsURL, flowv1.NexusPurpose_NEXUS_PURPOSE_JOBS)) ||
		ref.Subscription != "" && !hasSubscription(s.settings, ref.Subscription) {
		return false
	}
	s.references[ref.ID] = ref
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
	// A missing approval holds back only the use of that server.
	bad := s.untrusted(settings)
	if len(bad) > 0 {
		s.applyError = bad[0] + " has a server that is not approved for the credentials in use"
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
	if len(bad) == 0 {
		s.applied = revision
	}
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
	if !takesJobs(s.settings, url, job.Project, job.Instance) || !s.mayContact(url, flowv1.NexusPurpose_NEXUS_PURPOSE_JOBS) {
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

// baseShares returns the shares of the instance's workers with these defaults, and
// whether they are the defaults.
func (s *flowSettingsServer) baseShares(inst flowSettingsStep, defaults []string) ([]string, bool) {
	switch {
	case inst.Routed && inst.RoutingShares != nil:
		return *inst.RoutingShares, false
	case inst.Routed && s.routing != nil:
		return *s.routing, false
	case inst.Shares != nil:
		return *inst.Shares, false
	}
	return defaults, true
}

// mayUse reports whether workers of the instance may use the share. Without a
// record, only the shares that Flow gives out by default are open.
func (s *flowSettingsServer) mayUse(inst flowSettingsStep, share string, defaults []string) bool {
	records := []string{share}
	if parent, folder, ok := strings.Cut(share, "/"); ok && flowFolder.MatchString(folder) {
		records = append(records, parent+"/*")
	}
	recorded := false
	for _, name := range records {
		owners, ok := s.owners[name]
		if slices.Contains(owners, inst.Instance) || slices.Contains(owners, inst.Project) {
			return true
		}
		recorded = recorded || ok
	}
	return inst.Unlimited || !recorded && (slices.Contains(defaults, share) || s.routing != nil && slices.Contains(*s.routing, share))
}

// sharesAllowed reports whether every instance that gets the default shares may
// use them.
func (s *flowSettingsServer) sharesAllowed(defaults []string) bool {
	for _, inst := range s.instances {
		if _, usesDefaults := s.baseShares(inst, defaults); usesDefaults && !s.mayLaunch(inst, defaults) {
			return false
		}
	}
	return true
}

func (s *flowSettingsServer) mayLaunch(inst flowSettingsStep, defaults []string) bool {
	shares, _ := s.baseShares(inst, defaults)
	return !slices.ContainsFunc(shares, func(share string) bool { return !s.mayUse(inst, share, defaults) })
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
	if req.WorkerTimeoutSeconds != nil {
		next.WorkerTimeoutSeconds = req.WorkerTimeoutSeconds
	}
	if !checkFlowSettings(next) {
		return 422, "", nil
	}
	was, will := flowSettingsJSON(s.settings), flowSettingsJSON(next)
	for _, name := range s.untrusted(next) {
		if !reflect.DeepEqual(was[name], will[name]) {
			return 422, "untrusted_origin", nil
		}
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
	for _, name := range append(slices.Clone(flowNexusSettings), "worker_timeout_seconds") {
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
				before, beforeTrusted := s.get(), s.getTrusted()
				var audit *flowSettingsAudit
				switch step.Do {
				case "start":
					if ok := s.start(t, step); ok != step.OK {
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
				case "trust":
					var status int
					var code string
					status, code, audit = s.patchTrusted(step.Body)
					if status != step.Status || code != step.Code || (status == 200) != (step.Origins != nil) {
						t.Fatalf("step %d: status is %d with code %q, want %d with %q", i, status, code, step.Status, step.Code)
					}
					if status != 200 && (!proto.Equal(before, s.get()) || !proto.Equal(beforeTrusted, s.getTrusted())) {
						t.Errorf("step %d: a refused PATCH changed something", i)
					}
				case "contact":
					if got := s.contact(step.URL, step.Purpose); !slices.Equal(got, step.Sends) {
						t.Errorf("step %d: sends %v, want %v", i, got, step.Sends)
					}
				case "replay":
					if asks, not := s.replay(); !slices.Equal(asks, step.Asks) || !slices.Equal(not, step.Unavailable) {
						t.Errorf("step %d: asks %v but not %v, want %v but not %v", i, asks, not, step.Asks, step.Unavailable)
					}
				case "reconcile":
					if _, ok := s.references[step.ID]; !ok {
						t.Fatalf("step %d: nothing refers as %q", i, step.ID)
					}
					if got := s.reconcile(step.ID); !reflect.DeepEqual(got, step.GoesTo) {
						t.Errorf("step %d: contacts %v, want %v", i, got, step.GoesTo)
					}
				case "admit":
					if ok := s.admit(step); ok != step.OK {
						t.Errorf("step %d: admitted is %v", i, ok)
					}
				case "launch":
					if ok := s.mayLaunch(s.instances[step.Instance], s.settings.NexusWorkerShares); ok != step.OK {
						t.Errorf("step %d: launched is %v", i, ok)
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
				if step.Origins != nil {
					want := decodeStrict(t, "workfort.flow.v1.GetTrustedNexusOriginsResponse", step.Origins)
					checkBinary(t, want)
					if got := s.getTrusted(); !proto.Equal(got, want) {
						t.Errorf("step %d:\n got %v\nwant %v", i, got, want)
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
				s := &flowSettingsServer{approveAll: true}
				s.start(t, flowSettingsStep{Flags: json.RawMessage(`{}`)})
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
			s := &flowSettingsServer{approveAll: true}
			s.start(t, flowSettingsStep{Flags: json.RawMessage(`{}`)})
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

// An explicit 0 (unlimited) is never the same as an absent field.
func TestFlowRuntimeSettingsWorkerTimeouts(t *testing.T) {
	for _, v := range loadFlowSettingsVectors(t).WorkerTimeouts {
		t.Run(v.ID, func(t *testing.T) {
			fields := map[string]json.RawMessage{}
			if v.Value != nil {
				fields["worker_timeout_seconds"] = v.Value
			}
			body, err := json.Marshal(fields)
			if err != nil {
				t.Fatal(err)
			}
			want := `{}`
			if v.Seconds != nil {
				want = `{"worker_timeout_seconds":` + strconv.FormatUint(uint64(*v.Seconds), 10) + `}`
			}
			for _, m := range []proto.Message{&flowv1.RuntimeSettings{}, &flowv1.PatchRuntimeSettingsRequest{}} {
				if err := wire.Unmarshal(body, m); (err == nil) != (v.Stored != nil) {
					t.Fatalf("%T: reading %s: %v", m, body, err)
				} else if err != nil {
					continue
				}
				checkBinary(t, m)
				field := m.ProtoReflect().Descriptor().Fields().ByName("worker_timeout_seconds")
				if has := m.ProtoReflect().Has(field); has != (v.Seconds != nil) {
					t.Errorf("%T: present is %v", m, has)
				}
				if got, err := wire.Marshal(m); err != nil || string(got) != want {
					t.Errorf("%T: wrote %s (%v), want %s", m, got, err, want)
				}
			}

			s := &flowSettingsServer{}
			s.start(t, flowSettingsStep{Flags: json.RawMessage(`{"worker_timeout_seconds":3600}`)})
			fields["expected_revision"] = json.RawMessage(`"1"`)
			if body, err = json.Marshal(fields); err != nil {
				t.Fatal(err)
			}
			status, stored := 200, uint32(3600)
			if v.Stored == nil {
				status = 422
			} else {
				stored = *v.Stored
			}
			if got, _, _ := s.patch(body, false, ""); got != status {
				t.Errorf("status is %d, want %d", got, status)
			}
			if got := s.settings.WorkerTimeoutSeconds; got == nil || *got != stored {
				t.Errorf("stored %v, want %d", got, stored)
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
	// These say which kind of credential, as an enum, and nothing more about it.
	for _, m := range []proto.Message{&flowv1.GetTrustedNexusOriginsResponse{}, &flowv1.PatchTrustedNexusOriginsRequest{}} {
		fields := m.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			if f := fields.Get(i); f.Message() != nil {
				for j := range f.Message().Fields().Len() {
					if in := f.Message().Fields().Get(j); suspect.MatchString(string(in.Name())) && in.Kind() != protoreflect.EnumKind {
						t.Errorf("%s", in.FullName())
					}
				}
			}
		}
	}
	if n := (&flowv1.NexusWebhookSubscription{}).ProtoReflect().Descriptor().Fields().Len(); n != 1 {
		t.Errorf("a subscription has %d fields, want only its ID", n)
	}
}

// A PATCH writes an explicit false, 0 or OFF and leaves out what is unset.
func TestFlowRuntimeSettingsPatchPresence(t *testing.T) {
	for want, req := range map[string]*flowv1.PatchRuntimeSettingsRequest{
		`{"expected_revision":"4"}`:                               {ExpectedRevision: 4},
		`{"expected_revision":"4","worker_timeout_seconds":0}`:    {ExpectedRevision: 4, WorkerTimeoutSeconds: proto.Uint32(0)},
		`{"expected_revision":"4","worker_timeout_seconds":7200}`: {ExpectedRevision: 4, WorkerTimeoutSeconds: proto.Uint32(7200)},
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

// gives reports whether the rule gives a right of the settings or the policy: only
// a global rule does, by name, with "*" or policy:super_admin, or with
// policy:operate, which gives all but policy:super_admin.
func (r flowSettingsRule) gives(right string) bool {
	has := func(c string) bool { return slices.Contains(r.Capabilities, c) }
	return r.global() && (has(right) || has("*") || has("policy:super_admin") ||
		has("policy:operate") && right != "policy:super_admin")
}

func (r flowSettingsRule) global() bool { return r.Project == "*" && len(r.Instances) == 0 }

func (r flowSettingsRule) names() bool {
	return slices.ContainsFunc(flowSettingsRights, func(right string) bool { return slices.Contains(r.Capabilities, right) })
}

// superAdmins returns who has policy:super_admin: the entries of the rules, and the
// members of their groups.
func (p flowSettingsPolicy) superAdmins() map[string]bool {
	out := map[string]bool{}
	for _, r := range p.superRules() {
		for _, entry := range r.Principals {
			out[entry] = true
			if group, ok := strings.CutPrefix(entry, "group:"); ok {
				for _, member := range p.Groups[group] {
					out[member] = true
				}
			}
		}
	}
	return out
}

// superRules returns the rules that give policy:super_admin.
func (p flowSettingsPolicy) superRules() []flowSettingsRule {
	return slices.DeleteFunc(slices.Clone(p.Rules), func(r flowSettingsRule) bool { return !r.gives("policy:super_admin") })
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

func TestFlowTrustedNexusOriginsAccess(t *testing.T) {
	// Any one of these is enough.
	need := map[string][]string{
		"GET":   {"settings:read", "policy:operate", "policy:super_admin"},
		"PATCH": {"policy:operate", "policy:super_admin"},
	}
	for _, v := range loadFlowSettingsVectors(t).OriginAccess {
		t.Run(v.ID, func(t *testing.T) {
			if need[v.Method] == nil {
				t.Fatalf("unknown method %q", v.Method)
			}
			status := 403
			for _, right := range need[v.Method] {
				if slices.ContainsFunc(v.Rules, func(r flowSettingsRule) bool { return r.gives(right) }) {
					status = 200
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
			// The only thing that policy:operate may not change.
			same := reflect.DeepEqual(v.Before.superAdmins(), v.After.superAdmins()) &&
				reflect.DeepEqual(v.Before.superRules(), v.After.superRules())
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
