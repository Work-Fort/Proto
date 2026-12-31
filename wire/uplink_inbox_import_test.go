package wire_test

import (
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"maps"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	policyv1 "github.com/Work-Fort/Proto/gen/go/workfort/policy/v1"
	uplinkv1 "github.com/Work-Fort/Proto/gen/go/workfort/uplink/v1"
)

type inboxBody struct {
	ID    string          `json:"id"`
	Type  string          `json:"type"`
	Valid bool            `json:"valid"`
	Error string          `json:"error"`
	Body  json.RawMessage `json:"body"`

	EnvelopeVerified bool `json:"envelope_verified"` // only in deliveries
}

type inboxImportVectors struct {
	Messages      []inboxBody         `json:"messages"`
	RefusedBodies []inboxBody         `json:"refused_bodies"`
	AbsentFields  map[string][]string `json:"absent_fields"`
	Requests      []inboxBody         `json:"requests"`
	Previews      []inboxBody         `json:"previews"`
	ReaderPages   struct {
		PageSize     int               `json:"page_size"`
		People       int               `json:"people"`
		BeforePeople []json.RawMessage `json:"before_people"`
		PageLengths  []int             `json:"page_lengths"`
		Preview      json.RawMessage   `json:"preview"`
	} `json:"reader_pages"`
	Bindings []inboxBody `json:"bindings"`
	Sets     []struct {
		ID           string          `json:"id"`
		AdapterKind  string          `json:"adapter_kind"`
		Caller       json.RawMessage `json:"caller"`
		Preview      json.RawMessage `json:"preview"`
		LastRevision int64           `json:"last_revision,string"`
		Now          json.RawMessage `json:"now"`
		NewID        string          `json:"new_id"`
		Request      json.RawMessage `json:"request"`
		Error        string          `json:"error"`
		Binding      json.RawMessage `json:"binding"`
		Previous     json.RawMessage `json:"previous"`
	} `json:"sets"`
	Revokes []struct {
		ID      string          `json:"id"`
		Caller  json.RawMessage `json:"caller"`
		Now     json.RawMessage `json:"now"`
		Before  json.RawMessage `json:"before"`
		Request json.RawMessage `json:"request"`
		After   json.RawMessage `json:"after"`
		Error   string          `json:"error"`
	} `json:"revokes"`
	EffectiveReaders []struct {
		ID             string            `json:"id"`
		MailboxID      string            `json:"mailbox_id"`
		Rules          []json.RawMessage `json:"rules"`
		DirectoryStale bool              `json:"directory_stale"`
		Readers        []string          `json:"readers"`
		Error          string            `json:"error"`
	} `json:"effective_readers"`
	Runs struct {
		Callers map[string]inboxCaller `json:"callers"`
		State   json.RawMessage        `json:"state"`
		Cases   []struct {
			ID    string      `json:"id"`
			Steps []inboxStep `json:"steps"`
		} `json:"cases"`
	} `json:"runs"`
	Deliveries []inboxBody `json:"deliveries"`
}

func loadInboxImportVectors(t *testing.T) inboxImportVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/uplink_inbox_import_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v inboxImportVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"messages": len(v.Messages), "refused_bodies": len(v.RefusedBodies), "absent_fields": len(v.AbsentFields),
		"requests": len(v.Requests), "previews": len(v.Previews), "reader_pages": len(v.ReaderPages.PageLengths),
		"bindings": len(v.Bindings), "sets": len(v.Sets), "revokes": len(v.Revokes), "deliveries": len(v.Deliveries),
		"effective_readers": len(v.EffectiveReaders), "runs": len(v.Runs.Cases),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

// TestInboxImportMessages also checks that the vectors have every message of the
// file.
func TestInboxImportMessages(t *testing.T) {
	v := loadInboxImportVectors(t)
	types := map[protoreflect.FullName]bool{}
	read := func(typ string, raw json.RawMessage) {
		m := decodeStrict(t, typ, raw)
		checkBinary(t, m)
		markTypes(m.ProtoReflect(), types)
	}
	for _, m := range v.Messages {
		read(m.Type, m.Body)
	}
	for _, m := range v.Requests {
		if m.Error == "" {
			read(m.Type, m.Body)
		}
	}
	for _, m := range v.Previews {
		read("workfort.uplink.v1.PreviewInboxImportResponse", m.Body)
	}
	for _, m := range v.Deliveries {
		read("workfort.uplink.v1.Delivery", m.Body)
	}
	messages := uplinkv1.File_workfort_uplink_v1_inbox_import_proto.Messages()
	for i := range messages.Len() {
		if name := messages.Get(i).FullName(); !types[name] {
			t.Errorf("no vector has a %s", name)
		}
	}
}

func inboxMessage(t *testing.T, typ string) protoreflect.Message {
	t.Helper()
	mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(typ))
	if err != nil {
		t.Fatal(err)
	}
	return mt.New()
}

func TestInboxImportRefusedBodies(t *testing.T) {
	for _, v := range loadInboxImportVectors(t).RefusedBodies {
		if err := protojson.Unmarshal(v.Body, inboxMessage(t, v.Type).Interface()); err == nil {
			t.Errorf("%s: read without an error", v.ID)
		}
	}
}

