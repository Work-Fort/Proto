package wire_test

import (
	"cmp"
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"os"
	"reflect"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	"github.com/Work-Fort/Proto/wire"
)

type setupGrantRead struct {
	Directory   string  `json:"directory"`
	Seq         *uint64 `json:"seq,string"`
	Checkpoint  string  `json:"checkpoint"`
	NotFound    bool    `json:"not_found"`
	Unavailable bool    `json:"unavailable"`
}

type setupGrantStep struct {
	Do           string           `json:"do"`
	Request      json.RawMessage  `json:"request"`
	Hive         []setupGrantRead `json:"hive"`
	BeforeCommit []setupGrantStep `json:"before_commit"`
	CommitFails  bool             `json:"commit_fails"`
	PolicyAdmin  *bool            `json:"policy_admin"`
	Caller       string           `json:"caller"`
	Principal    string           `json:"service_principal"`
	Operation    string           `json:"operation"`
	TeamID       string           `json:"team_id"`
	ProjectID    string           `json:"project_id"`
	ActorAllowed *bool            `json:"actor_allowed"`
	Answer       struct {
		Status   int             `json:"status"`
		Code     string          `json:"code"`
		Body     json.RawMessage `json:"body"`
		Rules    json.RawMessage `json:"rules"`
		Revision string          `json:"revision"`
	} `json:"answer"`
}

type setupGrantScenario struct {
	ID       string `json:"id"`
	Receiver string `json:"receiver"`
	Cache    string `json:"cache"`
	Manual   []struct {
		Principal string `json:"service_principal"`
		Operation string `json:"operation"`
		TeamID    string `json:"team_id"`
	} `json:"manual"`
	Steps []setupGrantStep `json:"steps"`
}

