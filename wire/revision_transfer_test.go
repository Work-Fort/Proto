package wire_test

import (
	"encoding/json"
	"fmt"
	"maps"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/known/timestamppb"

	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	"github.com/Work-Fort/Proto/wire"
)

type transferBundle struct {
	Sha256              string   `json:"sha256"`
	SizeBytes           int64    `json:"size_bytes"`
	DecompressedBytes   int64    `json:"decompressed_bytes"`
	ObjectCount         int32    `json:"object_count"`
	VerificationSeconds int      `json:"verification_seconds"`
	Refs                []string `json:"refs"`
	Prerequisites       []string `json:"prerequisites"`
	UnexpectedObjects   bool     `json:"unexpected_objects"`
	Commits             []struct {
		Sha     string   `json:"sha"`
		Parents []string `json:"parents"`
		Tree    string   `json:"tree"`
		Unsafe  string   `json:"unsafe"`
	} `json:"commits"`
}

type transferWorld struct {
	Limits struct {
		BundleSizeBytes     int64 `json:"bundle_size_bytes"`
		DecompressedBytes   int64 `json:"decompressed_bytes"`
		ObjectCount         int32 `json:"object_count"`
		Commits             int   `json:"commits"`
		VerificationSeconds int   `json:"verification_seconds"`
	} `json:"limits"`
	OfferLifetimeSeconds struct {
		Default int `json:"default"`
		Max     int `json:"max"`
	} `json:"offer_lifetime_seconds"`
	Source struct {
		FortID       string            `json:"fort_id"`
		Repositories map[string]string `json:"repositories"`
		Peers        map[string]string `json:"peers"`
	} `json:"source"`
	Target struct {
		FortID       string                `json:"fort_id"`
		Repositories map[string]targetRepo `json:"repositories"`
		Peers        map[string]string     `json:"peers"`
	} `json:"target"`
	Bundles map[string]transferBundle `json:"bundles"`
}

type targetRepo struct {
	ID                string              `json:"id"`
	DefaultBranch     string              `json:"default_branch"`
	ProtectedBranches []string            `json:"protected_branches"`
	ApprovedBaseRefs  []string            `json:"approved_base_refs"`
	Branches          map[string]string   `json:"branches"`
	Reachable         map[string][]string `json:"reachable"`
}

type transferCall struct {
	Route    string            `json:"route"`
	Caller   string            `json:"caller"`
	Grants   []string          `json:"grants"`
	Now      time.Time         `json:"now"`
	Repo     string            `json:"repo"`
	OfferID  string            `json:"offer_id"`
	ImportID string            `json:"import_id"`
	Request  json.RawMessage   `json:"request"`
	Export   string            `json:"export"`
	Upload   string            `json:"upload"`
	Source   json.RawMessage   `json:"source"`
	Status   int               `json:"status"`
	Type     string            `json:"type"`
	Body     json.RawMessage   `json:"body"`
	Bytes    string            `json:"bytes"`
	Headers  map[string]string `json:"headers"`
}

type transferSequence struct {
	ID     string         `json:"id"`
	After  string         `json:"after"`
	Calls  []transferCall `json:"calls"`
	Target struct {
		Branches      map[string]string `json:"branches"`
		ServedCommits []string          `json:"served_commits"`
	} `json:"target"`
}