func TestInboxImportAbsentFields(t *testing.T) {
	for typ, names := range loadInboxImportVectors(t).AbsentFields {
		fields := inboxMessage(t, typ).Descriptor().Fields()
		for _, name := range names {
			if fields.ByName(protoreflect.Name(name)) != nil {
				t.Errorf("%s has %s", typ, name)
			}
		}
	}
}

var inboxHash = regexp.MustCompile(`^[0-9a-f]{64}$`)

// inboxRequestError is what a request says by itself.
func inboxRequestError(m proto.Message) string {
	ok := uplinkEnumsValid(m.ProtoReflect())
	hash := func(s string) bool { return s == "" || inboxHash.MatchString(s) }
	switch r := m.(type) {
	case *uplinkv1.PreviewInboxImportRequest:
		ok = ok && r.MailboxId != "" && r.ReadersPageSize >= 0
	case *uplinkv1.SetInboxImportRequest:
		ok = ok && r.MailboxId != "" && r.ExpectedConnectionRevision >= 0 && r.ExpectedMailboxRevision >= 0 &&
			(r.ExpectedBindingRevision == nil || *r.ExpectedBindingRevision > 0) &&
			hash(r.ExpectedAccountFingerprint) && hash(r.ExpectedConsentDigest)
	case *uplinkv1.RevokeInboxImportRequest:
		ok = ok && r.ExpectedRevision > 0
	default:
		ok = false
	}
	if !ok {
		return "invalid_request"
	}
	return ""
}

func TestInboxImportRequests(t *testing.T) {
	for _, v := range loadInboxImportVectors(t).Requests {
		m := inboxMessage(t, v.Type).Interface()
		if err := protojson.Unmarshal(v.Body, m); err != nil {
			t.Errorf("%s: %v", v.ID, err)
		} else if got := inboxRequestError(m); got != v.Error {
			t.Errorf("%s: error %q, want %q", v.ID, got, v.Error)
		}
	}
}

func inboxSourceValid(s *uplinkv1.InboxImportSource) bool {
	if s.GetHost() == "" || s.Port < 1 || s.Port > 65535 || s.Username == "" || !inboxHash.MatchString(s.AccountFingerprint) {
		return false
	}
	switch s.Protocol {
	case uplinkv1.InboxImportProtocol_INBOX_IMPORT_PROTOCOL_IMAP:
		return s.Folder != ""
	case uplinkv1.InboxImportProtocol_INBOX_IMPORT_PROTOCOL_POP3:
		return s.Folder == ""
	}
	return false
}

func inboxKind(principal string) uplinkv1.InboxImportReaderKind {
	if principal == "*" {
		return uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_EVERYONE
	}
	kind, name, _ := strings.Cut(principal, ":")
	if name == "" {
		return uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_UNSPECIFIED
	}
	return map[string]uplinkv1.InboxImportReaderKind{
		"user":  uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_USER,
		"agent": uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_AGENT,
		"group": uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_GROUP,
		"team":  uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_TEAM,
	}[kind]
}

// inboxPreviewValid checks a preview with the readers of all its pages.
func inboxPreviewValid(p *uplinkv1.PreviewInboxImportResponse, readers []*uplinkv1.InboxImportReader) bool {
	var agents int
	var groups, everyone bool
	for i, r := range readers {
		if r.Kind == 0 || r.Kind != inboxKind(r.Principal) || i > 0 && readers[i-1].Principal >= r.Principal {
			return false
		}
		switch r.Kind {
		case uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_AGENT:
			agents++
		case uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_GROUP, uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_TEAM:
			groups = true
		case uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_EVERYONE:
			everyone = true
		}
	}
	is := func(b *bool, want bool) bool { return b != nil && *b == want }
	b := p.ExistingBinding
	return p.ConnectionId != "" && p.ConnectionRevision > 0 && inboxSourceValid(p.Source) &&
		p.MailboxId != "" && p.MailboxRevision > 0 && uplinkEnumsValid(p.ProtoReflect()) &&
		p.EffectiveReadersTotal != nil && int(*p.EffectiveReadersTotal) == len(readers) &&
		is(p.IncludesAgents, agents > 0) && is(p.IncludesGroups, groups) && is(p.IncludesEveryone, everyone) &&
		(agents <= 1 || p.MailboxClass == uplinkv1.MailboxClass_MAILBOX_CLASS_HUMAN) &&
		is(p.IncludesForwardsAliasesBcc, true) && is(p.VerifiesDomainOrSending, false) &&
		inboxHash.MatchString(p.ConsentDigest) &&
		(b == nil || inboxBindingValid(b) && b.State == uplinkv1.InboxImportState_INBOX_IMPORT_STATE_ACTIVE && b.ConnectionId == p.ConnectionId)
}

func TestInboxImportPreviews(t *testing.T) {
	for _, v := range loadInboxImportVectors(t).Previews {
		p := readAccess[*uplinkv1.PreviewInboxImportResponse](t, v.Body)
		if got := inboxPreviewValid(p, p.EffectiveReaders); got != v.Valid {
			t.Errorf("%s: valid %v", v.ID, got)
		}
	}
}

