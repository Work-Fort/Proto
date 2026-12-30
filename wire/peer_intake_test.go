package wire_test

import (
	"cmp"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"maps"
	"net/url"
	"os"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"
	"unicode"
	"unicode/utf8"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/known/timestamppb"

	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

type intakeTemplate struct {
	FirstStep  string `json:"first_step"`
	ReviewStep string `json:"review_step"`
	Steps      map[string]struct {
		Type              string
		Worker            bool
		TimedWake         bool `json:"timed_wake"`
		Review            bool
		Publishes         bool
		Closed            bool
		ApproverRoleID    string `json:"approver_role_id"`
		RequiredApprovers int    `json:"required_approvers"`
		SubjectKind       string `json:"subject_kind"`
	}
	Transitions [][2]string
}

type intakeWorld struct {
	FortID           string `json:"fort_id"`
	CombineAvailable bool   `json:"combine_available"`
	Principals       map[string]struct {
		Kind   string
		Grants []struct{ Capability, Instance string }
	}
	Instances map[string]struct {
		Template string
		RepoID   string `json:"repo_id"`
		Peers    map[string]struct {
			SourceFortID   string `json:"source_fort_id"`
			FetchPrincipal string `json:"fetch_principal"`
		}
	}
	// Receipts by repository and import ID.
	Imports map[string]map[string]map[string]any
}

type intakeStep struct {
	Set  json.RawMessage
	Move *struct {
		WorkItemID string `json:"work_item_id"`
		To         string
	}
	Delete *struct {
		WorkItemID string `json:"work_item_id"`
	}
	Restart bool

	As               string
	Method, Path     string
	Body             json.RawMessage
	Status           int
	Code             string
	Fields           []string
	Response         json.RawMessage
	WorkItems        int         `json:"work_items"`
	DuringImportRead *intakeStep `json:"during_import_read"`
}

type intakeVectors struct {
	Requests map[string]json.RawMessage
	Payloads []struct {
		ID, Base      string
		Patch         json.RawMessage
		Valid         bool
		PayloadSHA256 string `json:"payload_sha256"`
	}
	Template  json.RawMessage
	Templates []struct {
		ID               string
		Patch            json.RawMessage
		SupportsFixOffer bool `json:"supports_fix_offer"`
	}
	World     json.RawMessage
	Scenarios []struct {
		ID    string
		Steps []intakeStep
	}
	Binding      json.RawMessage
	GateSubjects []struct {
		ID, Kind, Ref, Digest string
		Details               []json.RawMessage
		Action                map[string]string
	} `json:"gate_subjects"`
	Subjects []struct {
		ID             string
		Patch, Subject json.RawMessage
		Action         map[string]string
	}
	Checks []struct {
		ID, At           string
		ReceiptPatch     json.RawMessage `json:"receipt_patch"`
		BranchTip        string          `json:"branch_tip"`
		ApprovedDigest   string          `json:"approved_digest"`
		CombineAvailable *bool           `json:"combine_available"`
		Code             string
	}
}

func loadIntakeVectors(t *testing.T) intakeVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/flow_peer_intake.json")
	if err != nil {
		t.Fatal(err)
	}
	var v intakeVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Payloads) == 0 || len(v.Templates) == 0 || len(v.Scenarios) == 0 || len(v.GateSubjects) == 0 || len(v.Subjects) == 0 || len(v.Checks) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// mergePatch applies a JSON merge patch (RFC 7396).
func mergePatch(t *testing.T, doc, patch json.RawMessage) json.RawMessage {
	t.Helper()
	if patch == nil {
		return doc
	}
	var merge func(d, p any) any
	merge = func(d, p any) any {
		pm, ok := p.(map[string]any)
		if !ok {
			return p
		}
		out := map[string]any{}
		if dm, ok := d.(map[string]any); ok {
			maps.Copy(out, dm)
		}
		for k, v := range pm {
			if v == nil {
				delete(out, k)
			} else {
				out[k] = merge(out[k], v)
			}
		}
		return out
	}
	var d, p any
	if err := cmp.Or(json.Unmarshal(doc, &d), json.Unmarshal(patch, &p)); err != nil {
		t.Fatal(err)
	}
	out, err := json.Marshal(merge(d, p))
	if err != nil {
		t.Fatal(err)
	}
	return out
}