type transferVectors struct {
	Requests []struct {
		ID    string          `json:"id"`
		Type  string          `json:"type"`
		Body  json.RawMessage `json:"body"`
		Field string          `json:"field"`
	} `json:"requests"`
	RefusedJSON []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"refused_json"`
	Errors []struct {
		Status int             `json:"status"`
		Body   json.RawMessage `json:"body"`
	} `json:"errors"`
	World     transferWorld      `json:"world"`
	Sequences []transferSequence `json:"sequences"`
}

func loadTransferVectors(t *testing.T) transferVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/revision_transfer.json")
	if err != nil {
		t.Fatal(err)
	}
	var v transferVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Requests) == 0 || len(v.RefusedJSON) == 0 || len(v.Errors) == 0 || len(v.Sequences) == 0 {
		t.Fatal("missing vectors")
	}
	return v
}

// transferStatus is the HTTP status of each code, without its prefix, as
// revision_transfer.proto documents it.
var transferStatus = map[string]int{
	"INVALID_REQUEST": 400, "UNAUTHENTICATED": 401, "PERMISSION_DENIED": 403, "TRUNK_FORBIDDEN": 403,
	"OFFER_NOT_FOUND": 404, "REPOSITORY_NOT_FOUND": 404, "IMPORT_NOT_FOUND": 404,
	"CONFLICT": 409, "ALREADY_PROMOTED": 409, "OFFER_REVOKED": 410, "OFFER_EXPIRED": 410,
	"LIMIT_EXCEEDED": 413, "PEER_UNCONFIGURED": 422, "SOURCE_MISMATCH": 422, "RECIPIENT_MISMATCH": 422,
	"BASE_NOT_APPROVED": 422, "NON_LINEAR_HISTORY": 422, "EMPTY_RANGE": 422, "EXTRA_REFS": 422,
	"UNEXPECTED_PREREQUISITE": 422, "UNEXPECTED_OBJECTS": 422, "UNSAFE_CONTENT": 422, "DIGEST_MISMATCH": 422,
	"INTERNAL": 500, "SOURCE_UNAVAILABLE": 503,
}

const transferCodePrefix = "REVISION_TRANSFER_ERROR_CODE_"

// transferRefusal is a refused call: a code without its prefix, and the other
// fields of RevisionTransferError.
type transferRefusal struct{ code, field, existing string }

func (r *transferRefusal) Error() string { return fmt.Sprintf("%+v", *r) }

func refuseTransfer(code string, field ...string) error {
	return &transferRefusal{code: code, field: strings.Join(field, "")}
}

var (
	sha1Hex       = regexp.MustCompile(`^[0-9a-f]{40}$`)
	invalidBranch = regexp.MustCompile(`^$|^HEAD$|^@$|^-|^/|/$|^\.|/\.|//|\.\.|@\{|[\x00-\x20\x7f~^:?*\[\\]|\.lock(/|$)|\.$|^refs/`)
)

// transferRequestField names the first field that breaks a rule of its own.
func transferRequestField(m proto.Message) string {
	key := func(s string) bool { return s != "" && len(s) <= 128 }
	type rule struct {
		field string
		ok    bool
	}
	var rules []rule
	switch r := m.(type) {
	case *combinev1.CreateRevisionOfferRequest:
		rules = []rule{
			{"idempotency_key", key(r.IdempotencyKey)}, {"target_fort_id", r.TargetFortId != ""},
			{"target_repo_id", r.TargetRepoId != ""}, {"peer_principal", r.PeerPrincipal != ""},
			{"base_sha", sha1Hex.MatchString(r.BaseSha)}, {"head_sha", sha1Hex.MatchString(r.HeadSha)},
		}
	case *combinev1.ImportRevisionRequest:
		rules = []rule{
			{"source_fort_id", r.SourceFortId != ""}, {"offer_id", r.OfferId != ""},
			{"approved_base_ref", strings.HasPrefix(r.ApprovedBaseRef, "refs/heads/")},
			{"expected_bundle_sha256", hexSHA256.MatchString(r.ExpectedBundleSha256)},
			{"expected_head_sha", sha1Hex.MatchString(r.ExpectedHeadSha)}, {"idempotency_key", key(r.IdempotencyKey)},
		}
	case *combinev1.PromoteRevisionImportRequest:
		rules = []rule{
			{"target_branch", !invalidBranch.MatchString(r.TargetBranch)},
			{"expected_head_sha", sha1Hex.MatchString(r.ExpectedHeadSha)},
		}
	}
	for _, r := range rules {
		if !r.ok {
			return r.field
		}
	}
	return ""
}

func TestRevisionTransferRequests(t *testing.T) {
	for _, v := range loadTransferVectors(t).Requests {
		t.Run(v.ID, func(t *testing.T) {
			r := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, r)
			if got := transferRequestField(r); got != v.Field {
				t.Errorf("refused for %q, want %q", got, v.Field)
			}
		})
	}
}