func TestInboxImportReaderPages(t *testing.T) {
	v := loadInboxImportVectors(t).ReaderPages
	var all []*uplinkv1.InboxImportReader
	for _, raw := range v.BeforePeople {
		all = append(all, readAccess[*uplinkv1.InboxImportReader](t, raw))
	}
	for i := range v.People {
		all = append(all, &uplinkv1.InboxImportReader{
			Principal: fmt.Sprintf("user:sub_%04d", i), Kind: uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_USER,
		})
	}
	var seen []*uplinkv1.InboxImportReader
	var last *uplinkv1.PreviewInboxImportResponse
	for i, n := range v.PageLengths {
		p := readAccess[*uplinkv1.PreviewInboxImportResponse](t, v.Preview)
		p.EffectiveReaders = all[len(seen):min(len(seen)+v.PageSize, len(all))]
		if i < len(v.PageLengths)-1 {
			p.NextReadersPageToken = fmt.Sprintf("p%d", i+1)
		}
		checkBinary(t, p)
		if len(p.EffectiveReaders) != n {
			t.Errorf("page %d has %d readers, want %d", i, len(p.EffectiveReaders), n)
		}
		// One page alone never passes for the whole set.
		if inboxPreviewValid(p, p.EffectiveReaders) {
			t.Errorf("page %d passes for the whole set", i)
		}
		seen, last = append(seen, p.EffectiveReaders...), p
	}
	if !inboxPreviewValid(last, seen) {
		t.Error("the pages together aren't the whole set")
	}
}

func inboxBindingValid(b *uplinkv1.InboxImportBinding) bool {
	if b.Id == "" || b.ConnectionId == "" || b.MailboxId == "" || b.Revision < 1 || !inboxSourceValid(b.Source) ||
		uplinkv1.MailboxClass_name[int32(b.MailboxClass)] == "" || b.MailboxClass == 0 ||
		uplinkv1.InboxImportMode_name[int32(b.ImportMode)] == "" || b.ImportMode == 0 ||
		!inboxHash.MatchString(b.ConsentDigest) || b.AuthorizedBy.GetKind() != "user" || b.AuthorizedAt == nil {
		return false
	}
	switch b.State {
	case uplinkv1.InboxImportState_INBOX_IMPORT_STATE_ACTIVE:
		return b.RevokedBy == nil && b.RevokedAt == nil && b.RevocationReason == 0
	case uplinkv1.InboxImportState_INBOX_IMPORT_STATE_REVOKED:
		if b.RevokedAt == nil {
			return false
		}
		switch b.RevocationReason {
		case uplinkv1.InboxImportRevocationReason_INBOX_IMPORT_REVOCATION_REASON_USER_REVOKED,
			uplinkv1.InboxImportRevocationReason_INBOX_IMPORT_REVOCATION_REASON_REMAPPED:
			return b.RevokedBy != nil
		case uplinkv1.InboxImportRevocationReason_INBOX_IMPORT_REVOCATION_REASON_ACCOUNT_CHANGED:
			return b.RevokedBy == nil
		case uplinkv1.InboxImportRevocationReason_INBOX_IMPORT_REVOCATION_REASON_CONNECTION_DELETED,
			uplinkv1.InboxImportRevocationReason_INBOX_IMPORT_REVOCATION_REASON_MAILBOX_DELETED:
			return true
		}
	}
	return false
}

func TestInboxImportBindings(t *testing.T) {
	for _, v := range loadInboxImportVectors(t).Bindings {
		if got := inboxBindingValid(readAccess[*uplinkv1.InboxImportBinding](t, v.Body)); got != v.Valid {
			t.Errorf("%s: valid %v", v.ID, got)
		}
	}
}

func inboxTime(t *testing.T, raw json.RawMessage) *timestamppb.Timestamp {
	t.Helper()
	ts := &timestamppb.Timestamp{}
	if err := protojson.Unmarshal(raw, ts); err != nil {
		t.Fatal(err)
	}
	return ts
}

func inboxRevoke(b *uplinkv1.InboxImportBinding, reason uplinkv1.InboxImportRevocationReason, by *commonv1.ActorRef, now *timestamppb.Timestamp) *uplinkv1.InboxImportBinding {
	b = proto.CloneOf(b)
	b.State = uplinkv1.InboxImportState_INBOX_IMPORT_STATE_REVOKED
	b.Revision++
	b.RevocationReason, b.RevokedBy, b.RevokedAt, b.UpdatedAt = reason, by, now, now
	return b
}