func unmarshalJSON[T any](t *testing.T, raw json.RawMessage) T {
	t.Helper()
	var v T
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	return v
}

// canonicalSHA256 is the digest of "Payload digest" over fields.
func canonicalSHA256(fields ...string) string {
	h := sha256.New()
	for _, f := range fields {
		fmt.Fprintf(h, "%d:%s\n", len(f), f)
	}
	return hex.EncodeToString(h.Sum(nil))
}

func payloadSHA256(r *flowv1.SubmitPeerIntakeRequest) string {
	o := r.GetRevisionOffer()
	return canonicalSHA256("workfort.flow.peer-intake-payload.v1", r.GetHandoffId(), r.GetKind().String(),
		r.GetTitle(), r.GetSummary(), r.GetSeverity(), r.GetSourceRef(),
		o.GetOfferId(), o.GetSourceRepoId(), o.GetTargetRepoId(), o.GetBaseSha(), o.GetHeadSha(), o.GetBundleSha256())
}

// Go's $ without (?m) matches only at the end of the text.
var (
	intakeIDRE     = regexp.MustCompile(`^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$`)
	intakeOpaqueRE = regexp.MustCompile(`^[!-~]{1,200}$`)
	commitSHARE    = regexp.MustCompile(`^[0-9a-f]{40}$`)
	bareSHA256RE   = regexp.MustCompile(`^[0-9a-f]{64}$`)
)

func cleanText(s string, multiline bool) bool {
	return !strings.ContainsFunc(s, func(r rune) bool {
		return unicode.IsControl(r) && !(multiline && (r == '\n' || r == '\t')) ||
			r >= 0x202a && r <= 0x202e || r >= 0x2066 && r <= 0x2069
	})
}

func validPriority(s string) bool {
	return slices.Contains([]string{"", "critical", "high", "normal", "low"}, s)
}

// parseSubmission reads a submission as "Submitting" demands; nil if refused.
func parseSubmission(raw []byte) *flowv1.SubmitPeerIntakeRequest {
	var r flowv1.SubmitPeerIntakeRequest
	if protojson.Unmarshal(raw, &r) != nil {
		return nil
	}
	ok := intakeIDRE.MatchString(r.GetHandoffId()) &&
		strings.TrimSpace(r.GetTitle()) != "" && utf8.RuneCountInString(r.GetTitle()) <= 200 && cleanText(r.GetTitle(), false) &&
		len(r.GetSummary()) <= 16384 && cleanText(r.GetSummary(), true) && validPriority(r.GetSeverity()) &&
		utf8.RuneCountInString(r.GetSourceRef()) <= 200 && cleanText(r.GetSourceRef(), false)
	o := r.GetRevisionOffer()
	switch r.GetKind() {
	case flowv1.PeerIntakeKind_PEER_INTAKE_KIND_ISSUE:
		ok = ok && o == nil
	case flowv1.PeerIntakeKind_PEER_INTAKE_KIND_FIX_OFFER:
		ok = ok && intakeOpaqueRE.MatchString(o.GetOfferId()) &&
			intakeOpaqueRE.MatchString(o.GetSourceRepoId()) && intakeOpaqueRE.MatchString(o.GetTargetRepoId()) &&
			commitSHARE.MatchString(o.GetBaseSha()) && commitSHARE.MatchString(o.GetHeadSha()) &&
			o.GetBaseSha() != o.GetHeadSha() && bareSHA256RE.MatchString(o.GetBundleSha256())
	default:
		ok = false
	}
	if !ok {
		return nil
	}
	return &r
}

// supportsFixOffer is the check of the template in "Deciding".
func (tpl intakeTemplate) supportsFixOffer() bool {
	review, ok := tpl.Steps[tpl.ReviewStep]
	if !ok || review.Type != "task" || review.Worker || review.TimedWake {
		return false
	}
	gated := false
	seen := map[string]bool{tpl.ReviewStep: true}
	for todo := []string{tpl.ReviewStep}; len(todo) > 0; todo = todo[1:] {
		s := tpl.Steps[todo[0]]
		if s.Type == "gate" && s.ApproverRoleID != "" && s.RequiredApprovers >= 1 && s.SubjectKind == "peer-revision" {
			gated = true
			continue
		}
		if s.Publishes {
			return false
		}
		for _, tr := range tpl.Transitions {
			if tr[0] == todo[0] && !seen[tr[1]] {
				seen[tr[1]] = true
				todo = append(todo, tr[1])
			}
		}
	}
	return gated
}