func TestRevisionTransferRefusesUnknownFields(t *testing.T) {
	for _, v := range loadTransferVectors(t).RefusedJSON {
		t.Run(v.ID, func(t *testing.T) {
			mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(v.Type))
			if err != nil {
				t.Fatal(err)
			}
			if err := protojson.Unmarshal(v.Body, mt.New().Interface()); err == nil || !strings.Contains(err.Error(), "unknown field") {
				t.Errorf("got %v, want an unknown field", err)
			}
		})
	}
	// Nothing in an import request can say where the source is.
	fields := (&combinev1.ImportRevisionRequest{}).ProtoReflect().Descriptor().Fields()
	var names []string
	for i := range fields.Len() {
		names = append(names, string(fields.Get(i).Name()))
	}
	want := []string{"source_fort_id", "offer_id", "approved_base_ref", "expected_bundle_sha256", "expected_head_sha", "idempotency_key"}
	if !slices.Equal(names, want) {
		t.Errorf("fields %v, want %v", names, want)
	}
}

func TestRevisionTransferErrors(t *testing.T) {
	seen := map[string]bool{}
	for _, v := range loadTransferVectors(t).Errors {
		e := decodeStrict(t, "workfort.combine.v1.RevisionTransferError", v.Body).(*combinev1.RevisionTransferError)
		checkBinary(t, e)
		code := strings.TrimPrefix(e.Code.String(), transferCodePrefix)
		seen[code] = true
		if transferStatus[code] != v.Status {
			t.Errorf("%s: status %d, want %d", code, v.Status, transferStatus[code])
		}
	}
	for n, name := range combinev1.RevisionTransferErrorCode_name {
		if n != 0 && !seen[strings.TrimPrefix(name, transferCodePrefix)] {
			t.Errorf("no vector has %s", name)
		}
	}
}

type transferReplay struct {
	request proto.Message
	id      string
}

// transferModel is a small Combine in each of the two Forts that follows the
// rules of revision_transfer.proto.
type transferModel struct {
	world    transferWorld
	offers   []*combinev1.RevisionOffer
	bundles  map[string]string // by offer ID, gone once revoked
	imports  []*combinev1.RevisionImportReceipt
	replays  map[string]transferReplay
	branches map[string]map[string]string // by repository ID
	served   map[string][]string          // imported commits, by repository ID
}

func newTransferModel(w transferWorld) *transferModel {
	m := &transferModel{world: w, bundles: map[string]string{}, replays: map[string]transferReplay{}, branches: map[string]map[string]string{}, served: map[string][]string{}}
	for _, r := range w.Target.Repositories {
		m.branches[r.ID] = maps.Clone(r.Branches)
	}
	return m
}

func (c transferCall) can(capability, repoID string) bool {
	return slices.Contains(c.Grants, capability+":"+repoID)
}

// authorize checks a capability on a repository, by its exact name.
func (c transferCall) authorize(repoID, capability string) error {
	switch {
	case repoID != "" && c.can(capability, repoID):
		return nil
	case repoID != "" && slices.ContainsFunc([]string{"repo:read", "revision_transfer:offer", "revision_transfer:import", "revision_transfer:promote"},
		func(g string) bool { return c.can(g, repoID) }):
		return refuseTransfer("PERMISSION_DENIED")
	}
	return refuseTransfer("REPOSITORY_NOT_FOUND")
}

// check applies the rules of "The bundle".
func (m *transferModel) check(b transferBundle, base, head string) error {
	l := m.world.Limits
	switch {
	case b.SizeBytes > l.BundleSizeBytes:
		return refuseTransfer("LIMIT_EXCEEDED", "bundle_size_bytes")
	case !slices.Equal(b.Refs, []string{head}):
		return refuseTransfer("EXTRA_REFS")
	case !slices.Equal(b.Prerequisites, []string{base}):
		return refuseTransfer("UNEXPECTED_PREREQUISITE")
	case len(b.Commits) == 0:
		return refuseTransfer("EMPTY_RANGE")
	case len(b.Commits) > l.Commits:
		return refuseTransfer("LIMIT_EXCEEDED", "commit_shas")
	case b.DecompressedBytes > l.DecompressedBytes:
		return refuseTransfer("LIMIT_EXCEEDED", "decompressed_bytes")
	case b.ObjectCount > l.ObjectCount:
		return refuseTransfer("LIMIT_EXCEEDED", "object_count")
	case b.VerificationSeconds > l.VerificationSeconds:
		return refuseTransfer("LIMIT_EXCEEDED", "verification_time")
	}
	parent := base
	for _, c := range b.Commits {
		if !slices.Equal(c.Parents, []string{parent}) {
			return refuseTransfer("NON_LINEAR_HISTORY")
		}
		parent = c.Sha
	}
	if parent != head {
		return refuseTransfer("NON_LINEAR_HISTORY")
	}
	if b.UnexpectedObjects {
		return refuseTransfer("UNEXPECTED_OBJECTS")
	}
	for _, c := range b.Commits {
		if c.Unsafe != "" {
			return refuseTransfer("UNSAFE_CONTENT")
		}
	}
	return nil
}