// inboxSet is a reference server for a set, by the rules under "Consent". p is what
// a preview says now, and last the revision of the connection's last binding. What the
// request leaves out isn't checked.
func inboxSet(p *uplinkv1.PreviewInboxImportResponse, adapter string, last int64, r *uplinkv1.SetInboxImportRequest,
	id string, by *commonv1.ActorRef, now *timestamppb.Timestamp,
) (binding, previous *uplinkv1.InboxImportBinding, code string) {
	if code := inboxRequestError(r); code != "" {
		return nil, nil, code
	}
	current := p.ExistingBinding
	switch {
	case adapter != uplinkv1.ProviderAdapterKind_PROVIDER_ADAPTER_KIND_IMAP_SMTP.String():
		return nil, nil, "state_conflict"
	case r.ExpectedConnectionRevision != 0 && r.ExpectedConnectionRevision != p.ConnectionRevision,
		r.ExpectedMailboxRevision != 0 && r.ExpectedMailboxRevision != p.MailboxRevision,
		r.ExpectedBindingRevision != nil && (current == nil || current.Revision != *r.ExpectedBindingRevision),
		r.ExpectedBindingRevision == nil && r.ExpectedConsentDigest != "" && current != nil:
		return nil, nil, "revision_conflict"
	case r.ExpectedAccountFingerprint != "" && r.ExpectedAccountFingerprint != p.Source.AccountFingerprint,
		r.ExpectedConsentDigest != "" && r.ExpectedConsentDigest != p.ConsentDigest:
		return nil, nil, "consent_conflict"
	}
	if current != nil {
		previous = inboxRevoke(current, uplinkv1.InboxImportRevocationReason_INBOX_IMPORT_REVOCATION_REASON_REMAPPED, by, now)
		last = previous.Revision
	}
	return &uplinkv1.InboxImportBinding{
		Id: id, ConnectionId: p.ConnectionId, MailboxId: p.MailboxId, MailboxName: p.MailboxName, MailboxClass: p.MailboxClass,
		State: uplinkv1.InboxImportState_INBOX_IMPORT_STATE_ACTIVE, ImportMode: p.ImportMode, Source: p.Source, Revision: last + 1,
		ConsentDigest: p.ConsentDigest, PolicyRevision: p.PolicyRevision, BundlesVersion: p.BundlesVersion,
		AuthorizedBy: by, AuthorizedAt: now, CreatedAt: now, UpdatedAt: now,
	}, previous, ""
}

func TestInboxImportSets(t *testing.T) {
	for _, v := range loadInboxImportVectors(t).Sets {
		t.Run(v.ID, func(t *testing.T) {
			p := readAccess[*uplinkv1.PreviewInboxImportResponse](t, v.Preview)
			r := &uplinkv1.SetInboxImportRequest{}
			if err := protojson.Unmarshal(v.Request, r); err != nil {
				t.Fatal(err)
			}
			if !inboxPreviewValid(p, p.EffectiveReaders) || p.MailboxId != r.MailboxId || p.ImportMode != r.ImportMode {
				t.Fatal("not a preview for this request")
			}
			got, previous, code := inboxSet(p, v.AdapterKind, v.LastRevision, r, v.NewID, readAccess[*commonv1.ActorRef](t, v.Caller), inboxTime(t, v.Now))
			if code != v.Error {
				t.Fatalf("error %q, want %q", code, v.Error)
			}
			if code != "" {
				return
			}
			uplinkEqual(t, "binding", got, readAccess[*uplinkv1.InboxImportBinding](t, v.Binding))
			if !inboxBindingValid(got) {
				t.Error("the new binding isn't valid")
			}
			if (previous != nil) != (v.Previous != nil) {
				t.Fatalf("previous %v", previous)
			}
			if previous != nil {
				uplinkEqual(t, "previous", previous, readAccess[*uplinkv1.InboxImportBinding](t, v.Previous))
			}
		})
	}
}

// TestInboxImportSetDigests checks that the previews of the sets have the same digest
// exactly when all that it covers is the same.
func TestInboxImportSetDigests(t *testing.T) {
	covered, digests := map[string]string{}, map[string]string{}
	for _, v := range loadInboxImportVectors(t).Sets {
		p := readAccess[*uplinkv1.PreviewInboxImportResponse](t, v.Preview)
		c := inboxCovered(p, p.EffectiveReaders, false, v.LastRevision)
		if d, ok := digests[c]; ok && d != p.ConsentDigest {
			t.Errorf("%s: another digest for the same consent", v.ID)
		}
		if other, ok := covered[p.ConsentDigest]; ok && other != c {
			t.Errorf("%s: the same digest for another consent", v.ID)
		}
		digests[c], covered[p.ConsentDigest] = p.ConsentDigest, c
	}
}

// inboxRevokeError is why a revoke of a binding is refused.
func inboxRevokeError(before *uplinkv1.InboxImportBinding, r *uplinkv1.RevokeInboxImportRequest) string {
	if code := inboxRequestError(r); code != "" {
		return code
	}
	switch {
	case before == nil:
		return "not_found"
	case r.ExpectedRevision != before.Revision:
		return "revision_conflict"
	case before.State != uplinkv1.InboxImportState_INBOX_IMPORT_STATE_ACTIVE:
		return "state_conflict"
	}
	return ""
}

func TestInboxImportRevokes(t *testing.T) {
	for _, v := range loadInboxImportVectors(t).Revokes {
		t.Run(v.ID, func(t *testing.T) {
			var before *uplinkv1.InboxImportBinding
			if v.Before != nil {
				before = readAccess[*uplinkv1.InboxImportBinding](t, v.Before)
			}
			r := readAccess[*uplinkv1.RevokeInboxImportRequest](t, v.Request)
			code := inboxRevokeError(before, r)
			if code != v.Error {
				t.Fatalf("error %q, want %q", code, v.Error)
			}
			if code == "" {
				after := inboxRevoke(before, uplinkv1.InboxImportRevocationReason_INBOX_IMPORT_REVOCATION_REASON_USER_REVOKED,
					readAccess[*commonv1.ActorRef](t, v.Caller), inboxTime(t, v.Now))
				uplinkEqual(t, "after", after, readAccess[*uplinkv1.InboxImportBinding](t, v.After))
			}
		})
	}
}

