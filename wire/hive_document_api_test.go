package wire_test

import (
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	"github.com/Work-Fort/Proto/wire"
)

// hiveDocumentSamples are bodies of Hive's document, memory, role and base
// prompt endpoints.
func hiveDocumentSamples() map[string]proto.Message {
	source, err := structpb.NewValue(map[string]any{"document_id": "doc_2", "level": "agent", "owner_id": "agt_1"})
	if err != nil {
		panic(err)
	}
	return map[string]proto.Message{
		"hive/v1/document_record.json": &hivev1.DocumentRecord{
			Id: "doc_1", Kind: "team_memory", Title: "Bounded execution", Content: "Never poll in a loop.",
			TeamId: "tm_1", AuthorId: "sample-lead", UpdatedBy: "sample-dev", Load: "always", GivenBy: "alice",
			PromotedFrom: []*hivev1.MemorySource{{DocumentId: "doc_2", Level: "agent", OwnerId: "agt_1"}},
			CreatedAt:    timestamppb.New(firedAt), UpdatedAt: timestamppb.New(firedAt),
		},
		"hive/v1/write_document_request.json": &hivev1.WriteDocumentRequest{
			Title: "Draft", Content: proto.String(""), Load: "reference",
		},
		"hive/v1/list_document_revisions_response.json": &hivev1.ListDocumentRevisionsResponse{
			Revisions: []*hivev1.DocumentRevisionSummary{
				{DocumentId: "doc_1", Number: 3, Kind: "org_memory", Title: "Rules", Load: "always", Action: "update", Actor: "alice", CreatedAt: timestamppb.New(firedAt)},
				{DocumentId: "doc_1", Number: 2, Kind: "org_memory", Load: "always", Action: "create", Actor: "system", CreatedAt: timestamppb.New(firedAt), Purged: true, PurgedAt: timestamppb.New(firedAt), PurgedBy: "alice"},
			},
			NextBefore: 2,
		},
		"hive/v1/list_document_attachments_response.json": &hivev1.ListDocumentAttachmentsResponse{
			Attachments: []*hivev1.DocumentAttachment{
				{Id: "att_1", DocumentId: "doc_1", Filename: "diagram.png", ContentType: "image/png", SizeBytes: 5, Sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824", CreatedBy: "sample-dev", CreatedAt: timestamppb.New(firedAt)},
				{Id: "att_2", DocumentId: "doc_1", Filename: "empty.txt", ContentType: "text/plain", Sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", CreatedAt: timestamppb.New(firedAt)},
			},
		},
		"hive/v1/memory_counts.json": &hivev1.MemoryCounts{Levels: []*hivev1.MemoryLevelCount{
			{Level: "org", Access: "all", Always: 2, Reference: 1},
			{Level: "team", Access: "some", Always: 1, Owners: []*hivev1.MemoryOwnerCount{{Id: "tm_1", Always: 1}}},
			{Level: "project", Access: "none"},
		}},
		"hive/v1/set_memory_marks_request.json": &hivev1.SetMemoryMarksRequest{
			GivenBy: proto.String(""), PromotedFrom: &structpb.ListValue{Values: []*structpb.Value{source}},
		},
		"hive/v1/update_base_prompt_request.json": &hivev1.UpdateBasePromptRequest{
			ModelPattern: proto.String("sample-*|other-*"), Priority: proto.Int32(0), Enabled: proto.Bool(false), TeamId: proto.String(""),
		},
	}
}

// Every body as Hive's hand-written structs write it today. Unknown keys fail,
// so a misspelled field cannot pass.
func TestHiveDocumentBodies(t *testing.T) {
	const at = `"2026-12-24T04:00:00Z"`
	for _, c := range []struct {
		name, today string
		msg         proto.Message
		want        string
	}{
		{"document", `{"ID":"doc_1","Kind":"project_memory","Title":"T","Content":"C","RoleID":"","AgentID":"","ProjectID":"prj_1","AuthorID":"a","UpdatedBy":"b","Load":"scaffold","GivenBy":"alice","PromotedFrom":[{"document_id":"doc_2","level":"team","owner_id":"tm_1"}],"CreatedAt":` + at + `,"UpdatedAt":` + at + `,"Revision":7}`,
			&hivev1.DocumentRecord{},
			`{"id":"doc_1","kind":"project_memory","title":"T","content":"C","project_id":"prj_1","author_id":"a","updated_by":"b","load":"scaffold","given_by":"alice","promoted_from":[{"document_id":"doc_2","level":"team","owner_id":"tm_1"}],"created_at":` + at + `,"updated_at":` + at + `,"revision":7}`},
		{"document search", `{"items":[{"id":"doc_1","kind":"memory_doc","title":"T","subtitle":"Team: flow","status":"team","tone":"neutral","url":"/hive/documents/doc_1","updated_at":` + at + `}]}`,
			&hivev1.SearchDocumentsResponse{},
			`{"items":[{"id":"doc_1","kind":"memory_doc","title":"T","url":"/hive/documents/doc_1","status":"team","subtitle":"Team: flow","tone":"neutral","updated_at":` + at + `}]}`},
		{"revision", `{"DocumentID":"doc_1","Number":2,"Kind":"role","OwnerID":"rl_1","Title":"T","Load":"always","Action":"restore","Actor":"a","CreatedAt":` + at + `,"Purged":true,"PurgedAt":` + at + `,"PurgedBy":"b","Content":"C"}`,
			&hivev1.DocumentRevision{},
			`{"document_id":"doc_1","number":2,"kind":"role","owner_id":"rl_1","title":"T","load":"always","action":"restore","actor":"a","created_at":` + at + `,"purged":true,"purged_at":` + at + `,"purged_by":"b","content":"C"}`},
		{"deleted documents", `{"Documents":[{"DocumentID":"doc_1","Kind":"memory","OwnerID":"agt_1","OwnerExists":true,"Title":"T","Load":"always","Number":4,"DeletedAt":` + at + `,"DeletedBy":"a","Purged":true}],"NextCursor":50}`,
			&hivev1.ListDeletedDocumentsResponse{},
			`{"documents":[{"document_id":"doc_1","kind":"memory","owner_id":"agt_1","owner_exists":true,"title":"T","load":"always","number":4,"deleted_at":` + at + `,"deleted_by":"a","purged":true}],"next_cursor":50}`},
		{"loaded documents", `{"AgentID":"agt_1","At":` + at + `,"RecordedAt":` + at + `,"Documents":[{"DocumentID":"doc_1","Number":1,"Kind":"role","Title":"T","HasContent":true}],"Hidden":2}`,
			&hivev1.AgentLoadedDocuments{},
			`{"agent_id":"agt_1","at":` + at + `,"recorded_at":` + at + `,"documents":[{"document_id":"doc_1","number":1,"kind":"role","title":"T","has_content":true}],"hidden":2}`},
		{"attachment, size as a number", `{"id":"att_1","document_id":"doc_1","filename":"a.txt","content_type":"text/plain","size_bytes":5,"sha256":"ab","created_by":"","created_at":` + at + `}`,
			&hivev1.DocumentAttachment{},
			`{"id":"att_1","document_id":"doc_1","filename":"a.txt","content_type":"text/plain","size_bytes":"5","sha256":"ab","created_at":` + at + `}`},
		{"no attachments", `{"attachments":[]}`, &hivev1.ListDocumentAttachmentsResponse{}, `{}`},
		{"purge", `{"target":{"agent":"agt_1"},"keep_last":1,"reason":"R","dry_run":true}`,
			&hivev1.PurgeDocumentRevisionsRequest{}, `{"target":{"agent":"agt_1"},"keep_last":1,"reason":"R","dry_run":true}`},
		{"purge, keep_last 0 stays visible", `{"target":{"org":true},"keep_last":0}`,
			&hivev1.PurgeDocumentRevisionsRequest{}, `{"target":{"org":true},"keep_last":0}`},
		{"purge answer", `{"Documents":1,"Revisions":3,"DryRun":true}`,
			&hivev1.PurgeDocumentRevisionsResponse{}, `{"documents":1,"revisions":3,"dry_run":true}`},
		{"memory search result", `{"id":"doc_1","title":"T","level":"org","owner_id":"","load":"reference","snippet":"a **b**","updated_at":` + at + `}`,
			&hivev1.MemorySearchResult{}, `{"id":"doc_1","title":"T","level":"org","load":"reference","snippet":"a **b**","updated_at":` + at + `}`},
		{"memory review", `{"level":"team","owner_id":"tm_1","owner_name":"flow","documents":[{"id":"doc_1","title":"T","level":"agent","owner_id":"agt_1","owner_name":"dev","load":"always","given_by":"alice","promoted_from":[{"document_id":"doc_2","level":"agent","owner_id":"agt_2"}],"author_id":"a","updated_by":"b","updated_at":` + at + `,"content":"C"}],"unreadable":3}`,
			&hivev1.MemoryReview{},
			`{"level":"team","owner_id":"tm_1","owner_name":"flow","documents":[{"id":"doc_1","title":"T","level":"agent","owner_id":"agt_1","owner_name":"dev","load":"always","given_by":"alice","promoted_from":[{"document_id":"doc_2","level":"agent","owner_id":"agt_2"}],"author_id":"a","updated_by":"b","updated_at":` + at + `,"content":"C"}],"unreadable":3}`},
		{"marks, nothing", `{}`, &hivev1.SetMemoryMarksRequest{}, `{}`},
		{"marks, cleared", `{"given_by":"","promoted_from":[]}`, &hivev1.SetMemoryMarksRequest{}, `{"given_by":"","promoted_from":[]}`},
		{"role create", `{"name":"dev","parent_id":"rl_1","owner_team_id":"tm_1","lock":"locked"}`,
			&hivev1.CreateRoleRequest{}, `{"name":"dev","parent_id":"rl_1","owner_team_id":"tm_1","lock":"locked"}`},
		{"role update, to a root role", `{"name":"dev","parent_id":""}`, &hivev1.UpdateRoleRequest{}, `{"name":"dev","parent_id":""}`},
		{"role owner, removed", `{"owner_team_id":""}`, &hivev1.SetRoleOwnerRequest{}, `{"owner_team_id":""}`},
		{"role lock", `{"lock":"inherit"}`, &hivev1.SetRoleLockRequest{}, `{"lock":"inherit"}`},
		{"base prompt", `{"id":"bp_1","name":"N","provider_pattern":"a|b","runtime_pattern":"","model_pattern":"m*","priority":10,"enabled":true,"content":"C","team_id":"tm_1","created_at":` + at + `,"updated_at":` + at + `,"revision":3,"updated_by":"alice"}`,
			&hivev1.BasePrompt{},
			`{"id":"bp_1","name":"N","provider_pattern":"a|b","model_pattern":"m*","priority":10,"enabled":true,"content":"C","team_id":"tm_1","created_at":` + at + `,"updated_at":` + at + `,"revision":3,"updated_by":"alice"}`},
		{"base prompt create, first and off", `{"name":"N","priority":0,"enabled":false,"content":"C"}`,
			&hivev1.CreateBasePromptRequest{}, `{"name":"N","priority":0,"enabled":false,"content":"C"}`},
		{"base prompt update, nothing", `{}`, &hivev1.UpdateBasePromptRequest{}, `{}`},
	} {
		t.Run(c.name, func(t *testing.T) {
			if err := protojson.Unmarshal([]byte(c.today), c.msg.ProtoReflect().New().Interface()); err != nil {
				t.Fatalf("a key without a field: %v", err)
			}
			decodeReencode(t, c.today, c.msg, c.want)
		})
	}
}

func TestHiveSampleRoundTrip(t *testing.T) {
	for name, want := range hiveDocumentSamples() {
		raw, err := wire.Marshal(want)
		if err != nil {
			t.Fatal(err)
		}
		got := want.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, got); err != nil || !proto.Equal(got, want) {
			t.Errorf("%s: err %v, got %v", name, err, got)
		}
	}
}

// The revisions in answers, and base_revision in requests, where unset (no
// condition) must stay different from an explicit 0.
func TestHiveConditionalWriteFields(t *testing.T) {
	for _, c := range []struct {
		name string
		msg  proto.Message
		want string
	}{
		{"document", &hivev1.DocumentRecord{Id: "doc_1", Revision: 7}, `{"id":"doc_1","revision":7}`},
		{"document of an older Hive", &hivev1.DocumentRecord{Id: "doc_1"}, `{"id":"doc_1"}`},
		{"base prompt", &hivev1.BasePrompt{Id: "bp_1", Revision: 1, UpdatedBy: "alice"}, `{"id":"bp_1","revision":1,"updated_by":"alice"}`},
		{"document write, unset", &hivev1.WriteDocumentRequest{Title: "T"}, `{"title":"T"}`},
		{"document write, 0", &hivev1.WriteDocumentRequest{Title: "T", BaseRevision: proto.Int32(0)}, `{"title":"T","base_revision":0}`},
		{"document write, 7", &hivev1.WriteDocumentRequest{Title: "T", BaseRevision: proto.Int32(7)}, `{"title":"T","base_revision":7}`},
		{"base prompt update, unset", &hivev1.UpdateBasePromptRequest{}, `{}`},
		{"base prompt update, 0", &hivev1.UpdateBasePromptRequest{BaseRevision: proto.Int32(0)}, `{"base_revision":0}`},
		{"base prompt update, 3", &hivev1.UpdateBasePromptRequest{BaseRevision: proto.Int32(3)}, `{"base_revision":3}`},
	} {
		t.Run(c.name, func(t *testing.T) {
			decodeReencode(t, c.want, c.msg.ProtoReflect().New().Interface(), c.want)

			raw, err := wire.Marshal(c.msg)
			if err != nil {
				t.Fatal(err)
			}
			fromJSON := c.msg.ProtoReflect().New().Interface()
			if err := wire.Unmarshal(raw, fromJSON); err != nil || !proto.Equal(fromJSON, c.msg) {
				t.Errorf("JSON: err %v, got %v, want %v", err, fromJSON, c.msg)
			}

			bin, err := proto.Marshal(c.msg)
			if err != nil {
				t.Fatal(err)
			}
			fromBinary := c.msg.ProtoReflect().New().Interface()
			if err := proto.Unmarshal(bin, fromBinary); err != nil || !proto.Equal(fromBinary, c.msg) {
				t.Errorf("binary: err %v, got %v, want %v", err, fromBinary, c.msg)
			}
		})
	}
}