func (b transferBundle) commitShas() []string {
	var shas []string
	for _, c := range b.Commits {
		shas = append(shas, c.Sha)
	}
	return shas
}

func (m *transferModel) createOffer(c transferCall, r *combinev1.CreateRevisionOfferRequest) (int, proto.Message, error) {
	src := m.world.Source
	repoID := src.Repositories[c.Repo]
	if err := c.authorize(repoID, "revision_transfer:offer"); err != nil {
		return 0, nil, err
	}
	if f := transferRequestField(r); f != "" {
		return 0, nil, refuseTransfer("INVALID_REQUEST", f)
	}
	key := "offer " + c.Caller + " " + repoID + " " + r.IdempotencyKey
	if old, ok := m.replays[key]; ok {
		if !proto.Equal(old.request, r) {
			return 0, nil, refuseTransfer("CONFLICT")
		}
		return 200, m.offerFor(c, old.id), nil
	}
	expires := c.Now.Add(time.Duration(m.world.OfferLifetimeSeconds.Default) * time.Second)
	if r.ExpiresAt != nil {
		expires = r.ExpiresAt.AsTime()
	}
	if !expires.After(c.Now) || expires.After(c.Now.Add(time.Duration(m.world.OfferLifetimeSeconds.Max)*time.Second)) {
		return 0, nil, refuseTransfer("INVALID_REQUEST", "expires_at")
	}
	if src.Peers[r.TargetFortId] != r.PeerPrincipal {
		return 0, nil, refuseTransfer("PEER_UNCONFIGURED")
	}
	if r.BaseSha == r.HeadSha {
		return 0, nil, refuseTransfer("EMPTY_RANGE")
	}
	b := m.world.Bundles[c.Export]
	if err := m.check(b, r.BaseSha, r.HeadSha); err != nil {
		return 0, nil, err
	}
	o := &combinev1.RevisionOffer{
		OfferId: fmt.Sprintf("offer_%d", len(m.offers)+1), SourceFortId: src.FortID, SourceRepoId: repoID,
		TargetFortId: r.TargetFortId, TargetRepoId: r.TargetRepoId, PeerPrincipal: r.PeerPrincipal,
		BaseSha: r.BaseSha, HeadSha: r.HeadSha, HeadTreeSha: b.Commits[len(b.Commits)-1].Tree, CommitShas: b.commitShas(),
		BundleSha256: b.Sha256, BundleSizeBytes: b.SizeBytes, DecompressedBytes: b.DecompressedBytes, ObjectCount: b.ObjectCount,
		CreatedAt: timestamppb.New(c.Now), ExpiresAt: timestamppb.New(expires), IdempotencyKey: r.IdempotencyKey,
	}
	m.offers = append(m.offers, o)
	m.bundles[o.OfferId] = c.Export
	m.replays[key] = transferReplay{r, o.OfferId}
	return 201, m.offerFor(c, o.OfferId), nil
}

// offer is a copy of an offer with its status at that time, or nil.
func (m *transferModel) offer(id string, now time.Time) *combinev1.RevisionOffer {
	i := slices.IndexFunc(m.offers, func(o *combinev1.RevisionOffer) bool { return o.OfferId == id })
	if i < 0 {
		return nil
	}
	o := proto.Clone(m.offers[i]).(*combinev1.RevisionOffer)
	switch {
	case o.RevokedAt != nil:
		o.Status = combinev1.RevisionOfferStatus_REVISION_OFFER_STATUS_REVOKED
	case !o.ExpiresAt.AsTime().After(now):
		o.Status = combinev1.RevisionOfferStatus_REVISION_OFFER_STATUS_EXPIRED
	default:
		o.Status = combinev1.RevisionOfferStatus_REVISION_OFFER_STATUS_ACTIVE
	}
	return o
}

// offerFor is an offer as the caller may see it: never with the idempotency key for
// its peer, whatever the grants.
func (m *transferModel) offerFor(c transferCall, id string) *combinev1.RevisionOffer {
	o := m.offer(id, c.Now)
	if o != nil && c.Caller == o.PeerPrincipal {
		o.IdempotencyKey = ""
	}
	return o
}