// readers is the canonical set of who can read the mailbox, by the rules of the
// policy.
func (p *uplinkPolicy) readers() (readers []string, code string) {
	if p.c.DirectoryStale {
		return nil, "directory_unavailable"
	}
	var names []string
	for _, e := range p.directory.Principals {
		names = append(names, e.Kind+":"+e.Principal)
	}
	// Who has rights is in the rules too, also when the directory doesn't know them.
	for _, g := range p.policy.Groups {
		names = append(names, g.Members...)
	}
	for _, r := range p.policy.Rules {
		names = append(names, r.Principals...)
	}
	for _, a := range slices.Concat(p.policy.BundleAssignments, p.bundles.Assignments) {
		names = append(names, a.Principals...)
	}
	slices.Sort(names)
	for _, name := range slices.Compact(names) {
		can := false
		switch inboxKind(name) {
		case uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_USER, uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_AGENT:
			q := *p
			q.c.Caller.Kind, q.c.Caller.Principal, _ = strings.Cut(name, ":")
			can = q.allowed("read")
		case uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_GROUP, uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_TEAM,
			uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_EVERYONE:
			can = p.givesRead(name)
		}
		if can {
			readers = append(readers, name)
		}
	}
	return readers, ""
}

// givesRead reports whether a group, a team or "*" lets its people read the mailbox.
// None does for a sensitive one.
func (p *uplinkPolicy) givesRead(name string) bool {
	if p.mailbox.Sensitive {
		return false
	}
	gives := func(principals []string, scope map[string]string, grants []*policyv1.Grant) bool {
		return slices.Contains(principals, name) && p.inScope(scope) && slices.ContainsFunc(grants, func(g *policyv1.Grant) bool {
			return p.inScope(g.Scope) && (g.Permission == "*" && len(g.Scope) == 0 || uplinkNames(g.Permission, uplinkRead, false))
		})
	}
	for _, r := range p.policy.Rules {
		if gives(r.Principals, nil, r.Grants) {
			return true
		}
	}
	for _, a := range slices.Concat(p.policy.BundleAssignments, p.bundles.Assignments) {
		for _, b := range p.bundles.Bundles {
			if b.Name == a.Bundle && gives(a.Principals, a.Scope, b.Grants) {
				return true
			}
		}
	}
	return false
}

func TestInboxImportEffectiveReaders(t *testing.T) {
	for _, v := range loadInboxImportVectors(t).EffectiveReaders {
		t.Run(v.ID, func(t *testing.T) {
			p, mailboxes := loadUplinkPolicy(t)
			p.c.DirectoryStale, p.mailbox = v.DirectoryStale, mailboxes[v.MailboxID]
			for _, raw := range v.Rules {
				p.policy.Rules = append(p.policy.Rules, readAccess[*policyv1.Rule](t, raw))
			}
			got, code := p.readers()
			if code != v.Error || !slices.Equal(got, v.Readers) {
				t.Errorf("readers %q, error %q", got, code)
			}
		})
	}
}

type inboxCaller struct {
	Actor    json.RawMessage `json:"actor"`
	Provider bool            `json:"provider"`
	Manages  []string        `json:"manages"`
	Reads    []string        `json:"reads"`
}

type inboxStep struct {
	Op               string   `json:"op"`
	Caller           string   `json:"caller"`
	MailboxID        string   `json:"mailbox_id"`
	ImportMode       string   `json:"import_mode"`
	PageSize         int      `json:"page_size"`
	As               string   `json:"as"`
	Of               string   `json:"of"`
	Preview          string   `json:"preview"`
	ExpectedRevision int64    `json:"expected_revision,string"`
	Fetch            string   `json:"fetch"`
	Folder           string   `json:"folder"`
	Messages         []string `json:"messages"`

	Error       string   `json:"error"`
	Readers     []string `json:"readers"`
	NextPage    bool     `json:"next_page"`
	Revision    int64    `json:"revision,string"`
	State       string   `json:"state"`
	Reason      string   `json:"reason"`
	MailboxName *string  `json:"mailbox_name"`
	Imported    []string `json:"imported"`

	// Only in a change.
	Username           string              `json:"username"`
	AccountFingerprint string              `json:"account_fingerprint"`
	NewReaders         map[string][]string `json:"-"`
	Sensitive          map[string]bool     `json:"sensitive"`
	Mail               map[string][]string `json:"mail"`
	DirectoryStale     *bool               `json:"directory_stale"`
	ProviderDown       *bool               `json:"provider_down"`
}

// UnmarshalJSON exists because readers is a list in a preview, and a map of mailboxes
// in a change.
func (s *inboxStep) UnmarshalJSON(raw []byte) error {
	type plain inboxStep
	var change struct {
		Op      string          `json:"op"`
		Readers json.RawMessage `json:"readers"`
	}
	if err := json.Unmarshal(raw, &change); err != nil {
		return err
	}
	if change.Op != "change" {
		return json.Unmarshal(raw, (*plain)(s))
	}
	var fields map[string]json.RawMessage
	if err := json.Unmarshal(raw, &fields); err != nil {
		return err
	}
	delete(fields, "readers")
	rest, err := json.Marshal(fields)
	if err != nil {
		return err
	}
	if err := json.Unmarshal(rest, (*plain)(s)); err != nil || change.Readers == nil {
		return err
	}
	return json.Unmarshal(change.Readers, &s.NewReaders)
}