// bindingLabels are the names shared by PeerRevisionBinding and the receipt of
// Combine, in the order of the details of the subject, with their labels there.
var bindingLabels = [][2]string{
	{"import_id", "Import ID"},
	{"offer_id", "Offer ID"},
	{"source_fort_id", "Source Fort ID"},
	{"source_repo_id", "Source repo ID"},
	{"target_fort_id", "Target Fort ID"},
	{"target_repo_id", "Target repo ID"},
	{"peer_principal", "Peer principal"},
	{"base_sha", "Base SHA"},
	{"head_sha", "Head SHA"},
	{"head_tree_sha", "Head tree SHA"},
	{"bundle_sha256", "Bundle SHA-256"},
	{"quarantine_ref", "Quarantine ref"},
}

func bindingField(b *flowv1.PeerRevisionBinding, name string) string {
	m := b.ProtoReflect()
	return m.Get(m.Descriptor().Fields().ByName(protoreflect.Name(name))).String()
}

// gateSubjectDigest is the digest of "Subject digest".
func gateSubjectDigest(s *flowv1.ApprovalSubject, action map[string]string) string {
	fields := []string{"workfort.flow.gate-subject.1", s.GetKind(), s.GetRef(), strconv.Itoa(len(s.GetDetails()))}
	for _, d := range s.GetDetails() {
		fields = append(fields, d.GetKey(), d.GetLabel(), d.GetValue())
	}
	fields = append(fields, strconv.Itoa(len(action)))
	for _, k := range slices.Sorted(maps.Keys(action)) {
		fields = append(fields, k, action[k])
	}
	return canonicalSHA256(fields...)
}

// peerRevisionSubject returns the subject of a binding and its action.
func peerRevisionSubject(b *flowv1.PeerRevisionBinding) (*flowv1.ApprovalSubject, map[string]string) {
	s := &flowv1.ApprovalSubject{Kind: "peer-revision", Ref: b.GetHeadSha()}
	action := map[string]string{}
	for _, l := range bindingLabels {
		action[l[0]] = bindingField(b, l[0])
		s.Details = append(s.Details, &flowv1.ApprovalSubjectDetail{Key: l[0], Label: l[1], Value: action[l[0]]})
	}
	s.Digest = gateSubjectDigest(s, action)
	return s, action
}

// intakeFort is a small Flow that follows peer_intake.proto.
type intakeFort struct {
	t         *testing.T
	templates map[string]intakeTemplate
	world     intakeWorld
	now       *timestamppb.Timestamp
	intakes   []*flowv1.PeerIntakeRecord
	items     []*flowv1.WorkItem
	created   int
}

type intakeAnswer struct {
	status int
	code   string
	fields []string
	body   proto.Message
}

func refuse(status int, code string, fields ...string) intakeAnswer {
	return intakeAnswer{status: status, code: code, fields: fields}
}

// has reports whether principal has a capability on an instance. A wildcard
// never gives peer:intake.
func (f *intakeFort) has(principal, capability, instance string) bool {
	for _, g := range f.world.Principals[principal].Grants {
		if (g.Instance == "*" || g.Instance == instance) &&
			(g.Capability == capability || g.Capability == "*" && capability != "peer:intake") {
			return true
		}
	}
	return false
}

func (f *intakeFort) isPeer(principal string) bool {
	for _, i := range f.world.Instances {
		if _, ok := i.Peers[principal]; ok {
			return true
		}
	}
	return false
}

func intakeReceipt(r *flowv1.PeerIntakeRecord) *flowv1.PeerIntakeReceipt {
	return &flowv1.PeerIntakeReceipt{
		HandoffId: r.HandoffId, InstanceId: r.InstanceId, Kind: r.Kind, State: r.State, PayloadSha256: r.PayloadSha256,
		PublicNote: r.PublicNote, ReceivedAt: r.ReceivedAt, UpdatedAt: r.UpdatedAt,
	}
}