// readOffer is GET /revision-offers/{offer_id}; peer says that the caller is the
// one the offer is for.
func (m *transferModel) readOffer(c transferCall) (o *combinev1.RevisionOffer, peer bool, err error) {
	o = m.offerFor(c, c.OfferID)
	peer = o != nil && c.Caller == o.PeerPrincipal && slices.Contains(c.Grants, "revision_transfer:fetch")
	offerer := o != nil && c.can("revision_transfer:offer", o.SourceRepoId)
	if !peer && !offerer {
		return nil, false, refuseTransfer("OFFER_NOT_FOUND")
	}
	return o, peer, nil
}

// confirm asks the source as the target's own identity there.
func (m *transferModel) confirm(c transferCall, offerID, principal string) (*combinev1.RevisionOffer, error) {
	if string(c.Source) == `"unavailable"` {
		return nil, refuseTransfer("SOURCE_UNAVAILABLE")
	}
	o, _, err := m.readOffer(transferCall{Caller: principal, Grants: []string{"revision_transfer:fetch"}, OfferID: offerID, Now: c.Now})
	if err != nil || c.Source == nil {
		return o, err
	}
	raw, err := wire.Marshal(o)
	if err != nil {
		return nil, err
	}
	fields := map[string]any{}
	if err := json.Unmarshal(raw, &fields); err != nil {
		return nil, err
	}
	if err := json.Unmarshal(c.Source, &fields); err != nil {
		return nil, err
	}
	if raw, err = json.Marshal(fields); err != nil {
		return nil, err
	}
	o = &combinev1.RevisionOffer{}
	return o, protojson.Unmarshal(raw, o)
}