// inboxCovered is all that the digest of a preview covers. The tests hash it or
// compare it; how a server makes its digest is its own business.
func inboxCovered(p *uplinkv1.PreviewInboxImportResponse, readers []*uplinkv1.InboxImportReader, sensitive bool, last int64) string {
	names := []string{}
	for _, r := range readers {
		names = append(names, r.Principal)
	}
	raw, err := json.Marshal([]any{
		p.ConnectionId, p.ConnectionRevision, p.Source.AccountFingerprint, p.Source.Protocol, p.Source.Folder,
		p.MailboxId, p.MailboxRevision, p.MailboxClass, sensitive, p.ImportMode, p.PolicyRevision, p.BundlesVersion, names, last,
	})
	if err != nil {
		panic(err)
	}
	return string(raw)
}

type inboxMailbox struct {
	Name      string   `json:"name"`
	Class     string   `json:"mailbox_class"`
	Sensitive bool     `json:"sensitive"`
	Revision  int64    `json:"revision,string"`
	Readers   []string `json:"readers"`
}

// inboxToken is what a page token is bound to, and where the next page starts.
type inboxToken struct {
	caller, digest string
	pageSize       int
	offset         int
}

type inboxFetch struct {
	bindingID string
	source    *uplinkv1.InboxImportSource
	messages  []string
}

// inboxServer is a reference server for one connection.
type inboxServer struct {
	t       *testing.T
	callers map[string]inboxCaller

	ConnectionID       string                   `json:"connection_id"`
	ConnectionRevision int64                    `json:"connection_revision,string"`
	RawSource          json.RawMessage          `json:"source"`
	PolicyRevision     int64                    `json:"policy_revision,string"`
	BundlesVersion     string                   `json:"bundles_version"`
	Mailboxes          map[string]*inboxMailbox `json:"mailboxes"`
	Mail               map[string][]string      `json:"mail"`

	source         *uplinkv1.InboxImportSource
	directoryStale bool
	providerDown   bool

	binding  *uplinkv1.InboxImportBinding // the last one
	bindings int
	seen     map[string]bool // the position of the binding, with its baseline
	previews map[string]*uplinkv1.PreviewInboxImportResponse
	tokens   map[string]*inboxToken
	fetches  map[string]*inboxFetch
}

func (s *inboxServer) active() bool {
	return s.binding.GetState() == uplinkv1.InboxImportState_INBOX_IMPORT_STATE_ACTIVE
}

// person checks who calls, before anything of the request.
func (s *inboxServer) person(caller string) string {
	c := s.callers[caller]
	if readAccess[*commonv1.ActorRef](s.t, c.Actor).Kind != "user" || !c.Provider {
		return "permission_denied"
	}
	return ""
}

func (s *inboxServer) mayImport(caller, mailbox string) string {
	c := s.callers[caller]
	switch {
	case s.Mailboxes[mailbox] == nil:
		return "not_found"
	case slices.Contains(c.Manages, mailbox):
		return ""
	case slices.Contains(c.Reads, mailbox):
		return "permission_denied"
	}
	return "not_found"
}

// preview is what a preview says now, with all readers.
func (s *inboxServer) preview(caller, mailbox string, mode uplinkv1.InboxImportMode) (*uplinkv1.PreviewInboxImportResponse, string) {
	if code := s.person(caller); code != "" {
		return nil, code
	}
	if code := s.mayImport(caller, mailbox); code != "" {
		return nil, code
	}
	if s.directoryStale {
		return nil, "directory_unavailable"
	}
	m := s.Mailboxes[mailbox]
	p := &uplinkv1.PreviewInboxImportResponse{
		ConnectionId: s.ConnectionID, ConnectionRevision: s.ConnectionRevision, Source: proto.CloneOf(s.source),
		MailboxId: mailbox, MailboxName: m.Name, MailboxRevision: m.Revision,
		MailboxClass: uplinkv1.MailboxClass(uplinkv1.MailboxClass_value[m.Class]), ImportMode: mode,
		PolicyRevision: s.PolicyRevision, BundlesVersion: s.BundlesVersion,
		EffectiveReadersTotal: proto.Int32(int32(len(m.Readers))),
		IncludesAgents:        proto.Bool(false), IncludesGroups: proto.Bool(false), IncludesEveryone: proto.Bool(false),
		IncludesForwardsAliasesBcc: proto.Bool(true), VerifiesDomainOrSending: proto.Bool(false),
	}
	for _, name := range m.Readers {
		kind := inboxKind(name)
		p.EffectiveReaders = append(p.EffectiveReaders, &uplinkv1.InboxImportReader{Principal: name, Kind: kind})
		if kind == uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_GROUP || kind == uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_TEAM {
			p.IncludesGroups = proto.Bool(true)
		}
		if kind == uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_AGENT {
			p.IncludesAgents = proto.Bool(true)
		}
	}
	if s.active() {
		p.ExistingBinding = s.binding
	}
	covered := inboxCovered(p, p.EffectiveReaders, m.Sensitive, s.binding.GetRevision())
	p.ConsentDigest = fmt.Sprintf("%x", sha256.Sum256([]byte(covered)))
	if !inboxPreviewValid(p, p.EffectiveReaders) {
		s.t.Errorf("not a valid preview: %v", p)
	}
	return p, ""
}

