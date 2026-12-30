package wire_test

import (
	"encoding/json"
	"fmt"
	"os"
	"regexp"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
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
	ok, confirmed := uplinkEnumsValid(m.ProtoReflect()), true
	switch r := m.(type) {
	case *uplinkv1.PreviewInboxImportRequest:
		ok = ok && r.MailboxId != "" && r.ReadersPageSize >= 0
	case *uplinkv1.SetInboxImportRequest:
		ok = ok && r.MailboxId != "" && r.ExpectedConnectionRevision > 0 && r.ExpectedMailboxRevision > 0 &&
			(r.ExpectedBindingRevision == nil || *r.ExpectedBindingRevision > 0) &&
			inboxHash.MatchString(r.ExpectedAccountFingerprint) && inboxHash.MatchString(r.ExpectedConsentDigest)
		confirmed = r.Confirm && r.AcknowledgesWholeInbox
	case *uplinkv1.RevokeInboxImportRequest:
		ok = ok && r.ExpectedRevision > 0
	default:
		ok = false
	}
	switch {
	case !ok:
		return "invalid_request"
	case !confirmed:
		return "confirmation_required"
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
	var agents, groups, everyone bool
	for i, r := range readers {
		if r.Kind == 0 || r.Kind != inboxKind(r.Principal) || i > 0 && readers[i-1].Principal >= r.Principal {
			return false
		}
		switch r.Kind {
		case uplinkv1.InboxImportReaderKind_INBOX_IMPORT_READER_KIND_AGENT:
			agents = true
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
		is(p.IncludesAgents, agents) && is(p.IncludesGroups, groups) && is(p.IncludesEveryone, everyone) &&
		(!agents || p.MailboxClass == uplinkv1.MailboxClass_MAILBOX_CLASS_AGENT) &&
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
// a preview says now, and last the revision of the connection's last binding.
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
	case r.ExpectedConnectionRevision != p.ConnectionRevision, r.ExpectedMailboxRevision != p.MailboxRevision,
		(current == nil) != (r.ExpectedBindingRevision == nil),
		current != nil && current.Revision != *r.ExpectedBindingRevision:
		return nil, nil, "revision_conflict"
	case r.ExpectedAccountFingerprint != p.Source.AccountFingerprint, r.ExpectedConsentDigest != p.ConsentDigest:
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

func TestInboxImportRevokes(t *testing.T) {
	for _, v := range loadInboxImportVectors(t).Revokes {
		t.Run(v.ID, func(t *testing.T) {
			var before *uplinkv1.InboxImportBinding
			if v.Before != nil {
				before = readAccess[*uplinkv1.InboxImportBinding](t, v.Before)
			}
			r := readAccess[*uplinkv1.RevokeInboxImportRequest](t, v.Request)
			code := inboxRequestError(r)
			switch {
			case code != "":
			case before == nil:
				code = "not_found"
			case r.ExpectedRevision != before.Revision:
				code = "revision_conflict"
			case before.State != uplinkv1.InboxImportState_INBOX_IMPORT_STATE_ACTIVE:
				code = "state_conflict"
			}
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