func (m *transferModel) importRevision(c transferCall, r *combinev1.ImportRevisionRequest) (int, proto.Message, error) {
	target := m.world.Target
	repo := target.Repositories[c.Repo]
	if err := c.authorize(repo.ID, "revision_transfer:import"); err != nil {
		return 0, nil, err
	}
	if f := transferRequestField(r); f != "" {
		return 0, nil, refuseTransfer("INVALID_REQUEST", f)
	}
	b := m.world.Bundles[c.Upload]
	if b.SizeBytes > m.world.Limits.BundleSizeBytes {
		return 0, nil, refuseTransfer("LIMIT_EXCEEDED", "bundle_size_bytes")
	}
	if b.Sha256 != r.ExpectedBundleSha256 {
		return 0, nil, refuseTransfer("DIGEST_MISMATCH")
	}

	key := "import " + c.Caller + " " + repo.ID + " " + r.IdempotencyKey
	if old, ok := m.replays[key]; ok {
		if !proto.Equal(old.request, r) {
			return 0, nil, &transferRefusal{code: "CONFLICT", existing: old.id}
		}
		i, err := m.imported(old.id, repo.ID)
		return 200, i, err
	}
	for _, i := range m.imports {
		if i.TargetRepoId != repo.ID || i.SourceFortId != r.SourceFortId || i.OfferId != r.OfferId {
			continue
		}
		if i.BundleSha256 != r.ExpectedBundleSha256 || i.HeadSha != r.ExpectedHeadSha {
			return 0, nil, &transferRefusal{code: "CONFLICT", existing: i.ImportId}
		}
		m.replays[key] = transferReplay{r, i.ImportId}
		return 200, i, nil
	}

	principal, configured := target.Peers[r.SourceFortId]
	if !configured {
		return 0, nil, refuseTransfer("PEER_UNCONFIGURED")
	}
	o, err := m.confirm(c, r.OfferId, principal)
	if err != nil {
		return 0, nil, err
	}
	switch {
	case o.OfferId != r.OfferId:
		return 0, nil, refuseTransfer("SOURCE_MISMATCH", "offer_id")
	case o.SourceFortId != r.SourceFortId:
		return 0, nil, refuseTransfer("SOURCE_MISMATCH", "source_fort_id")
	case o.TargetFortId != target.FortID:
		return 0, nil, refuseTransfer("RECIPIENT_MISMATCH", "target_fort_id")
	case o.TargetRepoId != repo.ID:
		return 0, nil, refuseTransfer("RECIPIENT_MISMATCH", "target_repo_id")
	case o.PeerPrincipal != principal:
		return 0, nil, refuseTransfer("RECIPIENT_MISMATCH", "peer_principal")
	case o.Status == combinev1.RevisionOfferStatus_REVISION_OFFER_STATUS_REVOKED:
		return 0, nil, refuseTransfer("OFFER_REVOKED")
	case o.Status == combinev1.RevisionOfferStatus_REVISION_OFFER_STATUS_EXPIRED || !o.ExpiresAt.AsTime().After(c.Now):
		return 0, nil, refuseTransfer("OFFER_EXPIRED")
	case o.Status != combinev1.RevisionOfferStatus_REVISION_OFFER_STATUS_ACTIVE:
		return 0, nil, refuseTransfer("SOURCE_MISMATCH", "status")
	case o.HeadSha != r.ExpectedHeadSha:
		return 0, nil, refuseTransfer("SOURCE_MISMATCH", "head_sha")
	case o.BundleSha256 != b.Sha256 || o.BundleSizeBytes != b.SizeBytes:
		return 0, nil, refuseTransfer("DIGEST_MISMATCH")
	}
	for _, i := range m.imports {
		if i.TargetRepoId == repo.ID && i.SourceFortId == o.SourceFortId && i.SourceRepoId == o.SourceRepoId &&
			i.PeerPrincipal == o.PeerPrincipal && i.BaseSha == o.BaseSha && i.HeadSha == o.HeadSha {
			return 0, nil, &transferRefusal{code: "CONFLICT", existing: i.ImportId}
		}
	}
	if !slices.Contains(repo.ApprovedBaseRefs, r.ApprovedBaseRef) || !slices.Contains(repo.Reachable[r.ApprovedBaseRef], o.BaseSha) {
		return 0, nil, refuseTransfer("BASE_NOT_APPROVED")
	}
	if err := m.check(b, o.BaseSha, o.HeadSha); err != nil {
		return 0, nil, err
	}
	switch {
	case o.HeadTreeSha != b.Commits[len(b.Commits)-1].Tree:
		return 0, nil, refuseTransfer("SOURCE_MISMATCH", "head_tree_sha")
	case !slices.Equal(o.CommitShas, b.commitShas()):
		return 0, nil, refuseTransfer("SOURCE_MISMATCH", "commit_shas")
	case o.DecompressedBytes != b.DecompressedBytes:
		return 0, nil, refuseTransfer("SOURCE_MISMATCH", "decompressed_bytes")
	case o.ObjectCount != b.ObjectCount:
		return 0, nil, refuseTransfer("SOURCE_MISMATCH", "object_count")
	}

	id := fmt.Sprintf("import_%d", len(m.imports)+1)
	i := &combinev1.RevisionImportReceipt{
		ImportId: id, SourceFortId: o.SourceFortId, SourceRepoId: o.SourceRepoId, TargetFortId: o.TargetFortId, TargetRepoId: o.TargetRepoId,
		OfferId: o.OfferId, PeerPrincipal: o.PeerPrincipal, BaseSha: o.BaseSha, HeadSha: o.HeadSha, HeadTreeSha: o.HeadTreeSha, CommitShas: o.CommitShas,
		BundleSha256: o.BundleSha256, BundleSizeBytes: o.BundleSizeBytes, DecompressedBytes: o.DecompressedBytes, ObjectCount: o.ObjectCount,
		QuarantineRef: "refs/workfort/imports/" + id, Status: combinev1.RevisionImportStatus_REVISION_IMPORT_STATUS_QUARANTINED, ImportedAt: timestamppb.New(c.Now),
	}
	m.imports = append(m.imports, i)
	m.replays[key] = transferReplay{r, id}
	return 201, i, nil
}

// imported finds an import of a repository.
func (m *transferModel) imported(id, repoID string) (*combinev1.RevisionImportReceipt, error) {
	for _, i := range m.imports {
		if i.ImportId == id && i.TargetRepoId == repoID {
			return i, nil
		}
	}
	return nil, refuseTransfer("IMPORT_NOT_FOUND")
}