// page cuts the page at the offset out of a preview.
func (s *inboxServer) page(caller string, p *uplinkv1.PreviewInboxImportResponse, size, offset int) (names []string, next *inboxToken) {
	end := min(offset+size, len(p.EffectiveReaders))
	for _, r := range p.EffectiveReaders[offset:end] {
		names = append(names, r.Principal)
	}
	if end < len(p.EffectiveReaders) {
		next = &inboxToken{caller, p.ConsentDigest, size, end}
	}
	return names, next
}

func (s *inboxServer) set(step inboxStep, now *timestamppb.Timestamp) string {
	said := s.previews[step.Preview]
	r := &uplinkv1.SetInboxImportRequest{
		MailboxId: said.MailboxId, ImportMode: said.ImportMode,
		ExpectedConnectionRevision: said.ConnectionRevision, ExpectedMailboxRevision: said.MailboxRevision,
		ExpectedAccountFingerprint: said.Source.AccountFingerprint, ExpectedConsentDigest: said.ConsentDigest,
		Confirm: true, AcknowledgesWholeInbox: true,
	}
	if said.ExistingBinding != nil {
		r.ExpectedBindingRevision = proto.Int64(said.ExistingBinding.Revision)
	}
	p, code := s.preview(step.Caller, r.MailboxId, r.ImportMode)
	if code != "" {
		return code
	}
	by := readAccess[*commonv1.ActorRef](s.t, s.callers[step.Caller].Actor)
	binding, _, code := inboxSet(p, uplinkv1.ProviderAdapterKind_PROVIDER_ADAPTER_KIND_IMAP_SMTP.String(), s.binding.GetRevision(), r,
		fmt.Sprintf("imp_%d", s.bindings+1), by, now)
	if code != "" {
		return code
	}
	seen := map[string]bool{}
	if r.ImportMode == uplinkv1.InboxImportMode_INBOX_IMPORT_MODE_NEW_ONLY {
		if s.providerDown {
			return "provider_unavailable"
		}
		for _, m := range s.Mail[s.source.Folder] {
			seen[m] = true
		}
	}
	if !inboxBindingValid(binding) {
		s.t.Errorf("not a valid binding: %v", binding)
	}
	s.binding, s.seen = binding, seen
	s.bindings++
	return ""
}

// fits reports whether what a pull reads from is what the ACTIVE binding is for. If
// not, it ends the binding.
func (s *inboxServer) fits(now *timestamppb.Timestamp) bool {
	if !s.active() {
		return false
	}
	want := s.binding.Source
	if s.source.AccountFingerprint == want.AccountFingerprint && s.source.Protocol == want.Protocol && s.source.Folder == want.Folder {
		return true
	}
	s.binding = inboxRevoke(s.binding, uplinkv1.InboxImportRevocationReason_INBOX_IMPORT_REVOCATION_REASON_ACCOUNT_CHANGED, nil, now)
	return false
}

func (s *inboxServer) change(step inboxStep) {
	if step.Folder != "" {
		s.source.Folder = step.Folder
	}
	if step.Username != "" {
		s.source.Username, s.source.AccountFingerprint = step.Username, step.AccountFingerprint
	}
	for id, readers := range step.NewReaders {
		s.Mailboxes[id].Readers = readers
	}
	for id, sensitive := range step.Sensitive {
		s.Mailboxes[id].Sensitive = sensitive
	}
	maps.Copy(s.Mail, step.Mail)
	if step.DirectoryStale != nil {
		s.directoryStale = *step.DirectoryStale
	}
	if step.ProviderDown != nil {
		s.providerDown = *step.ProviderDown
	}
}

