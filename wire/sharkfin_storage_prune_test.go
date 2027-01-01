package wire_test

import (
	"cmp"
	"encoding/json"
	"fmt"
	"maps"
	"os"
	"slices"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/known/timestamppb"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
)

type pruneAttachment struct {
	ID          string    `json:"id"`
	Filename    string    `json:"filename"`
	ContentType string    `json:"content_type"`
	MediaKind   string    `json:"media_kind"`
	File        string    `json:"file"`
	SizeBytes   int64     `json:"size_bytes,string"`
	AttachedAt  time.Time `json:"attached_at"`
	Pinned      bool      `json:"pinned"`
	Held        bool      `json:"held"`
	Shared      bool      `json:"shared"`

	channel string
	removal *sharkfinv1.AttachmentRemoval
}

func (a *pruneAttachment) kind() sharkfinv1.AttachmentMediaKind {
	return sharkfinv1.AttachmentMediaKind(sharkfinv1.AttachmentMediaKind_value[a.MediaKind])
}

func (a *pruneAttachment) protected() bool { return a.Pinned || a.Held || a.Shared }

type pruneMessage struct {
	ID          int64              `json:"id,string"`
	Seq         int64              `json:"seq,string"`
	ChannelUUID string             `json:"channel_uuid"`
	Body        string             `json:"body"`
	Attachments []*pruneAttachment `json:"attachments"`
}

type pruneStore struct {
	Channels []struct{ UUID, Name, Type string } `json:"channels"`
	Messages []*pruneMessage                     `json:"messages"`
	Pending  []struct {
		File string `json:"file"`
	} `json:"pending"`
}

type pruneCaller struct {
	Read                []string `json:"read"`
	Clean               []string `json:"clean"`
	CleanFort           bool     `json:"clean_fort"`
	SeeReferenceEffects bool     `json:"see_reference_effects"`
	PolicyAdmin         bool     `json:"policy_admin"`
}

func (c *pruneCaller) mayClean(channel string) bool {
	return slices.Contains(c.Read, channel) && slices.Contains(c.Clean, channel)
}

type pruneStep struct {
	Op         string          `json:"op"`
	Caller     string          `json:"caller"`
	Request    json.RawMessage `json:"request"`
	Response   json.RawMessage `json:"response"`
	Error      string          `json:"error"`
	Attachment string          `json:"attachment"`
	Refused    bool            `json:"refused"`
	Set        json.RawMessage `json:"set"`
	Message    json.RawMessage `json:"message"`
	Now        time.Time       `json:"now"`
	Deleted    []string        `json:"deleted"`
	Removed    []string        `json:"removed"`
}