func (m *transferModel) promote(c transferCall, r *combinev1.PromoteRevisionImportRequest) (int, proto.Message, error) {
	repo := m.world.Target.Repositories[c.Repo]
	if err := c.authorize(repo.ID, "revision_transfer:promote"); err != nil {
		return 0, nil, err
	}
	if f := transferRequestField(r); f != "" {
		return 0, nil, refuseTransfer("INVALID_REQUEST", f)
	}
	i, err := m.imported(c.ImportID, repo.ID)
	if err != nil {
		return 0, nil, err
	}
	tip, exists := m.branches[repo.ID][r.TargetBranch]
	switch {
	case r.TargetBranch == repo.DefaultBranch || slices.Contains(repo.ProtectedBranches, r.TargetBranch):
		return 0, nil, refuseTransfer("TRUNK_FORBIDDEN")
	case r.ExpectedHeadSha != i.HeadSha:
		return 0, nil, refuseTransfer("CONFLICT")
	case i.PromotedBranch == r.TargetBranch:
		return 200, &combinev1.PromoteRevisionImportResponse{Receipt: i}, nil
	case i.PromotedBranch != "":
		return 0, nil, refuseTransfer("ALREADY_PROMOTED")
	case exists && tip != i.HeadSha:
		return 0, nil, refuseTransfer("CONFLICT")
	}
	i.Status = combinev1.RevisionImportStatus_REVISION_IMPORT_STATUS_PROMOTED
	i.PromotedAt, i.PromotedBranch, i.PromotedBy = timestamppb.New(c.Now), r.TargetBranch, c.Caller
	m.branches[repo.ID][r.TargetBranch] = i.HeadSha
	m.served[repo.ID] = append(m.served[repo.ID], i.CommitShas...)
	return 200, &combinev1.PromoteRevisionImportResponse{Receipt: i}, nil
}

// answer runs one call. For a bundle, bytes is its name.
func (m *transferModel) answer(t *testing.T, c transferCall) (status int, body proto.Message, bytes string, err error) {
	if c.Caller == "" {
		return 0, nil, "", refuseTransfer("UNAUTHENTICATED")
	}
	method, path, _ := strings.Cut(c.Route, " /api/v1")
	switch method + " " + path {
	case "POST /repos/{repo}/revision-offers":
		status, body, err = m.createOffer(c, decodeStrict(t, "workfort.combine.v1.CreateRevisionOfferRequest", c.Request).(*combinev1.CreateRevisionOfferRequest))
	case "GET /revision-offers/{offer_id}":
		o, _, err := m.readOffer(c)
		return 200, o, "", err
	case "GET /revision-offers/{offer_id}/bundle":
		o, peer, err := m.readOffer(c)
		if err != nil {
			return 0, nil, "", err
		}
		if !peer || o.Status != combinev1.RevisionOfferStatus_REVISION_OFFER_STATUS_ACTIVE {
			return 0, nil, "", refuseTransfer("OFFER_NOT_FOUND")
		}
		return 200, nil, m.bundles[o.OfferId], nil
	case "POST /revision-offers/{offer_id}/revoke":
		decodeStrict(t, "workfort.combine.v1.RevokeRevisionOfferRequest", c.Request)
		o := m.offer(c.OfferID, c.Now)
		if o == nil || !c.can("revision_transfer:offer", o.SourceRepoId) {
			return 0, nil, "", refuseTransfer("OFFER_NOT_FOUND")
		}
		for _, stored := range m.offers {
			if stored.OfferId == c.OfferID && stored.RevokedAt == nil {
				stored.RevokedAt = timestamppb.New(c.Now)
				delete(m.bundles, c.OfferID)
			}
		}
		return 200, &combinev1.RevokeRevisionOfferResponse{Offer: m.offerFor(c, c.OfferID)}, "", nil
	case "POST /repos/{repo}/revision-imports":
		status, body, err = m.importRevision(c, decodeStrict(t, "workfort.combine.v1.ImportRevisionRequest", c.Request).(*combinev1.ImportRevisionRequest))
	case "POST /repos/{repo}/revision-imports/{import_id}/promote":
		status, body, err = m.promote(c, decodeStrict(t, "workfort.combine.v1.PromoteRevisionImportRequest", c.Request).(*combinev1.PromoteRevisionImportRequest))
	case "GET /repos/{repo}/revision-imports", "GET /repos/{repo}/revision-imports/{import_id}":
		repoID := m.world.Target.Repositories[c.Repo].ID
		if repoID == "" || !(c.can("repo:read", repoID) || c.can("revision_transfer:import", repoID) || c.can("revision_transfer:promote", repoID)) {
			return 0, nil, "", refuseTransfer("REPOSITORY_NOT_FOUND")
		}
		if strings.HasSuffix(path, "{import_id}") {
			i, err := m.imported(c.ImportID, repoID)
			return 200, i, "", err
		}
		list := &combinev1.ListRevisionImportsResponse{}
		for _, i := range slices.Backward(m.imports) {
			if i.TargetRepoId == repoID {
				list.Imports = append(list.Imports, i)
			}
		}
		return 200, list, "", nil
	default:
		t.Fatalf("no route %q", c.Route)
	}
	return status, body, "", err
}