type setupGrantVectors struct {
	Operations      map[string][]string `json:"operations"`
	NeverOperations []string            `json:"never_operations"`
	Histories       []struct {
		ID      string   `json:"id"`
		Epoch   string   `json:"directory_epoch"`
		TeamIDs []string `json:"team_ids"`
		Digests []string `json:"digests"`
	} `json:"histories"`
	Messages []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"messages"`
	Directories map[string]json.RawMessage `json:"directories"`
	Checkpoints map[string]json.RawMessage `json:"checkpoints"`
	Scenarios   []setupGrantScenario       `json:"scenarios"`
}

func loadSetupGrantVectors(t *testing.T) setupGrantVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/delegation_opt_in_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v setupGrantVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Operations) != 4 || len(v.Histories) == 0 || len(v.Messages) == 0 || len(v.Scenarios) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

type setupGrantKey struct{ principal, operation, team string }

const (
	ruleEnabled   = commonv1.SetupGrantRuleState_SETUP_GRANT_RULE_STATE_ENABLED
	ruleDisabled  = commonv1.SetupGrantRuleState_SETUP_GRANT_RULE_STATE_DISABLED
	ruleSuspended = commonv1.SetupGrantRuleState_SETUP_GRANT_RULE_STATE_SUSPENDED
	grantActive   = commonv1.SetupGrantState_SETUP_GRANT_STATE_ACTIVE
	grantRevoked  = commonv1.SetupGrantState_SETUP_GRANT_STATE_REVOKED

	epochChanged     = commonv1.SetupGrantSuspensionReason_SETUP_GRANT_SUSPENSION_REASON_EPOCH_CHANGED
	historyRegressed = commonv1.SetupGrantSuspensionReason_SETUP_GRANT_SUSPENSION_REASON_HISTORY_REGRESSED
	historyMismatch  = commonv1.SetupGrantSuspensionReason_SETUP_GRANT_SUSPENSION_REASON_HISTORY_MISMATCH

	invalidContext      = commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_INVALID_CONTEXT
	delegationDenied    = commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_DELEGATION_DENIED
	directoryNotReady   = commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_UNAVAILABLE
	idempotencyConflict = commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_IDEMPOTENCY_CONFLICT
	revisionStale       = commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_POLICY_REVISION_STALE
)

type setupGrantReplay struct{ request, answer []byte }

type setupGrantAnswer struct {
	status int
	code   commonv1.ProvisioningErrorCode
	body   proto.Message
}

func refusedWith(code commonv1.ProvisioningErrorCode) setupGrantAnswer {
	return setupGrantAnswer{status: provisioningStatus[code], code: code}
}

// setupGrantReceiver is a model of a receiver that follows
// delegation_opt_in.proto, to check the vectors.
type setupGrantReceiver struct {
	t        *testing.T
	v        setupGrantVectors
	name     string
	cache    *hivev1.TeamDirectory
	reads    []setupGrantRead
	manual   map[setupGrantKey]bool
	rules    []*commonv1.SetupGrantRule
	grants   []*commonv1.SetupGrant
	replays  map[string]setupGrantReplay
	revision int64
}

func (r *setupGrantReceiver) directory(name string) *hivev1.TeamDirectory {
	raw, ok := r.v.Directories[name]
	if !ok {
		r.t.Fatalf("no directory %q", name)
	}
	return decodeStrict(r.t, "workfort.hive.v1.TeamDirectory", raw).(*hivev1.TeamDirectory)
}

func (r *setupGrantReceiver) nextRead(what string) setupGrantRead {
	r.t.Helper()
	if len(r.reads) == 0 {
		r.t.Fatalf("unexpected read of %s", what)
	}
	next := r.reads[0]
	r.reads = r.reads[1:]
	return next
}

// readDirectory is a fresh GET /v1/directory/teams; nil when it fails.
func (r *setupGrantReceiver) readDirectory() *hivev1.TeamDirectory {
	r.t.Helper()
	next := r.nextRead("the directory")
	if next.Seq != nil {
		r.t.Fatal("read the directory, want a checkpoint")
	}
	if next.Unavailable {
		return nil
	}
	r.cache = r.directory(next.Directory)
	return r.cache
}

// readCheckpoint is GET .../history-checkpoint?seq=; nil when it can't be read.
func (r *setupGrantReceiver) readCheckpoint(seq uint64) *hivev1.TeamCreationCheckpoint {
	r.t.Helper()
	next := r.nextRead("a checkpoint")
	if next.Seq == nil || *next.Seq != seq {
		r.t.Fatalf("read checkpoint %d, want %+v", seq, next)
	}
	if next.Unavailable || next.NotFound {
		return nil
	}
	raw, ok := r.v.Checkpoints[next.Checkpoint]
	if !ok {
		r.t.Fatalf("no checkpoint %q", next.Checkpoint)
	}
	return decodeStrict(r.t, "workfort.hive.v1.TeamCreationCheckpoint", raw).(*hivev1.TeamCreationCheckpoint)
}

func (r *setupGrantReceiver) rule(principal, operation string) *commonv1.SetupGrantRule {
	for _, rule := range r.rules {
		if rule.ServicePrincipal == principal && rule.Operation == operation {
			return rule
		}
	}
	return nil
}

func (r *setupGrantReceiver) grant(k setupGrantKey) *commonv1.SetupGrant {
	for _, g := range r.grants {
		if (setupGrantKey{g.ServicePrincipal, g.Operation, g.TeamId}) == k {
			return g
		}
	}
	return nil
}

// shown is a rule as an answer has it.
func (r *setupGrantReceiver) shown(rule *commonv1.SetupGrantRule) *commonv1.SetupGrantRule {
	out := proto.Clone(rule).(*commonv1.SetupGrantRule)
	for _, g := range r.grants {
		if g.State == grantActive && g.ServicePrincipal == rule.ServicePrincipal && g.Operation == rule.Operation {
			out.ActiveGrantCount++
		}
	}
	return out
}

func (r *setupGrantReceiver) exactNames(principal string, operations []string) bool {
	if principal == "" || strings.Contains(principal, "*") || len(operations) == 0 {
		return false
	}
	for _, op := range operations {
		if !slices.Contains(r.v.Operations[r.name], op) {
			return false
		}
	}
	return true
}

func encoded(t *testing.T, m proto.Message) []byte {
	t.Helper()
	b, err := proto.MarshalOptions{Deterministic: true}.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	return b
}

// replayed answers a request whose key was used before.
func (r *setupGrantReceiver) replayed(key string, req, answer proto.Message) (setupGrantAnswer, bool) {
	old, ok := r.replays[key]
	if !ok {
		return setupGrantAnswer{}, false
	}
	if string(old.request) != string(encoded(r.t, req)) {
		return refusedWith(idempotencyConflict), true
	}
	if err := proto.Unmarshal(old.answer, answer); err != nil {
		r.t.Fatal(err)
	}
	return setupGrantAnswer{status: 200, body: answer}, true
}

func (r *setupGrantReceiver) enable(s setupGrantStep) setupGrantAnswer {
	req := decodeStrict(r.t, "workfort.common.v1.EnableSetupGrantsRequest", s.Request).(*commonv1.EnableSetupGrantsRequest)
	if s.PolicyAdmin != nil && !*s.PolicyAdmin {
		return setupGrantAnswer{status: 403}
	}
	if req.IdempotencyKey == "" || req.BaseRevision == nil || !r.exactNames(req.ServicePrincipal, req.Operations) {
		return setupGrantAnswer{status: 400}
	}
	if a, ok := r.replayed(req.IdempotencyKey, req, &commonv1.EnableSetupGrantsResponse{}); ok {
		return a
	}
	if *req.BaseRevision != r.revision {
		return refusedWith(revisionStale)
	}
	off := func(op string) bool { return r.rule(req.ServicePrincipal, op).GetState() != ruleEnabled }
	var cutoff *commonv1.SetupGrantCutoff
	if slices.ContainsFunc(req.Operations, off) {
		dir := r.readDirectory()
		if dir == nil || !hasHistory(dir) {
			return refusedWith(directoryNotReady)
		}
		cutoff = &commonv1.SetupGrantCutoff{
			DirectoryEpoch: dir.GetDirectoryEpoch(), OptInAfterSeq: dir.TeamCreationWatermark, CutoffDigest: dir.GetTeamCreationDigest(),
		}
	}
	r.run(s.BeforeCommit)
	if s.CommitFails {
		return setupGrantAnswer{status: 500}
	}
	if *req.BaseRevision != r.revision {
		return refusedWith(revisionStale)
	}
	if cutoff != nil {
		r.revision++
	}
	out := &commonv1.EnableSetupGrantsResponse{Revision: r.revision}
	for _, op := range req.Operations {
		rule := r.rule(req.ServicePrincipal, op)
		if rule == nil {
			rule = &commonv1.SetupGrantRule{ServicePrincipal: req.ServicePrincipal, Operation: op}
			r.rules = append(r.rules, rule)
		}
		if rule.State != ruleEnabled {
			rule.State, rule.SuspensionReason, rule.Revision = ruleEnabled, 0, r.revision
			rule.Cutoff = proto.Clone(cutoff).(*commonv1.SetupGrantCutoff)
		}
		out.Rules = append(out.Rules, r.shown(rule))
	}
	r.replays[req.IdempotencyKey] = setupGrantReplay{encoded(r.t, req), encoded(r.t, out)}
	return setupGrantAnswer{status: 200, body: out}
}

func (r *setupGrantReceiver) disable(s setupGrantStep) setupGrantAnswer {
	req := decodeStrict(r.t, "workfort.common.v1.DisableSetupGrantsRequest", s.Request).(*commonv1.DisableSetupGrantsRequest)
	if req.IdempotencyKey == "" || !r.exactNames(req.ServicePrincipal, req.Operations) {
		return setupGrantAnswer{status: 400}
	}
	if a, ok := r.replayed(req.IdempotencyKey, req, &commonv1.DisableSetupGrantsResponse{}); ok {
		return a
	}
	if req.BaseRevision != nil && *req.BaseRevision != r.revision {
		return refusedWith(revisionStale)
	}
	on := func(op string) bool {
		state := r.rule(req.ServicePrincipal, op).GetState()
		return state == ruleEnabled || state == ruleSuspended
	}
	if slices.ContainsFunc(req.Operations, on) {
		r.revision++
	}
	out := &commonv1.DisableSetupGrantsResponse{Revision: r.revision}
	for _, op := range req.Operations {
		rule := r.rule(req.ServicePrincipal, op)
		if on(op) {
			rule.State, rule.SuspensionReason, rule.Revision = ruleDisabled, 0, r.revision
		}
		if rule != nil {
			out.Rules = append(out.Rules, r.shown(rule))
		}
	}
	r.replays[req.IdempotencyKey] = setupGrantReplay{encoded(r.t, req), encoded(r.t, out)}
	return setupGrantAnswer{status: 200, body: out}
}

func (r *setupGrantReceiver) revoke(s setupGrantStep) setupGrantAnswer {
	req := decodeStrict(r.t, "workfort.common.v1.RevokeSetupGrantRequest", s.Request).(*commonv1.RevokeSetupGrantRequest)
	g := r.grant(setupGrantKey{req.ServicePrincipal, req.Operation, req.TeamId})
	if g == nil {
		return setupGrantAnswer{status: 404}
	}
	g.State = grantRevoked
	return setupGrantAnswer{status: 200, body: &commonv1.RevokeSetupGrantResponse{Grant: g}}
}

func (r *setupGrantReceiver) bulkRevoke(s setupGrantStep) setupGrantAnswer {
	req := decodeStrict(r.t, "workfort.common.v1.BulkRevokeSetupGrantsRequest", s.Request).(*commonv1.BulkRevokeSetupGrantsRequest)
	if !r.exactNames(req.ServicePrincipal, req.Operations) || req.AllTeams == (len(req.TeamIds) > 0) {
		return setupGrantAnswer{status: 400}
	}
	out := &commonv1.BulkRevokeSetupGrantsResponse{}
	for _, g := range r.grants {
		if g.State == grantActive && g.ServicePrincipal == req.ServicePrincipal && slices.Contains(req.Operations, g.Operation) &&
			(req.AllTeams || slices.Contains(req.TeamIds, g.TeamId)) {
			g.State = grantRevoked
			out.RevokedCount++
		}
	}
	return setupGrantAnswer{status: 200, body: out}
}

func (r *setupGrantReceiver) listGrants(s setupGrantStep) setupGrantAnswer {
	req := decodeStrict(r.t, "workfort.common.v1.ListSetupGrantsRequest", s.Request).(*commonv1.ListSetupGrantsRequest)
	out := &commonv1.ListSetupGrantsResponse{}
	for _, g := range r.grants {
		if (g.State == grantActive || req.IncludeRevoked) &&
			(req.ServicePrincipal == "" || req.ServicePrincipal == g.ServicePrincipal) &&
			(req.Operation == "" || req.Operation == g.Operation) && (req.TeamId == "" || req.TeamId == g.TeamId) {
			out.Grants = append(out.Grants, g)
		}
	}
	slices.SortFunc(out.Grants, func(a, b *commonv1.SetupGrant) int {
		return cmp.Or(cmp.Compare(a.ServicePrincipal, b.ServicePrincipal), cmp.Compare(a.Operation, b.Operation), cmp.Compare(a.TeamId, b.TeamId))
	})
	return setupGrantAnswer{status: 200, body: out}
}

// hasHistory says whether a directory has all three history fields.
func hasHistory(d *hivev1.TeamDirectory) bool {
	return d.GetDirectoryEpoch() != "" && d.TeamCreationWatermark != nil && d.GetTeamCreationDigest() != ""
}

// contradictory says whether the numbers and digests of a directory can't all
// be true.
func contradictory(d *hivev1.TeamDirectory) bool {
	seen := map[uint64]bool{}
	for _, team := range d.Teams {
		n := team.CreatedSeq
		if n == 0 {
			continue
		}
		if seen[n] || n > d.GetTeamCreationWatermark() ||
			n == d.GetTeamCreationWatermark() && team.CreationHistoryDigest != "" && team.CreationHistoryDigest != d.GetTeamCreationDigest() {
			return true
		}
		seen[n] = true
	}
	return false
}

// historyPoint is what a directory and a checkpoint both say about the tip.
type historyPoint interface {
	GetDirectoryEpoch() string
	GetTeamCreationWatermark() uint64
	GetTeamCreationDigest() string
}

// rewritten says how a later read shows that the history was changed since an
// earlier one, or 0. New teams are no change.
func rewritten(before, after historyPoint) commonv1.SetupGrantSuspensionReason {
	switch {
	case after.GetDirectoryEpoch() != before.GetDirectoryEpoch():
		return epochChanged
	case after.GetTeamCreationWatermark() < before.GetTeamCreationWatermark():
		return historyRegressed
	case after.GetTeamCreationWatermark() == before.GetTeamCreationWatermark() && after.GetTeamCreationDigest() != before.GetTeamCreationDigest():
		return historyMismatch
	}
	return 0
}

// rewrittenSince compares a later read with every earlier one, oldest first.
func rewrittenSince(seen []historyPoint, after historyPoint) commonv1.SetupGrantSuspensionReason {
	for _, before := range seen {
		if why := rewritten(before, after); why != 0 {
			return why
		}
	}
	return 0
}

type setupGrantProof struct {
	refused commonv1.ProvisioningErrorCode
	suspend commonv1.SetupGrantSuspensionReason
	// The tip of the checkpoint, if teams were created between the two reads.
	again historyPoint
}

// prove checks steps 2 to 6 of "Issuing a grant" against one directory.
func (r *setupGrantReceiver) prove(dir *hivev1.TeamDirectory, cutoff *commonv1.SetupGrantCutoff, teamID string) setupGrantProof {
	r.t.Helper()
	seq := cutoff.GetOptInAfterSeq()
	switch {
	case !hasHistory(dir) || contradictory(dir):
		return setupGrantProof{refused: delegationDenied}
	case dir.GetDirectoryEpoch() != cutoff.DirectoryEpoch:
		return setupGrantProof{suspend: epochChanged}
	case dir.GetTeamCreationWatermark() < seq:
		return setupGrantProof{suspend: historyRegressed}
	}
	find := func(match func(*hivev1.DirectoryTeam) bool) *hivev1.DirectoryTeam {
		if i := slices.IndexFunc(dir.Teams, match); i >= 0 {
			return dir.Teams[i]
		}
		return nil
	}
	var digest string
	boundary := find(func(d *hivev1.DirectoryTeam) bool { return seq > 0 && d.CreatedSeq == seq })
	switch {
	case dir.GetTeamCreationWatermark() == seq:
		digest = dir.GetTeamCreationDigest()
	case boundary != nil:
		digest = boundary.CreationHistoryDigest
	default:
		point := r.readCheckpoint(seq)
		if point == nil {
			return setupGrantProof{refused: directoryNotReady}
		}
		if point.DirectoryEpoch == "" || point.HistoryDigest == "" || point.TeamCreationDigest == "" || point.Seq != seq {
			return setupGrantProof{refused: delegationDenied}
		}
		if why := rewritten(dir, point); why != 0 {
			return setupGrantProof{suspend: why}
		}
		if point.HistoryDigest == cutoff.CutoffDigest && point.TeamCreationWatermark > dir.GetTeamCreationWatermark() {
			return setupGrantProof{again: point}
		}
		digest = point.HistoryDigest
	}
	if digest == "" {
		return setupGrantProof{refused: delegationDenied}
	}
	if digest != cutoff.CutoffDigest {
		return setupGrantProof{suspend: historyMismatch}
	}
	team := find(func(d *hivev1.DirectoryTeam) bool { return d.Id == teamID })
	if team.GetCreatedSeq() == 0 || team.GetCreationHistoryDigest() == "" || team.GetCreatedSeq() <= seq {
		return setupGrantProof{refused: delegationDenied}
	}
	return setupGrantProof{}
}

func (r *setupGrantReceiver) call(s setupGrantStep) setupGrantAnswer {
	r.t.Helper()
	if s.TeamID == "" {
		return refusedWith(invalidContext)
	}
	key := setupGrantKey{s.Caller, s.Operation, s.TeamID}
	path := r.rule(s.Caller, s.Operation).GetState() == ruleEnabled
	for k := range r.manual {
		path = path || k.principal == s.Caller && k.operation == s.Operation
	}
	for _, g := range r.grants {
		path = path || g.State == grantActive && g.ServicePrincipal == s.Caller && g.Operation == s.Operation
	}
	if !path {
		return refusedWith(delegationDenied)
	}

	known := func(dir *hivev1.TeamDirectory) bool {
		team, project := false, s.ProjectID == ""
		for _, d := range dir.GetTeams() {
			team = team || d.Id == s.TeamID
			project = project || slices.ContainsFunc(d.Projects, func(p *hivev1.DirectoryProject) bool { return p.Id == s.ProjectID })
		}
		return team && project
	}
	permitted := func(dir *hivev1.TeamDirectory) bool {
		for _, d := range dir.GetTeams() {
			if d.Id != s.TeamID && slices.ContainsFunc(d.Projects, func(p *hivev1.DirectoryProject) bool { return p.Id == s.ProjectID }) {
				return false
			}
		}
		return s.ActorAllowed == nil || *s.ActorAllowed
	}

	// fresh is a directory that was read for this call.
	var fresh *hivev1.TeamDirectory
	missing := refusedWith(directoryNotReady)
	if r.name == "hive" {
		fresh = r.readDirectory()
		missing = refusedWith(delegationDenied)
	} else if !known(r.cache) {
		if fresh = r.readDirectory(); fresh == nil {
			return missing
		}
	}
	if !known(r.cache) {
		return missing
	}
	if !permitted(r.cache) {
		return refusedWith(delegationDenied)
	}
	if r.manual[key] || r.grant(key).GetState() == grantActive {
		return setupGrantAnswer{status: 200}
	}
	rule := r.rule(s.Caller, s.Operation)
	if r.grant(key) != nil || rule.GetState() != ruleEnabled {
		return refusedWith(delegationDenied)
	}
	cutoff := proto.Clone(rule.Cutoff).(*commonv1.SetupGrantCutoff)

	var proof setupGrantProof
	// Every tip that this call has read, of directories and checkpoints.
	var seen []historyPoint
	for attempt := 0; attempt < 2; attempt++ {
		if attempt > 0 || fresh == nil {
			if fresh = r.readDirectory(); fresh == nil || !known(fresh) {
				return missing
			}
			if !permitted(fresh) {
				return refusedWith(delegationDenied)
			}
			if why := rewrittenSince(seen, fresh); hasHistory(fresh) && why != 0 {
				proof = setupGrantProof{suspend: why}
				break
			}
		}
		if proof = r.prove(fresh, cutoff, s.TeamID); proof.again == nil {
			break
		}
		seen = append(seen, fresh, proof.again)
	}
	if proof.again != nil {
		return missing
	}
	if proof.refused != 0 {
		return refusedWith(proof.refused)
	}

	// The transaction: the rule must still be the one that was checked.
	r.run(s.BeforeCommit)
	rule = r.rule(s.Caller, s.Operation)
	if rule.GetState() != ruleEnabled || !proto.Equal(rule.Cutoff, cutoff) {
		return refusedWith(delegationDenied)
	}
	if proof.suspend != 0 {
		r.revision++
		rule.State, rule.SuspensionReason, rule.Revision = ruleSuspended, proof.suspend, r.revision
		return refusedWith(delegationDenied)
	}
	switch r.grant(key).GetState() {
	case grantRevoked:
		return refusedWith(delegationDenied)
	case grantActive:
		return setupGrantAnswer{status: 200}
	}
	r.grants = append(r.grants, &commonv1.SetupGrant{
		ServicePrincipal: s.Caller, Operation: s.Operation, TeamId: s.TeamID, State: grantActive, RuleRevision: rule.Revision,
	})
	return setupGrantAnswer{status: 200}
}

// restart keeps only what the messages can hold.
func (r *setupGrantReceiver) restart() {
	for i, rule := range r.rules {
		r.rules[i] = binaryTrip(r.t, rule)
	}
	for i, g := range r.grants {
		r.grants[i] = binaryTrip(r.t, g)
	}
}

func sameJSON(t *testing.T, got, want []byte) bool {
	t.Helper()
	var a, b any
	if err := json.Unmarshal(got, &a); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(want, &b); err != nil {
		t.Fatal(err)
	}
	return reflect.DeepEqual(a, b)
}

func (r *setupGrantReceiver) run(steps []setupGrantStep) {
	r.t.Helper()
	outer := r.reads
	for i, s := range steps {
		where := fmt.Sprintf("step %d (%s %s)", i+1, s.Do, s.TeamID)
		r.reads = s.Hive
		var got setupGrantAnswer
		switch s.Do {
		case "enable":
			got = r.enable(s)
		case "disable":
			got = r.disable(s)
		case "revoke":
			got = r.revoke(s)
		case "bulk_revoke":
			got = r.bulkRevoke(s)
		case "list_grants":
			got = r.listGrants(s)
		case "call":
			got = r.call(s)
		case "grant_by_hand":
			r.manual[setupGrantKey{s.Principal, s.Operation, s.TeamID}] = true
			continue
		case "restart":
			r.restart()
			continue
		case "list_rules":
			out := &commonv1.ListSetupGrantRulesResponse{Revision: &r.revision}
			for _, rule := range r.rules {
				out.Rules = append(out.Rules, r.shown(rule))
			}
			want := fmt.Sprintf(`{"rules":%s,"revision":%q}`, s.Answer.Rules, s.Answer.Revision)
			if string(s.Answer.Rules) == "[]" {
				want = fmt.Sprintf(`{"revision":%q}`, s.Answer.Revision)
			}
			raw, err := wire.Marshal(out)
			if err != nil {
				r.t.Fatal(err)
			}
			if !sameJSON(r.t, raw, []byte(want)) {
				r.t.Errorf("%s:\n got %s\nwant %s", where, raw, want)
			}
			continue
		default:
			r.t.Fatalf("%s: unknown step", where)
		}
		code := ""
		if got.code != 0 {
			code = got.code.String()
		}
		if got.status != s.Answer.Status || code != s.Answer.Code {
			r.t.Errorf("%s: answer %d %s, want %d %s", where, got.status, code, s.Answer.Status, s.Answer.Code)
		}
		if len(r.reads) != 0 {
			r.t.Errorf("%s: %d reads of Hive are missing", where, len(r.reads))
		}
		if (got.body != nil) != (s.Answer.Body != nil) {
			r.t.Errorf("%s: body %v, want %s", where, got.body, s.Answer.Body)
		} else if got.body != nil {
			raw, err := wire.Marshal(got.body)
			if err != nil {
				r.t.Fatal(err)
			}
			if !sameJSON(r.t, raw, s.Answer.Body) {
				r.t.Errorf("%s:\n got %s\nwant %s", where, raw, s.Answer.Body)
			}
		}
	}
	r.reads = outer
}

func runSetupGrantScenario(t *testing.T, v setupGrantVectors, s setupGrantScenario) {
	t.Helper()
	r := &setupGrantReceiver{t: t, v: v, name: s.Receiver, manual: map[setupGrantKey]bool{}, replays: map[string]setupGrantReplay{}}
	r.cache = r.directory(s.Cache)
	for _, m := range s.Manual {
		r.manual[setupGrantKey{m.Principal, m.Operation, m.TeamID}] = true
	}
	r.run(s.Steps)
}

// The cases that delegation_opt_in.proto needs; a vector that is dropped or
// renamed must fail here.
var requiredSetupGrantScenarios = []string{
	"off-by-default", "new-team", "late-pre-opt-in-team", "team-created-before-commit", "failed-enable-then-replay",
	"overtaken-enable", "enable-fails-closed", "cutoff-per-operation", "enable-again-takes-new-cutoff",
	"disable-keeps-issued-grants", "disable-keeps-issued-grants-until-bulk-revoke", "bulk-revoke-names-its-targets",
	"permission-by-hand-next-to-revoked-grant", "revoke-wins-over-replay", "disable-wins-over-issue", "same-watermark-other-teams",
	"live-boundary-other-history", "other-epoch", "watermark-below-cutoff", "deleted-boundary-matches",
	"deleted-boundary-other-history", "fork-before-checkpoint-tip", "fork-before-checkpoint-cutoff",
	"fork-before-checkpoint-epoch", "fork-before-checkpoint-watermark", "insert-before-checkpoint-once",
	"insert-before-checkpoint-twice", "history-goes-back-on-second-read",
	"second-directory-behind-checkpoint", "second-directory-other-tip-than-checkpoint", "checkpoint-unreadable", "bad-proof",
	"suspension-loses-to-new-opt-in", "wrong-caller-operation-team-actor", "unseen-team-or-project", "fast-refusal",
	"unknown-team-in-hive", "empty-fort", "empty-fort-insert-before-checkpoint", "empty-fort-fork-before-checkpoint",
	"empty-fort-other-history", "enable-needs-policy-admin-and-exact-names",
}

func TestDelegationOptInScenarios(t *testing.T) {
	v := loadSetupGrantVectors(t)
	var ids []string
	for _, s := range v.Scenarios {
		ids = append(ids, s.ID)
		t.Run(s.ID, func(t *testing.T) { runSetupGrantScenario(t, v, s) })
	}
	if !slices.Equal(ids, requiredSetupGrantScenarios) {
		t.Errorf("scenarios\n got %q\nwant %q", ids, requiredSetupGrantScenarios)
	}
}

// TestDisableAutoSetupKeepsIssuedGrants: disabling automatic setup grants stops
// new grants only. Issued grants stay visible and work, also after a restart,
// until they are revoked, one at a time or in bulk. A retry can't bring them
// back, and permissions given by hand never change.
func TestDisableAutoSetupKeepsIssuedGrants(t *testing.T) {
	v := loadSetupGrantVectors(t)
	for id, revocation := range map[string]string{
		"disable-keeps-issued-grants":                   "revoke",
		"disable-keeps-issued-grants-until-bulk-revoke": "bulk_revoke",
	} {
		t.Run(id, func(t *testing.T) {
			i := slices.IndexFunc(v.Scenarios, func(s setupGrantScenario) bool { return s.ID == id })
			if i < 0 {
				t.Fatal("no such scenario")
			}
			s := v.Scenarios[i]
			// What the scenario must show, in order.
			allowed := func(s setupGrantStep) bool { return s.Do == "call" && s.Answer.Status == 200 }
			refused := func(s setupGrantStep) bool { return s.Do == "call" && s.Answer.Status == 403 }
			is := func(do string) func(setupGrantStep) bool {
				return func(s setupGrantStep) bool { return s.Do == do }
			}
			rest := s.Steps
			for n, want := range []func(setupGrantStep) bool{
				allowed, is("disable"), is("restart"), allowed, is(revocation), refused, is("restart"), refused, allowed,
			} {
				i := slices.IndexFunc(rest, want)
				if i < 0 {
					t.Fatalf("the scenario lacks part %d", n+1)
				}
				rest = rest[i+1:]
			}
			if len(s.Manual) == 0 {
				t.Error("the scenario has no permission given by hand")
			}
			runSetupGrantScenario(t, v, s)
		})
	}
}

func TestDelegationOptInOperations(t *testing.T) {
	v := loadSetupGrantVectors(t)
	all := map[string]string{}
	for receiver, ops := range v.Operations {
		for _, op := range ops {
			if all[op] != "" {
				t.Errorf("%s belongs to %s and %s", op, all[op], receiver)
			}
			all[op] = receiver
		}
	}
	if n := len(all); n != 2+9+3+7 {
		t.Errorf("%d operations", n)
	}
	for receiver := range v.Operations {
		r := &setupGrantReceiver{t: t, v: v, name: receiver}
		for op, owner := range all {
			if got := r.exactNames("service-flow", []string{op}); got != (owner == receiver) {
				t.Errorf("%s accepts %s: %v", receiver, op, got)
			}
		}
		for _, op := range v.NeverOperations {
			if r.exactNames("service-flow", []string{op}) {
				t.Errorf("%s accepts %q", receiver, op)
			}
		}
	}
}

func TestTeamCreationHistory(t *testing.T) {
	for _, h := range loadSetupGrantVectors(t).Histories {
		t.Run(h.ID, func(t *testing.T) {
			hash := func(s string) string { return fmt.Sprintf("%x", sha256.Sum256([]byte(s))) }
			digests := []string{hash("workfort-hive-team-history-v1:" + h.Epoch + ":0")}
			for i, id := range h.TeamIDs {
				digests = append(digests, hash(fmt.Sprintf("%s:%d:%s", digests[i], i+1, id)))
			}
			if !slices.Equal(digests, h.Digests) {
				t.Errorf("digests\n got %q\nwant %q", digests, h.Digests)
			}
		})
	}
}

func TestDelegationOptInMessages(t *testing.T) {
	v := loadSetupGrantVectors(t)
	for _, m := range v.Messages {
		t.Run(m.ID, func(t *testing.T) { checkBinary(t, decodeStrict(t, m.Type, m.Body)) })
	}
	for id, raw := range v.Checkpoints {
		t.Run("checkpoint "+id, func(t *testing.T) {
			checkBinary(t, decodeStrict(t, "workfort.hive.v1.TeamCreationCheckpoint", raw))
		})
	}
	for id, raw := range v.Directories {
		t.Run("directory "+id, func(t *testing.T) {
			checkBinary(t, decodeStrict(t, "workfort.hive.v1.TeamDirectory", raw))
		})
	}
}

// TestTeamCreationWatermarkZero checks that the watermark and the cutoff of a
// fort without teams are sent, and differ from an older Hive's missing ones.
func TestTeamCreationWatermarkZero(t *testing.T) {
	v := loadSetupGrantVectors(t)
	r := &setupGrantReceiver{t: t, v: v}
	if d := r.directory("empty"); d.TeamCreationWatermark == nil || *d.TeamCreationWatermark != 0 || !hasHistory(d) {
		t.Error("the watermark 0 is lost")
	}
	if d := r.directory("older-hive-empty"); d.TeamCreationWatermark != nil || hasHistory(d) {
		t.Error("a missing watermark reads as 0")
	}
	raw, err := wire.Marshal(&commonv1.SetupGrantCutoff{OptInAfterSeq: proto.Uint64(0)})
	if err != nil || string(raw) != `{"opt_in_after_seq":"0"}` {
		t.Errorf("cutoff 0 is %s, %v", raw, err)
	}
}