func (s *inboxServer) run(i int, step inboxStep, now *timestamppb.Timestamp) {
	t := s.t
	code := ""
	switch step.Op {
	case "preview":
		mode := uplinkv1.InboxImportMode(uplinkv1.InboxImportMode_value[step.ImportMode])
		p, refused := s.preview(step.Caller, step.MailboxID, mode)
		if code = refused; code == "" {
			names, next := s.page(step.Caller, p, step.PageSize, 0)
			s.previews[step.As], s.tokens[step.As] = p, next
			if !slices.Equal(names, step.Readers) || (next != nil) != step.NextPage {
				t.Errorf("step %d: readers %q, next page %v", i, names, next != nil)
			}
		}
	case "page":
		said, token := s.previews[step.Of], s.tokens[step.Of]
		if token == nil {
			t.Fatalf("step %d: %s has no next page", i, step.Of)
		}
		p, refused := s.preview(step.Caller, said.MailboxId, said.ImportMode)
		if code = refused; code == "" && (token.caller != step.Caller || token.digest != p.ConsentDigest) {
			code = "invalid_request"
		}
		if code == "" {
			names, next := s.page(step.Caller, p, token.pageSize, token.offset)
			if !slices.Equal(names, step.Readers) || (next != nil) != step.NextPage {
				t.Errorf("step %d: readers %q, next page %v", i, names, next != nil)
			}
		}
	case "set":
		if code = s.set(step, now); code == "" && s.binding.Revision != step.Revision {
			t.Errorf("step %d: revision %d", i, s.binding.Revision)
		}
	case "revoke":
		r := &uplinkv1.RevokeInboxImportRequest{ExpectedRevision: step.ExpectedRevision}
		code = s.person(step.Caller)
		if code == "" && s.binding != nil && !slices.Contains(s.callers[step.Caller].Manages, s.binding.MailboxId) {
			code = "permission_denied"
		}
		if code == "" {
			code = inboxRevokeError(s.binding, r)
		}
		if code == "" {
			s.binding = inboxRevoke(s.binding, uplinkv1.InboxImportRevocationReason_INBOX_IMPORT_REVOCATION_REASON_USER_REVOKED,
				readAccess[*commonv1.ActorRef](t, s.callers[step.Caller].Actor), now)
			if s.binding.Revision != step.Revision {
				t.Errorf("step %d: revision %d", i, s.binding.Revision)
			}
		}
	case "get":
		c := s.callers[step.Caller]
		if !c.Provider {
			code = "permission_denied"
			break
		}
		if (s.binding != nil) != (step.Revision != 0) {
			t.Fatalf("step %d: binding %v", i, s.binding)
		}
		if s.binding == nil {
			break
		}
		name := ""
		if slices.Contains(c.Manages, s.binding.MailboxId) || slices.Contains(c.Reads, s.binding.MailboxId) {
			name = s.Mailboxes[s.binding.MailboxId].Name
		}
		reason := ""
		if s.binding.RevocationReason != 0 {
			reason = s.binding.RevocationReason.String()
		}
		if s.binding.Revision != step.Revision || s.binding.State.String() != step.State || reason != step.Reason ||
			step.MailboxName != nil && *step.MailboxName != name {
			t.Errorf("step %d: name %q, binding %v", i, name, s.binding)
		}
		if !inboxBindingValid(s.binding) {
			t.Errorf("step %d: not a valid binding", i)
		}
	case "change":
		s.change(step)
	case "arrive":
		s.Mail[step.Folder] = append(slices.Clone(s.Mail[step.Folder]), step.Messages...)
	case "fetch":
		f := &inboxFetch{}
		if s.fits(now) {
			f.bindingID, f.source = s.binding.Id, proto.CloneOf(s.source)
			for _, m := range s.Mail[s.source.Folder] {
				if !s.seen[m] {
					f.messages = append(f.messages, m)
				}
			}
		}
		s.fetches[step.As] = f
	case "store":
		f, stored := s.fetches[step.Fetch], []string{}
		if s.fits(now) && f.bindingID == s.binding.Id && proto.Equal(f.source, s.source) {
			for _, m := range f.messages {
				if !s.seen[m] {
					s.seen[m] = true
					stored = append(stored, m)
				}
			}
		}
		if !slices.Equal(stored, step.Imported) {
			t.Errorf("step %d: imported %q, want %q", i, stored, step.Imported)
		}
	default:
		t.Fatalf("step %d: unknown op %q", i, step.Op)
	}
	if code != step.Error {
		t.Fatalf("step %d (%s): error %q, want %q", i, step.Op, code, step.Error)
	}
}

func TestInboxImportRuns(t *testing.T) {
	v := loadInboxImportVectors(t).Runs
	for _, c := range v.Cases {
		t.Run(c.ID, func(t *testing.T) {
			s := &inboxServer{
				t: t, callers: v.Callers, previews: map[string]*uplinkv1.PreviewInboxImportResponse{},
				tokens: map[string]*inboxToken{}, fetches: map[string]*inboxFetch{},
			}
			if err := json.Unmarshal(v.State, s); err != nil {
				t.Fatal(err)
			}
			s.source = readAccess[*uplinkv1.InboxImportSource](t, s.RawSource)
			for i, step := range c.Steps {
				s.run(i, step, &timestamppb.Timestamp{Seconds: int64(1000 + i)})
			}
		})
	}
}

func inboxDeliveryValid(d *uplinkv1.Delivery) bool {
	i := d.InboxImport
	switch d.Direction {
	case uplinkv1.MailDirection_MAIL_DIRECTION_INBOUND:
		if len(d.Bcc) > 0 || d.SubmissionId != "" {
			return false
		}
		if d.InboundProvenance == uplinkv1.InboundDeliveryProvenance_INBOUND_DELIVERY_PROVENANCE_INBOX_IMPORT {
			return i != nil && i.BindingId != "" && i.ConnectionId != "" && uplinkEnumsValid(i.ProtoReflect())
		}
		return i == nil
	case uplinkv1.MailDirection_MAIL_DIRECTION_OUTBOUND:
		return i == nil && d.InboundProvenance == 0
	}
	return false
}

func TestInboxImportDeliveries(t *testing.T) {
	for _, v := range loadInboxImportVectors(t).Deliveries {
		d := readAccess[*uplinkv1.Delivery](t, v.Body)
		valid := inboxDeliveryValid(d)
		verified := valid && d.InboundProvenance == uplinkv1.InboundDeliveryProvenance_INBOUND_DELIVERY_PROVENANCE_ENVELOPE_VERIFIED
		if valid != v.Valid || verified != v.EnvelopeVerified {
			t.Errorf("%s: valid %v, envelope verified %v", v.ID, valid, verified)
		}
	}
}