var intakePathRE = regexp.MustCompile(`^/v1/instances/([^/]+)/(peer-intakes?)(?:/([^/]+))?(?:/(accept|decline))?$`)

func (f *intakeFort) handle(s intakeStep) intakeAnswer {
	path, query, _ := strings.Cut(s.Path, "?")
	m := intakePathRE.FindStringSubmatch(path)
	if m == nil {
		f.t.Fatalf("no route %s", s.Path)
	}
	instance, id := m[1], m[3]
	if s.As == "" {
		return refuse(401, "unauthenticated")
	}
	denied := refuse(403, "permission_denied")
	switch s.Method + " " + m[2] + " " + m[4] {
	case "POST peer-intake ", "GET peer-intake ":
		if _, listed := f.world.Instances[instance].Peers[s.As]; !listed || !f.has(s.As, "peer:intake", instance) {
			return denied
		}
		if s.Method == "GET" {
			if r := f.byKey(s.As, instance, id); r != nil && f.sameFort(r) {
				return intakeAnswer{status: 200, body: intakeReceipt(r)}
			}
			return refuse(404, "not_found")
		}
		return f.submit(s, instance)
	case "GET peer-intakes ":
		if f.isPeer(s.As) || !f.has(s.As, "work_item:read", instance) {
			return denied
		}
		return f.list(instance, query)
	case "POST peer-intakes accept", "POST peer-intakes decline":
		if f.isPeer(s.As) || !f.has(s.As, "work_item:read", instance) || !f.has(s.As, "work_item:write", instance) {
			return denied
		}
		i := slices.IndexFunc(f.intakes, func(r *flowv1.PeerIntakeRecord) bool { return r.IntakeId == id && r.InstanceId == instance })
		if i < 0 {
			return refuse(404, "not_found")
		}
		if m[4] == "decline" {
			return f.decline(s, f.intakes[i])
		}
		return f.accept(s, f.intakes[i])
	}
	f.t.Fatalf("no route %s %s", s.Method, s.Path)
	return intakeAnswer{}
}

func (f *intakeFort) byKey(principal, instance, handoff string) *flowv1.PeerIntakeRecord {
	for _, r := range f.intakes {
		if r.SenderPrincipal == principal && r.InstanceId == instance && r.HandoffId == handoff {
			return r
		}
	}
	return nil
}

// sameFort reports whether the sender still stands for the fort it submitted for.
func (f *intakeFort) sameFort(r *flowv1.PeerIntakeRecord) bool {
	return f.world.Instances[r.InstanceId].Peers[r.SenderPrincipal].SourceFortID == r.SourceFortId
}

func (f *intakeFort) submit(s intakeStep, instance string) intakeAnswer {
	req := parseSubmission(s.Body)
	if req == nil {
		return refuse(400, "invalid_request")
	}
	digest := payloadSHA256(req)
	if r := f.byKey(s.As, instance, req.HandoffId); r != nil {
		if !f.sameFort(r) || r.PayloadSha256 != digest {
			return refuse(409, "idempotency_conflict")
		}
		return intakeAnswer{status: 200, body: intakeReceipt(r)}
	}
	r := &flowv1.PeerIntakeRecord{
		IntakeId: fmt.Sprintf("pin_%d", len(f.intakes)+1), InstanceId: instance, HandoffId: req.HandoffId, Kind: req.Kind,
		State:           flowv1.PeerIntakeState_PEER_INTAKE_STATE_PENDING_ACCEPTANCE,
		SenderPrincipal: s.As, SourceFortId: f.world.Instances[instance].Peers[s.As].SourceFortID, TargetFortId: f.world.FortID,
		Title: req.Title, Summary: req.Summary, Severity: req.Severity, SourceRef: req.SourceRef, RevisionOffer: req.RevisionOffer,
		PayloadSha256: digest, ReceivedAt: f.now, UpdatedAt: f.now,
	}
	f.intakes = append(f.intakes, r)
	return intakeAnswer{status: 201, body: intakeReceipt(r)}
}

func (f *intakeFort) list(instance, query string) intakeAnswer {
	q, err := url.ParseQuery(query)
	state, known := flowv1.PeerIntakeState_value[q.Get("state")]
	if err != nil || q.Has("state") && !known {
		return refuse(400, "invalid_request")
	}
	out := &flowv1.ListPeerIntakesResponse{}
	for _, r := range slices.Backward(f.intakes) {
		if r.InstanceId == instance && (state == 0 || int32(r.State) == state) {
			out.Intakes = append(out.Intakes, r)
		}
	}
	return intakeAnswer{status: 200, body: out}
}