type pruneVectors struct {
	Statuses      map[string]int `json:"statuses"`
	RefusedBodies []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"refused_bodies"`
	Tombstones []struct {
		ID          string          `json:"id"`
		Type        string          `json:"type"`
		Valid       bool            `json:"valid"`
		Attachments []string        `json:"attachments"`
		Removed     []string        `json:"removed"`
		Body        json.RawMessage `json:"body"`
	} `json:"tombstones"`
	Callers   json.RawMessage            `json:"callers"`
	Stores    map[string]json.RawMessage `json:"stores"`
	Scenarios []struct {
		ID             string      `json:"id"`
		Now            time.Time   `json:"now"`
		Stores         []string    `json:"stores"`
		MaxAttachments int         `json:"max_attachments"`
		Steps          []pruneStep `json:"steps"`
	} `json:"scenarios"`
}

func loadPruneVectors(t *testing.T) pruneVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_storage_prune.json")
	if err != nil {
		t.Fatal(err)
	}
	var v pruneVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.RefusedBodies) == 0 || len(v.Tombstones) == 0 || len(v.Scenarios) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

func TestStoragePruneStatuses(t *testing.T) {
	got := loadPruneVectors(t).Statuses
	for n, name := range sharkfinv1.AttachmentStorageErrorCode_name {
		if _, ok := got[name]; ok != (n != 0) {
			t.Errorf("%s: has a status: %v", name, ok)
		}
	}
	if len(got) != len(sharkfinv1.AttachmentStorageErrorCode_name)-1 {
		t.Errorf("%d statuses", len(got))
	}
}

func TestStoragePruneRefusedBodies(t *testing.T) {
	for _, v := range loadPruneVectors(t).RefusedBodies {
		mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(v.Type))
		if err != nil {
			t.Fatal(err)
		}
		if err := protojson.Unmarshal(v.Body, mt.New().Interface()); err == nil {
			t.Errorf("%s: read without an error", v.ID)
		}
	}
}

// tombstoneView is what the attachment messages have in common.
type tombstoneView interface {
	GetId() string
	GetRemoval() *sharkfinv1.AttachmentRemoval
}

// checkTombstones collects the attachments in m, in order, and reports whether
// each keeps the rules of attachment_removal.proto.
func checkTombstones(m protoreflect.Message) (ids, removed []string, valid bool) {
	valid = true
	if a, ok := m.Interface().(tombstoneView); ok {
		ids = append(ids, a.GetId())
		gone := a.GetRemoval() != nil
		if gone {
			removed = append(removed, a.GetId())
			if l, ok := m.Interface().(interface {
				GetUrl() string
				GetUrlExpiresAt() string
				GetInline() bool
			}); ok {
				valid = l.GetUrl() == "" && l.GetUrlExpiresAt() == "" && !l.GetInline()
			}
		}
		if d, ok := m.Interface().(*sharkfinv1.AttachmentDetails); ok {
			valid = valid && (d.GetStatus() == "removed") == gone
		}
		return ids, removed, valid
	}
	if f := m.Descriptor().Fields().ByName("attachments"); f != nil {
		list := m.Get(f).List()
		for i := range list.Len() {
			id, gone, ok := checkTombstones(list.Get(i).Message())
			ids, removed, valid = append(ids, id...), append(removed, gone...), valid && ok
		}
	}
	return ids, removed, valid
}

func TestStoragePruneTombstones(t *testing.T) {
	for _, v := range loadPruneVectors(t).Tombstones {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, m)
			ids, removed, valid := checkTombstones(m.ProtoReflect())
			if !slices.Equal(ids, v.Attachments) || !slices.Equal(removed, v.Removed) || valid != v.Valid {
				t.Errorf("got %v, removed %v, valid %v", ids, removed, valid)
			}
		})
	}
}

const (
	pruneInvalid     = sharkfinv1.AttachmentStorageErrorCode_ATTACHMENT_STORAGE_ERROR_CODE_INVALID_REQUEST
	pruneUnconfirmed = sharkfinv1.AttachmentStorageErrorCode_ATTACHMENT_STORAGE_ERROR_CODE_CONFIRMATION_REQUIRED
	pruneDenied      = sharkfinv1.AttachmentStorageErrorCode_ATTACHMENT_STORAGE_ERROR_CODE_PERMISSION_DENIED
	pruneNotFound    = sharkfinv1.AttachmentStorageErrorCode_ATTACHMENT_STORAGE_ERROR_CODE_NOT_FOUND
	pruneStale       = sharkfinv1.AttachmentStorageErrorCode_ATTACHMENT_STORAGE_ERROR_CODE_PREVIEW_STALE
	pruneKeyConflict = sharkfinv1.AttachmentStorageErrorCode_ATTACHMENT_STORAGE_ERROR_CODE_IDEMPOTENCY_CONFLICT
	pruneRevision    = sharkfinv1.AttachmentStorageErrorCode_ATTACHMENT_STORAGE_ERROR_CODE_REVISION_CONFLICT

	scopeFort    = sharkfinv1.AttachmentStorageScopeKind_ATTACHMENT_STORAGE_SCOPE_KIND_FORT
	scopeChannel = sharkfinv1.AttachmentStorageScopeKind_ATTACHMENT_STORAGE_SCOPE_KIND_CHANNEL

	retainInherit  = sharkfinv1.AttachmentRetentionMode_ATTACHMENT_RETENTION_MODE_INHERIT
	retainDisabled = sharkfinv1.AttachmentRetentionMode_ATTACHMENT_RETENTION_MODE_DISABLED
	retainTTL      = sharkfinv1.AttachmentRetentionMode_ATTACHMENT_RETENTION_MODE_TTL
)

// maxTTLSeconds is 100 years of 365 days. As a time.Duration it doesn't overflow.
const maxTTLSeconds = 100 * 365 * 24 * 60 * 60

type prunePreview struct {
	caller    string
	scope     *sharkfinv1.AttachmentStorageScope
	set       []*pruneAttachment
	revisions map[string][2]int64
	expires   time.Time
}

type pruneRun struct {
	token    string
	scope    *sharkfinv1.AttachmentStorageScope
	channels []string // of the removed attachments
	response *sharkfinv1.ExecuteAttachmentPruneResponse
}

// pruneServer is a reference server for the rules of storage_prune_api.proto.
type pruneServer struct {
	now      time.Time
	max      int
	store    pruneStore
	callers  map[string]*pruneCaller
	previews map[string]*prunePreview
	runs     map[[2]string]pruneRun
	policies map[string]*sharkfinv1.AttachmentRetentionPolicy // "" is the Fort's
	unswept  []string                                         // files to check for references
}

func (s *pruneServer) attachments() (out []*pruneAttachment) {
	for _, m := range s.store.Messages {
		for _, a := range m.Attachments {
			a.channel = m.ChannelUUID
			out = append(out, a)
		}
	}
	return out
}

func (s *pruneServer) find(id string) *pruneAttachment {
	for _, a := range s.attachments() {
		if a.ID == id {
			return a
		}
	}
	return nil
}

func (s *pruneServer) channel(uuid string) (name, typ string) {
	for _, c := range s.store.Channels {
		if c.UUID == uuid {
			return c.Name, c.Type
		}
	}
	return "", ""
}

// used reports whether anything but the attachments in without uses file.
func (s *pruneServer) used(file string, without []*pruneAttachment) bool {
	for _, p := range s.store.Pending {
		if p.File == file {
			return true
		}
	}
	return slices.ContainsFunc(s.attachments(), func(a *pruneAttachment) bool {
		return a.File == file && a.removal == nil && !slices.Contains(without, a)
	})
}

func distinctBytes(set []*pruneAttachment, count func(*pruneAttachment) bool) int64 {
	files := map[string]int64{}
	for _, a := range set {
		if count == nil || count(a) {
			files[a.File] = a.SizeBytes
		}
	}
	var sum int64
	for _, n := range files {
		sum += n
	}
	return sum
}

// estimate is absent by permission alone, before any reference is looked at.
func (s *pruneServer) estimate(c *pruneCaller, set []*pruneAttachment) *int64 {
	if !c.SeeReferenceEffects {
		return nil
	}
	return proto.Int64(distinctBytes(set, func(a *pruneAttachment) bool { return !s.used(a.File, set) }))
}

func byAge(a, b *pruneAttachment) int {
	return cmp.Or(a.AttachedAt.Compare(b.AttachedAt), cmp.Compare(a.ID, b.ID))
}

// storageByKind has each file once within a kind.
func storageByKind(all []*pruneAttachment) (out []*sharkfinv1.AttachmentKindStorage) {
	kinds := map[sharkfinv1.AttachmentMediaKind][]*pruneAttachment{}
	for _, a := range all {
		kinds[a.kind()] = append(kinds[a.kind()], a)
	}
	for kind, set := range kinds {
		out = append(out, &sharkfinv1.AttachmentKindStorage{MediaKind: kind,
			AttachmentCount: int64(len(set)), LiveBytes: proto.Int64(distinctBytes(set, nil)),
			OldestAttachedAt: timestamppb.New(slices.MinFunc(set, byAge).AttachedAt),
			NewestAttachedAt: timestamppb.New(slices.MaxFunc(set, byAge).AttachedAt)})
	}
	slices.SortFunc(out, func(a, b *sharkfinv1.AttachmentKindStorage) int {
		return cmp.Or(cmp.Compare(b.GetLiveBytes(), a.GetLiveBytes()), cmp.Compare(a.MediaKind, b.MediaKind))
	})
	return out
}

func (s *pruneServer) list(c *pruneCaller, q *sharkfinv1.ListAttachmentStorageRequest) (proto.Message, sharkfinv1.AttachmentStorageErrorCode) {
	if q.PageSize < 0 || !knownKinds(q.MediaKinds) {
		return nil, pruneInvalid
	}
	if q.ChannelUuid != "" && !slices.Contains(c.Read, q.ChannelUuid) {
		return nil, pruneNotFound
	}
	var rows []*sharkfinv1.ChannelAttachmentStorage
	var total []*pruneAttachment // of every kind
	for _, ch := range s.store.Channels {
		if !slices.Contains(c.Read, ch.UUID) || (q.ChannelUuid != "" && q.ChannelUuid != ch.UUID) {
			continue
		}
		var all []*pruneAttachment
		for _, a := range s.attachments() {
			if a.channel != ch.UUID || a.removal != nil {
				continue
			}
			total = append(total, a)
			if len(q.MediaKinds) == 0 || slices.Contains(q.MediaKinds, a.kind()) {
				all = append(all, a)
			}
		}
		if len(all) == 0 {
			continue
		}
		rows = append(rows, &sharkfinv1.ChannelAttachmentStorage{ChannelUuid: ch.UUID, Channel: ch.Name, ChannelType: ch.Type,
			AttachmentCount: int64(len(all)), LiveBytes: proto.Int64(distinctBytes(all, nil)),
			OldestAttachedAt: timestamppb.New(slices.MinFunc(all, byAge).AttachedAt),
			NewestAttachedAt: timestamppb.New(slices.MaxFunc(all, byAge).AttachedAt), MediaKinds: storageByKind(all),
			CanPrune: c.mayClean(ch.UUID), EffectiveRetention: s.effective(ch.UUID)})
	}
	slices.SortFunc(rows, func(a, b *sharkfinv1.ChannelAttachmentStorage) int {
		return cmp.Or(cmp.Compare(b.GetLiveBytes(), a.GetLiveBytes()), cmp.Compare(a.ChannelUuid, b.ChannelUuid))
	})
	if q.PageToken != "" {
		i := slices.IndexFunc(rows, func(r *sharkfinv1.ChannelAttachmentStorage) bool { return "after:"+r.ChannelUuid == q.PageToken })
		if i < 0 {
			return nil, pruneInvalid
		}
		rows = rows[i+1:]
	}
	out := &sharkfinv1.ListAttachmentStorageResponse{Channels: rows, TotalAttachmentCount: int64(len(total)),
		TotalLiveBytes: proto.Int64(distinctBytes(total, nil)), TotalMediaKinds: storageByKind(total),
		CanPruneFort: c.CleanFort, FortEffectiveRetention: s.effective("")}
	if n := int(q.PageSize); n > 0 && len(rows) > n {
		out.Channels, out.NextPageToken = rows[:n], "after:"+rows[n-1].ChannelUuid
	}
	return out, 0
}

// knownEnum reports whether v is a value that this build knows, other than
// UNSPECIFIED. Decoding keeps unknown numbers.
func knownEnum(v protoreflect.Enum) bool {
	return v.Number() != 0 && v.Descriptor().Values().ByNumber(v.Number()) != nil
}

func knownKinds(kinds []sharkfinv1.AttachmentMediaKind) bool {
	return !slices.ContainsFunc(kinds, func(k sharkfinv1.AttachmentMediaKind) bool { return !knownEnum(k) })
}

func validScope(s *sharkfinv1.AttachmentStorageScope) bool {
	return s.GetKind() == scopeFort && s.GetChannelUuid() == "" || s.GetKind() == scopeChannel && s.GetChannelUuid() != ""
}

func mayPrune(c *pruneCaller, s *sharkfinv1.AttachmentStorageScope) sharkfinv1.AttachmentStorageErrorCode {
	switch {
	case s.Kind == scopeFort && !c.CleanFort:
		return pruneDenied
	case s.Kind == scopeChannel && !slices.Contains(c.Read, s.ChannelUuid):
		return pruneNotFound
	case s.Kind == scopeChannel && !c.mayClean(s.ChannelUuid):
		return pruneDenied
	}
	return 0
}

func (s *pruneServer) revisions(set []*pruneAttachment) map[string][2]int64 {
	out := map[string][2]int64{}
	for _, a := range set {
		out[a.channel] = [2]int64{s.policy("").GetRevision(), s.policy(a.channel).GetRevision()}
	}
	return out
}

func (s *pruneServer) preview(name string, q *sharkfinv1.PreviewAttachmentPruneRequest) (proto.Message, sharkfinv1.AttachmentStorageErrorCode) {
	c, f := s.callers[name], q.GetFilter()
	if !validScope(q.Scope) || f.GetMinSizeBytes() < 0 || !knownKinds(f.GetMediaKinds()) {
		return nil, pruneInvalid
	}
	if code := mayPrune(c, q.Scope); code != 0 {
		return nil, code
	}
	out := &sharkfinv1.PreviewAttachmentPruneResponse{Scope: q.Scope}
	if f != nil {
		slices.Sort(f.MediaKinds)
		f.MediaKinds = slices.Compact(f.MediaKinds)
		if proto.Size(f) > 0 {
			out.Filter = f
		}
	}
	var set []*pruneAttachment
	for _, a := range s.attachments() {
		if a.removal != nil || !c.mayClean(a.channel) ||
			(q.Scope.Kind == scopeChannel && a.channel != q.Scope.ChannelUuid) ||
			(f.GetOlderThan() != nil && !a.AttachedAt.Before(f.OlderThan.AsTime())) ||
			a.SizeBytes < f.GetMinSizeBytes() ||
			(len(f.GetMediaKinds()) > 0 && !slices.Contains(f.MediaKinds, a.kind())) {
			continue
		}
		if a.protected() {
			out.ExcludedCount++
		} else {
			set = append(set, a)
		}
	}
	slices.SortFunc(set, byAge)
	if s.max > 0 && len(set) > s.max {
		set, out.Limited = set[:s.max], true
	}
	out.MatchingCount = int64(len(set))
	out.EstimatedReclaimableBytes = s.estimate(c, set)
	if len(set) > 0 {
		out.PreviewToken = fmt.Sprintf("preview-%d", len(s.previews)+1)
		expires := s.now.Add(15 * time.Minute)
		out.ExpiresAt = timestamppb.New(expires)
		s.previews[out.PreviewToken] = &prunePreview{name, q.Scope, set, s.revisions(set), expires}
	}
	return out, 0
}

func (s *pruneServer) remove(set []*pruneAttachment, reason sharkfinv1.AttachmentRemovalReason) {
	for _, a := range set {
		a.removal = &sharkfinv1.AttachmentRemoval{RemovedAt: timestamppb.New(s.now), Reason: reason}
		if !slices.Contains(s.unswept, a.File) {
			s.unswept = append(s.unswept, a.File)
		}
	}
}

func (s *pruneServer) execute(name string, q *sharkfinv1.ExecuteAttachmentPruneRequest) (proto.Message, sharkfinv1.AttachmentStorageErrorCode) {
	if q.PreviewToken == "" || q.IdempotencyKey == "" || len(q.IdempotencyKey) > 255 {
		return nil, pruneInvalid
	}
	if !q.Confirm {
		return nil, pruneUnconfirmed
	}
	c, key := s.callers[name], [2]string{name, q.IdempotencyKey}
	noAccess := func(channel string) bool { return !c.mayClean(channel) }
	if run, ok := s.runs[key]; ok {
		if run.token != q.PreviewToken {
			return nil, pruneKeyConflict
		}
		if code := mayPrune(c, run.scope); code != 0 {
			return nil, code
		}
		if slices.ContainsFunc(run.channels, noAccess) {
			return nil, pruneStale
		}
		out := proto.Clone(run.response).(*sharkfinv1.ExecuteAttachmentPruneResponse)
		if !c.SeeReferenceEffects {
			out.EstimatedReclaimableBytes = nil
		}
		return out, 0
	}
	p := s.previews[q.PreviewToken]
	if p == nil || p.caller != name {
		return nil, pruneStale
	}
	if code := mayPrune(c, p.scope); code != 0 {
		return nil, code
	}
	channels := slices.Sorted(maps.Keys(p.revisions))
	if slices.ContainsFunc(channels, noAccess) ||
		!s.now.Before(p.expires) || !maps.Equal(p.revisions, s.revisions(p.set)) ||
		slices.ContainsFunc(p.set, func(a *pruneAttachment) bool { return a.removal != nil || a.protected() }) {
		return nil, pruneStale
	}
	out := &sharkfinv1.ExecuteAttachmentPruneResponse{RemovedCount: int64(len(p.set)),
		EstimatedReclaimableBytes: s.estimate(c, p.set), RemovedAt: timestamppb.New(s.now)}
	s.remove(p.set, sharkfinv1.AttachmentRemovalReason_ATTACHMENT_REMOVAL_REASON_PRUNE)
	s.runs[key] = pruneRun{q.PreviewToken, p.scope, channels, out}
	return out, 0
}

// policy is the stored policy of a channel, or of the Fort for "".
func (s *pruneServer) policy(channel string) *sharkfinv1.AttachmentRetentionPolicy {
	if p := s.policies[channel]; p != nil {
		return p
	}
	if channel == "" {
		return &sharkfinv1.AttachmentRetentionPolicy{Scope: &sharkfinv1.AttachmentStorageScope{Kind: scopeFort}, Mode: retainDisabled, Revision: proto.Int64(0)}
	}
	return &sharkfinv1.AttachmentRetentionPolicy{Scope: &sharkfinv1.AttachmentStorageScope{Kind: scopeChannel, ChannelUuid: channel}, Mode: retainInherit, Revision: proto.Int64(0)}
}

func (s *pruneServer) effective(channel string) *sharkfinv1.EffectiveAttachmentRetention {
	p := s.policy(channel)
	if p.Mode == retainInherit {
		p = s.policy("")
	}
	return &sharkfinv1.EffectiveAttachmentRetention{Mode: p.Mode, TtlSeconds: p.TtlSeconds, Source: p.Scope.Kind}
}

// fortPolicy is sent with the policy of a channel.
func (s *pruneServer) fortPolicy(channel string) *sharkfinv1.AttachmentRetentionPolicy {
	if channel == "" {
		return nil
	}
	return s.policy("")
}

func mayAdminister(c *pruneCaller, s *sharkfinv1.AttachmentStorageScope) sharkfinv1.AttachmentStorageErrorCode {
	switch {
	case !c.PolicyAdmin:
		return pruneDenied
	case s.Kind == scopeChannel && !slices.Contains(c.Read, s.ChannelUuid):
		return pruneNotFound
	}
	return 0
}

func (s *pruneServer) getPolicy(c *pruneCaller, q *sharkfinv1.GetAttachmentRetentionPolicyRequest) (proto.Message, sharkfinv1.AttachmentStorageErrorCode) {
	scope := &sharkfinv1.AttachmentStorageScope{Kind: q.ScopeKind, ChannelUuid: q.ChannelUuid}
	if !validScope(scope) {
		return nil, pruneInvalid
	}
	if code := mayAdminister(c, scope); code != 0 {
		return nil, code
	}
	return &sharkfinv1.GetAttachmentRetentionPolicyResponse{Policy: s.policy(q.ChannelUuid), Effective: s.effective(q.ChannelUuid), FortPolicy: s.fortPolicy(q.ChannelUuid)}, 0
}

func (s *pruneServer) updatePolicy(c *pruneCaller, q *sharkfinv1.UpdateAttachmentRetentionPolicyRequest) (proto.Message, sharkfinv1.AttachmentStorageErrorCode) {
	if !validScope(q.Scope) || !knownEnum(q.Mode) || q.ExpectedRevision == nil ||
		(q.Mode == retainInherit && q.Scope.Kind == scopeFort) ||
		(q.Mode == retainInherit) != (q.ExpectedFortRevision != nil) ||
		(q.Mode == retainTTL && (q.TtlSeconds <= 0 || q.TtlSeconds > maxTTLSeconds)) || (q.Mode != retainTTL && q.TtlSeconds != 0) {
		return nil, pruneInvalid
	}
	if code := mayAdminister(c, q.Scope); code != 0 {
		return nil, code
	}
	channel := q.Scope.ChannelUuid
	revision := s.policy(channel).GetRevision()
	if *q.ExpectedRevision != revision ||
		(q.ExpectedFortRevision != nil && *q.ExpectedFortRevision != s.policy("").GetRevision()) {
		return nil, pruneRevision
	}
	s.policies[channel] = &sharkfinv1.AttachmentRetentionPolicy{Scope: q.Scope, Mode: q.Mode, TtlSeconds: q.TtlSeconds,
		Revision: proto.Int64(revision + 1), UpdatedAt: timestamppb.New(s.now)}
	return &sharkfinv1.UpdateAttachmentRetentionPolicyResponse{Policy: s.policy(channel), Effective: s.effective(channel), FortPolicy: s.fortPolicy(channel)}, 0
}

// retention runs the policies and returns the IDs that it removed.
func (s *pruneServer) retention() []string {
	set, ids := []*pruneAttachment{}, []string{}
	for _, a := range s.attachments() {
		e := s.effective(a.channel)
		if e.Mode == retainTTL && a.removal == nil && !a.protected() &&
			a.AttachedAt.Before(s.now.Add(-time.Duration(e.TtlSeconds)*time.Second)) {
			set, ids = append(set, a), append(ids, a.ID)
		}
	}
	s.remove(set, sharkfinv1.AttachmentRemovalReason_ATTACHMENT_REMOVAL_REASON_RETENTION)
	return ids
}

// collect deletes the queued files that nothing uses now.
func (s *pruneServer) collect() []string {
	files := slices.DeleteFunc(s.unswept, func(f string) bool { return s.used(f, nil) })
	s.unswept = nil
	slices.Sort(files)
	return files
}

func (s *pruneServer) urlOf(a *pruneAttachment) *sharkfinv1.AttachmentUrl {
	return &sharkfinv1.AttachmentUrl{Url: "https://files.example/" + a.ID, UrlExpiresAt: s.now.Add(time.Hour).Format(time.RFC3339)}
}

func (s *pruneServer) attachment(a *pruneAttachment) *sharkfinv1.Attachment {
	out := &sharkfinv1.Attachment{Id: a.ID, Filename: a.Filename, ContentType: a.ContentType, SizeBytes: a.SizeBytes, Removal: a.removal}
	if a.removal == nil {
		u := s.urlOf(a)
		out.Url, out.UrlExpiresAt = u.Url, u.UrlExpiresAt
		major, _, _ := strings.Cut(a.ContentType, "/")
		out.Inline = slices.Contains([]string{"image", "video", "audio"}, major)
	}
	return out
}

func (s *pruneServer) messages(q *sharkfinv1.ListMessagesRequest) proto.Message {
	out := &sharkfinv1.ListMessagesResponse{Channel: q.Channel}
	for _, m := range s.store.Messages {
		if name, _ := s.channel(m.ChannelUUID); name != q.Channel {
			continue
		}
		cm := &sharkfinv1.ChannelMessage{Id: m.ID, Seq: m.Seq, Body: m.Body}
		for _, a := range m.Attachments {
			cm.Attachments = append(cm.Attachments, s.attachment(a))
		}
		out.Messages = append(out.Messages, cm)
	}
	return out
}

func (s *pruneServer) urls(q *sharkfinv1.CreateAttachmentUrlsRequest) proto.Message {
	out := &sharkfinv1.CreateAttachmentUrlsResponse{Urls: map[string]*sharkfinv1.AttachmentUrl{}}
	for _, id := range q.Ids {
		if a := s.find(id); a.removal == nil {
			out.Urls[id] = s.urlOf(a)
		}
	}
	return out
}

func (s *pruneServer) details(id string) proto.Message {
	a := s.find(id)
	v := s.attachment(a)
	name, _ := s.channel(a.channel)
	out := &sharkfinv1.AttachmentDetails{Id: v.Id, Filename: v.Filename, ContentType: v.ContentType, SizeBytes: v.SizeBytes,
		Inline: v.Inline, Url: v.Url, UrlExpiresAt: v.UrlExpiresAt, Status: "attached", Channel: name, ChannelUuid: a.channel, Removal: v.Removal}
	if v.Removal != nil {
		out.Status = "removed"
	}
	return out
}

// pruneTypes are the request and response of each call, without the package.
var pruneTypes = map[string][2]string{
	"list":          {"ListAttachmentStorageRequest", "ListAttachmentStorageResponse"},
	"preview":       {"PreviewAttachmentPruneRequest", "PreviewAttachmentPruneResponse"},
	"execute":       {"ExecuteAttachmentPruneRequest", "ExecuteAttachmentPruneResponse"},
	"get_policy":    {"GetAttachmentRetentionPolicyRequest", "GetAttachmentRetentionPolicyResponse"},
	"update_policy": {"UpdateAttachmentRetentionPolicyRequest", "UpdateAttachmentRetentionPolicyResponse"},
	"messages":      {"ListMessagesRequest", "ListMessagesResponse"},
	"urls":          {"CreateAttachmentUrlsRequest", "CreateAttachmentUrlsResponse"},
	"details":       {"", "AttachmentDetails"},
}

func (s *pruneServer) step(t *testing.T, v pruneStep) {
	t.Helper()
	unmarshal := func(raw json.RawMessage, dst any) {
		if err := json.Unmarshal(raw, dst); err != nil {
			t.Fatal(err)
		}
	}
	switch v.Op {
	case "share":
		a := s.find(v.Attachment)
		if (a.removal != nil) != v.Refused {
			t.Errorf("share refused: %v", a.removal != nil)
		}
		a.Shared = a.Shared || a.removal == nil
	case "protect":
		unmarshal(v.Set, s.find(v.Attachment))
	case "post":
		var m pruneMessage
		unmarshal(v.Message, &m)
		s.store.Messages = append(s.store.Messages, &m)
	case "advance":
		s.now = v.Now
	case "permissions":
		unmarshal(v.Set, s.callers[v.Caller])
	case "collect":
		if got := s.collect(); !slices.Equal(got, v.Deleted) {
			t.Errorf("deleted %v, want %v", got, v.Deleted)
		}
	case "retention":
		if got := s.retention(); !slices.Equal(got, v.Removed) {
			t.Errorf("removed %v, want %v", got, v.Removed)
		}
	default:
		s.call(t, v)
	}
}

func (s *pruneServer) call(t *testing.T, v pruneStep) {
	t.Helper()
	types, ok := pruneTypes[v.Op]
	c := s.callers[v.Caller]
	if !ok || c == nil {
		t.Fatalf("op %q, caller %q", v.Op, v.Caller)
	}
	var req, got proto.Message
	var code sharkfinv1.AttachmentStorageErrorCode
	if types[0] != "" {
		req = decodeStrict(t, "workfort.sharkfin.v1."+types[0], v.Request)
		checkBinary(t, req)
	}
	switch q := req.(type) {
	case *sharkfinv1.ListAttachmentStorageRequest:
		got, code = s.list(c, q)
	case *sharkfinv1.PreviewAttachmentPruneRequest:
		got, code = s.preview(v.Caller, q)
	case *sharkfinv1.ExecuteAttachmentPruneRequest:
		got, code = s.execute(v.Caller, q)
	case *sharkfinv1.GetAttachmentRetentionPolicyRequest:
		got, code = s.getPolicy(c, q)
	case *sharkfinv1.UpdateAttachmentRetentionPolicyRequest:
		got, code = s.updatePolicy(c, q)
	case *sharkfinv1.ListMessagesRequest:
		got = s.messages(q)
	case *sharkfinv1.CreateAttachmentUrlsRequest:
		got = s.urls(q)
	default:
		got = s.details(v.Attachment)
	}
	if want := sharkfinv1.AttachmentStorageErrorCode_value[v.Error]; int32(code) != want || (v.Error != "") != (want != 0) {
		t.Fatalf("error %v, want %q", code, v.Error)
	}
	if code != 0 {
		return
	}
	want := decodeStrict(t, "workfort.sharkfin.v1."+types[1], v.Response)
	checkBinary(t, want)
	if !proto.Equal(got, want) {
		t.Errorf("got  %v\nwant %v", got, want)
	}
}

func TestStoragePruneScenarios(t *testing.T) {
	v := loadPruneVectors(t)
	for _, sc := range v.Scenarios {
		if len(sc.Stores) == 0 || len(sc.Steps) == 0 {
			t.Fatalf("%s: empty", sc.ID)
		}
		for _, name := range sc.Stores {
			t.Run(sc.ID+"/"+name, func(t *testing.T) {
				s := &pruneServer{now: sc.Now, max: sc.MaxAttachments, previews: map[string]*prunePreview{},
					runs: map[[2]string]pruneRun{}, policies: map[string]*sharkfinv1.AttachmentRetentionPolicy{}}
				if err := json.Unmarshal(v.Stores[name], &s.store); err != nil {
					t.Fatal(err)
				}
				if err := json.Unmarshal(v.Callers, &s.callers); err != nil {
					t.Fatal(err)
				}
				for i, step := range sc.Steps {
					if !t.Run(fmt.Sprintf("%d-%s", i+1, step.Op), func(t *testing.T) { s.step(t, step) }) {
						return // later steps depend on this one
					}
				}
			})
		}
	}
}