func TestRevisionTransferSequences(t *testing.T) {
	v := loadTransferVectors(t)
	byID := map[string]transferSequence{}
	hidden := map[string]string{} // the one answer of each 404 code
	for _, s := range v.Sequences {
		if _, twice := byID[s.ID]; twice {
			t.Fatalf("two sequences %s", s.ID)
		}
		byID[s.ID] = s
	}
	for _, s := range v.Sequences {
		t.Run(s.ID, func(t *testing.T) {
			m := newTransferModel(v.World)
			var calls []transferCall
			for at := s; ; {
				calls = append(slices.Clone(at.Calls), calls...)
				if at.After == "" {
					break
				}
				next, ok := byID[at.After]
				if !ok {
					t.Fatalf("no sequence %q", at.After)
				}
				at = next
			}
			for n, c := range calls {
				status, body, bytes, err := m.answer(t, c)
				if c.Bytes != "" || bytes != "" {
					b := v.World.Bundles[bytes]
					headers := map[string]string{"Content-Type": "application/x-git-bundle", "Content-Length": fmt.Sprint(b.SizeBytes), "ETag": `"` + b.Sha256 + `"`}
					if err != nil || status != c.Status || bytes != c.Bytes || !reflect.DeepEqual(headers, c.Headers) {
						t.Errorf("call %d: got %d %q %v %v, want %d %q %v", n, status, bytes, headers, err, c.Status, c.Bytes, c.Headers)
					}
					continue
				}
				want := decodeStrict(t, c.Type, c.Body)
				checkBinary(t, want)
				if err != nil {
					r, ok := err.(*transferRefusal)
					if !ok {
						t.Fatal(err)
					}
					e, _ := want.(*combinev1.RevisionTransferError)
					got := transferRefusal{strings.TrimPrefix(e.GetCode().String(), transferCodePrefix), e.GetField(), e.GetExistingImportId()}
					if got != *r || c.Status != transferStatus[r.code] {
						t.Errorf("call %d: got %+v, want %d %+v", n, *r, c.Status, got)
					}
					if c.Status == 404 {
						if first, ok := hidden[r.code]; ok && first != e.String() {
							t.Errorf("call %d: %s tells hidden from missing", n, r.code)
						}
						hidden[r.code] = e.String()
					}
					continue
				}
				if status != c.Status || !proto.Equal(body, want) {
					t.Errorf("call %d: got %d %v\nwant %d %v", n, status, body, c.Status, want)
				}
			}
			repoID := v.World.Target.Repositories["app"].ID
			if !maps.Equal(m.branches[repoID], s.Target.Branches) || !slices.Equal(m.served[repoID], s.Target.ServedCommits) {
				t.Errorf("target has %v and serves %v, want %+v", m.branches[repoID], m.served[repoID], s.Target)
			}
		})
	}
}

// Every refusal is reached by a call, except a fault in Combine itself.
func TestRevisionTransferCoverage(t *testing.T) {
	v := loadTransferVectors(t)
	seen := map[string]bool{"INTERNAL": true}
	for _, s := range v.Sequences {
		for _, c := range s.Calls {
			if c.Status >= 400 {
				e := decodeStrict(t, c.Type, c.Body).(*combinev1.RevisionTransferError)
				seen[strings.TrimPrefix(e.Code.String(), transferCodePrefix)] = true
			}
		}
	}
	for code := range transferStatus {
		if !seen[code] {
			t.Errorf("no sequence ends with %s", code)
		}
	}
}

func TestRevisionTransferUnknownValues(t *testing.T) {
	var o combinev1.RevisionOffer
	if err := wire.Unmarshal([]byte(`{"offer_id":"offer_1","status":"REVISION_OFFER_STATUS_FUTURE"}`), &o); err != nil {
		t.Fatal(err)
	}
	if o.Status != combinev1.RevisionOfferStatus_REVISION_OFFER_STATUS_UNSPECIFIED {
		t.Errorf("status %v", o.Status)
	}
}