func (f *intakeFort) decide(r *flowv1.PeerIntakeRecord, as string, state flowv1.PeerIntakeState) {
	r.State, r.DecidedAt, r.UpdatedAt = state, f.now, f.now
	r.DecidedBy = &commonv1.ActorRef{Id: as, Kind: f.world.Principals[as].Kind}
}

func (f *intakeFort) decline(s intakeStep, r *flowv1.PeerIntakeRecord) intakeAnswer {
	var req flowv1.DeclinePeerIntakeRequest
	if protojson.Unmarshal(s.Body, &req) != nil || utf8.RuneCountInString(req.PublicNote) > 1000 || !cleanText(req.PublicNote, true) {
		return refuse(400, "invalid_request")
	}
	switch r.State {
	case flowv1.PeerIntakeState_PEER_INTAKE_STATE_PENDING_ACCEPTANCE:
		f.decide(r, s.As, flowv1.PeerIntakeState_PEER_INTAKE_STATE_DECLINED)
		r.PublicNote = req.PublicNote
	case flowv1.PeerIntakeState_PEER_INTAKE_STATE_DECLINED:
		if r.PublicNote != req.PublicNote {
			return refuse(409, "already_decided")
		}
	default:
		return refuse(409, "already_decided")
	}
	return intakeAnswer{status: 200, body: r}
}

// decided is the answer to an accept of an intake that isn't pending any more.
func (f *intakeFort) decided(r *flowv1.PeerIntakeRecord, importID string) intakeAnswer {
	if r.State == flowv1.PeerIntakeState_PEER_INTAKE_STATE_DECLINED || r.RevisionBinding.GetImportId() != importID {
		return refuse(409, "already_decided")
	}
	out := &flowv1.AcceptPeerIntakeResponse{Intake: r}
	// The item may have been deleted.
	if i := slices.IndexFunc(f.items, func(w *flowv1.WorkItem) bool { return w.Id == r.WorkItemId }); i >= 0 {
		out.WorkItem = f.items[i]
	}
	return intakeAnswer{status: 200, body: out}
}

func (f *intakeFort) accept(s intakeStep, r *flowv1.PeerIntakeRecord) intakeAnswer {
	const pending = flowv1.PeerIntakeState_PEER_INTAKE_STATE_PENDING_ACCEPTANCE
	fix := r.Kind == flowv1.PeerIntakeKind_PEER_INTAKE_KIND_FIX_OFFER
	if fix && !f.has(s.As, "work_item:transition", r.InstanceId) {
		return refuse(403, "permission_denied")
	}
	var req flowv1.AcceptPeerIntakeRequest
	if protojson.Unmarshal(s.Body, &req) != nil || !validPriority(req.Priority) ||
		!slices.Contains([]string{"", "backlog", "icebox"}, req.Bucket) ||
		fix && !intakeIDRE.MatchString(req.ImportId) || !fix && req.ImportId != "" {
		return refuse(400, "invalid_request")
	}
	if r.State != pending {
		return f.decided(r, req.ImportId)
	}
	instance := f.world.Instances[r.InstanceId]
	step := f.templates[instance.Template].FirstStep
	var binding *flowv1.PeerRevisionBinding
	if fix {
		if !f.templates[instance.Template].supportsFixOffer() {
			return refuse(422, "template_unsupported")
		}
		step = f.templates[instance.Template].ReviewStep
		if !f.world.CombineAvailable {
			return refuse(503, "combine_unavailable")
		}
		receipt := f.world.Imports[instance.RepoID][req.ImportId]
		if s.DuringImportRead != nil {
			f.check("during_import_read", *s.DuringImportRead)
		}
		if receipt == nil {
			return refuse(422, "import_not_found")
		}
		if receipt["status"] != "REVISION_IMPORT_STATUS_QUARANTINED" {
			return refuse(422, "import_not_quarantined")
		}
		if wrong := f.mismatches(r, req.ImportId, receipt); len(wrong) > 0 {
			return refuse(422, "import_mismatch", wrong...)
		}
		binding = &flowv1.PeerRevisionBinding{BoundAt: f.now}
		m := binding.ProtoReflect()
		for _, l := range bindingLabels {
			m.Set(m.Descriptor().Fields().ByName(protoreflect.Name(l[0])), protoreflect.ValueOfString(receipt[l[0]].(string)))
		}
	}
	// One transaction, only if the intake is still pending.
	if r.State != pending {
		return f.decided(r, req.ImportId)
	}
	f.created++
	item := &flowv1.WorkItem{
		Id: fmt.Sprintf("wi_%d", f.created), InstanceId: r.InstanceId, Title: r.Title, Description: r.Summary,
		CurrentStepId: step, Priority: cmp.Or(req.Priority, "normal"), MilestoneId: req.MilestoneId,
		Bucket: cmp.Or(req.Bucket, "backlog"), CreatedAt: f.now, UpdatedAt: f.now,
	}
	f.items = append(f.items, item)
	f.decide(r, s.As, flowv1.PeerIntakeState_PEER_INTAKE_STATE_ACCEPTED)
	r.WorkItemId, r.RevisionBinding = item.Id, binding
	return intakeAnswer{status: 200, body: &flowv1.AcceptPeerIntakeResponse{Intake: r, WorkItem: item}}
}

// mismatches are the fields of the receipt that aren't as "Deciding" demands.
func (f *intakeFort) mismatches(r *flowv1.PeerIntakeRecord, importID string, receipt map[string]any) []string {
	instance := f.world.Instances[r.InstanceId]
	peer, o := instance.Peers[r.SenderPrincipal], r.RevisionOffer
	is := func(want ...string) func(string) bool {
		return func(got string) bool {
			return got != "" && !slices.ContainsFunc(want, func(w string) bool { return w != got })
		}
	}
	var wrong []string
	for k, ok := range map[string]func(string) bool{
		"import_id":      is(importID),
		"source_fort_id": is(r.SourceFortId, peer.SourceFortID),
		"target_fort_id": is(r.TargetFortId, f.world.FortID),
		"source_repo_id": is(o.SourceRepoId),
		"target_repo_id": is(o.TargetRepoId, instance.RepoID),
		"offer_id":       is(o.OfferId),
		"peer_principal": is(peer.FetchPrincipal),
		"base_sha":       is(o.BaseSha),
		"head_sha":       is(o.HeadSha),
		"bundle_sha256":  is(o.BundleSha256),
		"head_tree_sha":  commitSHARE.MatchString,
		"quarantine_ref": is(),
	} {
		if v, _ := receipt[k].(string); !ok(v) {
			wrong = append(wrong, k)
		}
	}
	return wrong
}

// move moves a local item and derives the coarse state from its step.
func (f *intakeFort) move(id, to string) {
	for _, r := range f.intakes {
		if r.WorkItemId != id {
			continue
		}
		step, ok := f.templates[f.world.Instances[r.InstanceId].Template].Steps[to]
		if !ok {
			f.t.Fatalf("no step %s", to)
		}
		state := flowv1.PeerIntakeState_PEER_INTAKE_STATE_IN_PROGRESS
		if step.Closed {
			state = flowv1.PeerIntakeState_PEER_INTAKE_STATE_RESOLVED
		} else if step.Review || step.Type == "gate" {
			state = flowv1.PeerIntakeState_PEER_INTAKE_STATE_IN_REVIEW
		}
		if r.State != state {
			r.State, r.UpdatedAt = state, f.now
		}
		return
	}
	f.t.Fatalf("no item %s", id)
}

func (f *intakeFort) delete(id string) {
	n := len(f.items)
	f.items = slices.DeleteFunc(f.items, func(w *flowv1.WorkItem) bool { return w.Id == id })
	if len(f.items) != n-1 {
		f.t.Fatalf("no item %s", id)
	}
}

func (f *intakeFort) check(name string, s intakeStep) {
	f.t.Helper()
	got := f.handle(s)
	slices.Sort(got.fields)
	want := slices.Sorted(slices.Values(s.Fields))
	if got.status != s.Status || got.code != s.Code || !slices.Equal(got.fields, want) {
		f.t.Errorf("%s: %s %s as %q: got %d %q %v, want %d %q %v", name, s.Method, s.Path, s.As,
			got.status, got.code, got.fields, s.Status, s.Code, want)
		return
	}
	if len(f.items) != s.WorkItems {
		f.t.Errorf("%s: %d work items, want %d", name, len(f.items), s.WorkItems)
	}
	if s.Response == nil {
		return
	}
	want2 := decodeStrict(f.t, string(got.body.ProtoReflect().Descriptor().FullName()), s.Response)
	checkBinary(f.t, want2)
	if !proto.Equal(got.body, want2) {
		raw, _ := wire.Marshal(got.body)
		f.t.Errorf("%s:\n got %s\nwant %s", name, raw, s.Response)
	}
}

func intakeTemplates(t *testing.T, v intakeVectors) map[string]intakeTemplate {
	out := map[string]intakeTemplate{}
	for _, x := range v.Templates {
		out[x.ID] = unmarshalJSON[intakeTemplate](t, mergePatch(t, v.Template, x.Patch))
	}
	return out
}

// TestPeerIntakeFields pins what each side can say and see.
func TestPeerIntakeFields(t *testing.T) {
	bindingFields := ""
	receipt := (&combinev1.RevisionImportReceipt{}).ProtoReflect().Descriptor().Fields()
	for _, l := range bindingLabels {
		bindingFields += l[0] + " "
		if f := receipt.ByName(protoreflect.Name(l[0])); f == nil || f.Kind() != protoreflect.StringKind {
			t.Errorf("RevisionImportReceipt has no string %s", l[0])
		}
	}
	for _, c := range []struct {
		msg  proto.Message
		want string // in order of field number, from 1
	}{
		{&flowv1.PeerRevisionOffer{}, "offer_id source_repo_id target_repo_id base_sha head_sha bundle_sha256"},
		{&flowv1.SubmitPeerIntakeRequest{}, "handoff_id kind title summary severity source_ref revision_offer"},
		{&flowv1.PeerIntakeReceipt{}, "handoff_id instance_id kind state payload_sha256 public_note received_at updated_at"},
		{&flowv1.PeerRevisionBinding{}, bindingFields + "bound_at"},
		{&flowv1.AcceptPeerIntakeRequest{}, "import_id priority milestone_id bucket"},
		{&flowv1.DeclinePeerIntakeRequest{}, "public_note"},
	} {
		fields := c.msg.ProtoReflect().Descriptor().Fields()
		var got []string
		for i := range fields.Len() {
			if n := fields.Get(i).Number(); int(n) != i+1 {
				t.Errorf("%s has number %d", fields.Get(i).FullName(), n)
			}
			got = append(got, string(fields.Get(i).Name()))
		}
		if strings.Join(got, " ") != c.want {
			t.Errorf("%T:\n got %s\nwant %s", c.msg, strings.Join(got, " "), c.want)
		}
	}
}

func TestPeerIntakePayloads(t *testing.T) {
	v := loadIntakeVectors(t)
	for _, x := range v.Payloads {
		t.Run(x.ID, func(t *testing.T) {
			r := parseSubmission(mergePatch(t, v.Requests[x.Base], x.Patch))
			if (r != nil) != x.Valid {
				t.Fatalf("valid %v, want %v", r != nil, x.Valid)
			}
			if r == nil {
				return
			}
			checkBinary(t, r)
			raw, err := wire.Marshal(r)
			if err != nil {
				t.Fatal(err)
			}
			for _, r := range []*flowv1.SubmitPeerIntakeRequest{r, parseSubmission(raw)} {
				if got := payloadSHA256(r); got != x.PayloadSHA256 {
					t.Errorf("digest %s, want %s", got, x.PayloadSHA256)
				}
			}
		})
	}
	// JSON.parse keeps the last of two members, so this isn't in the vectors.
	if parseSubmission([]byte(`{"handoff_id":"a","handoff_id":"b","kind":"PEER_INTAKE_KIND_ISSUE","title":"T"}`)) != nil {
		t.Error("a repeated member is accepted")
	}
}

func TestPeerIntakeTemplates(t *testing.T) {
	v := loadIntakeVectors(t)
	templates := intakeTemplates(t, v)
	for _, x := range v.Templates {
		if got := templates[x.ID].supportsFixOffer(); got != x.SupportsFixOffer {
			t.Errorf("%s: %v, want %v", x.ID, got, x.SupportsFixOffer)
		}
	}
}

func TestPeerIntakeScenarios(t *testing.T) {
	v := loadIntakeVectors(t)
	templates := intakeTemplates(t, v)
	start := time.Date(2026, 12, 30, 10, 0, 0, 0, time.UTC)
	for _, x := range v.Scenarios {
		t.Run(x.ID, func(t *testing.T) {
			world := v.World
			f := &intakeFort{t: t, templates: templates, world: unmarshalJSON[intakeWorld](t, world)}
			for i, s := range x.Steps {
				f.now = timestamppb.New(start.Add(time.Duration(i+1) * time.Minute))
				switch {
				case s.Set != nil:
					world = mergePatch(t, world, s.Set)
					f.world = unmarshalJSON[intakeWorld](t, world)
				case s.Move != nil:
					f.move(s.Move.WorkItemID, s.Move.To)
				case s.Delete != nil:
					f.delete(s.Delete.WorkItemID)
				case s.Restart: // Everything here is stored.
				default:
					f.check(fmt.Sprintf("step %d", i+1), s)
				}
			}
		})
	}
}

// TestGateSubjectDigests has digests that Flow itself computed.
func TestGateSubjectDigests(t *testing.T) {
	for _, x := range loadIntakeVectors(t).GateSubjects {
		s := &flowv1.ApprovalSubject{Kind: x.Kind, Ref: x.Ref}
		for _, d := range x.Details {
			s.Details = append(s.Details, decodeStrict(t, "workfort.flow.v1.ApprovalSubjectDetail", d).(*flowv1.ApprovalSubjectDetail))
		}
		if got := gateSubjectDigest(s, x.Action); got != x.Digest {
			t.Errorf("%s: %s, want %s", x.ID, got, x.Digest)
		}
	}
}

func TestPeerRevisionSubjects(t *testing.T) {
	v := loadIntakeVectors(t)
	for _, x := range v.Subjects {
		t.Run(x.ID, func(t *testing.T) {
			b := decodeStrict(t, "workfort.flow.v1.PeerRevisionBinding", mergePatch(t, v.Binding, x.Patch)).(*flowv1.PeerRevisionBinding)
			want := decodeStrict(t, "workfort.flow.v1.ApprovalSubject", x.Subject)
			got, action := peerRevisionSubject(b)
			if !proto.Equal(got, want) {
				t.Errorf("got %v\nwant %v", got, want)
			}
			if !maps.Equal(action, x.Action) {
				t.Errorf("got action %v\nwant %v", action, x.Action)
			}
		})
	}
}

// TestPeerRevisionChecks covers the revision check, at the gate and before a
// publication.
func TestPeerRevisionChecks(t *testing.T) {
	v := loadIntakeVectors(t)
	b := decodeStrict(t, "workfort.flow.v1.PeerRevisionBinding", v.Binding).(*flowv1.PeerRevisionBinding)
	subject, _ := peerRevisionSubject(b)
	stored := unmarshalJSON[struct {
		Imports map[string]map[string]json.RawMessage
	}](t, v.World).Imports[b.TargetRepoId][b.ImportId]
	for _, x := range v.Checks {
		receipt := decodeStrict(t, "workfort.combine.v1.RevisionImportReceipt", mergePatch(t, stored, x.ReceiptPatch)).(*combinev1.RevisionImportReceipt)
		ok := receipt.Status == combinev1.RevisionImportStatus_REVISION_IMPORT_STATUS_PROMOTED &&
			receipt.PromotedBranch != "" && x.BranchTip == b.HeadSha
		m := receipt.ProtoReflect()
		for _, l := range bindingLabels {
			ok = ok && m.Get(m.Descriptor().Fields().ByName(protoreflect.Name(l[0]))).String() == bindingField(b, l[0])
		}
		if x.At == "publish" {
			ok = ok && x.ApprovedDigest == subject.Digest
		}
		code := ""
		if x.CombineAvailable != nil && !*x.CombineAvailable {
			code = "combine_unavailable"
		} else if !ok {
			code = "revision_mismatch"
		}
		if code != x.Code {
			t.Errorf("%s: %q, want %q", x.ID, code, x.Code)
		}
	}
}
