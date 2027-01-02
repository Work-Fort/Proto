package wire_test

import (
	"encoding/json"
	"os"
	"regexp"
	"strconv"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/descriptorpb"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	"github.com/Work-Fort/Proto/wire"
)

type hiveAttachmentUploadCall struct {
	Route    string
	Request  json.RawMessage
	Response json.RawMessage
}

type hiveAttachmentUploadVectors struct {
	Uploads []struct {
		ID             string
		Init           hiveAttachmentUploadCall
		SHA256Verified bool `json:"sha256_verified"`
		Commits        []hiveAttachmentUploadCall
	}
}

func TestHiveAttachmentUploads(t *testing.T) {
	raw, err := os.ReadFile("../contract-tests/hive_attachment_uploads.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors hiveAttachmentUploadVectors
	if err := json.Unmarshal(raw, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Uploads) == 0 {
		t.Fatal("no vectors")
	}

	const initRoute = "POST /v1/documents/doc_1/attachments/uploads"
	sha256RE := regexp.MustCompile(`^[0-9a-f]{64}$`)
	for _, v := range vectors.Uploads {
		t.Run(v.ID, func(t *testing.T) {
			if v.Init.Route != initRoute {
				t.Errorf("init route is %s", v.Init.Route)
			}
			req := decodeStrict(t, "workfort.hive.v1.InitDocumentAttachmentUploadRequest", v.Init.Request).(*hivev1.InitDocumentAttachmentUploadRequest)
			checkBinary(t, req)
			if req.GetSha256() != "" && !sha256RE.MatchString(req.GetSha256()) {
				t.Errorf("sha256 is %q", req.GetSha256())
			}

			res := decodeStrict(t, "workfort.hive.v1.InitDocumentAttachmentUploadResponse", v.Init.Response).(*hivev1.InitDocumentAttachmentUploadResponse)
			checkBinary(t, res)
			if !strings.HasPrefix(res.GetUploadId(), "upl_") || !strings.HasPrefix(res.GetUploadUrl(), "https://") || res.GetMethod() != "PUT" || res.ExpiresAt == nil {
				t.Errorf("init answers %v", res)
			}
			if got, want := res.GetHeaders()["Content-Length"], strconv.FormatInt(req.GetSizeBytes(), 10); got != want {
				t.Errorf("Content-Length is %q, want %q", got, want)
			}

			if len(v.Commits) == 0 {
				t.Fatal("no commit")
			}
			wantSHA256 := ""
			if v.SHA256Verified {
				wantSHA256 = req.GetSha256()
			}
			var first *hivev1.DocumentAttachment
			for _, c := range v.Commits {
				if want := initRoute + "/" + res.GetUploadId() + "/commit"; c.Route != want {
					t.Errorf("commit route is %s, want %s", c.Route, want)
				}
				checkBinary(t, decodeStrict(t, "workfort.hive.v1.CommitDocumentAttachmentUploadRequest", c.Request))
				att := decodeStrict(t, "workfort.hive.v1.DocumentAttachment", c.Response).(*hivev1.DocumentAttachment)
				checkBinary(t, att)
				if att.GetSizeBytes() != req.GetSizeBytes() || att.GetFilename() != req.GetFilename() {
					t.Errorf("commit answers %v", att)
				}
				if att.GetSha256() != wantSHA256 {
					t.Errorf("sha256 of the attachment is %q, want %q", att.GetSha256(), wantSHA256)
				}
				if first == nil {
					first = att
				} else if !proto.Equal(first, att) {
					t.Errorf("the same commit gives another attachment:\n got %v\nwant %v", att, first)
				}
			}
		})
	}
}

func TestHiveAttachmentUploadSizeAsNumber(t *testing.T) {
	var req hivev1.InitDocumentAttachmentUploadRequest
	if err := wire.Unmarshal([]byte(`{"filename":"a.txt","size_bytes":5368709120}`), &req); err != nil {
		t.Fatal(err)
	}
	if req.GetSizeBytes() != 5368709120 {
		t.Errorf("size_bytes is %d", req.GetSizeBytes())
	}
}

func TestHiveAttachmentUploadURLIsRedacted(t *testing.T) {
	for _, m := range []proto.Message{
		&hivev1.InitDocumentAttachmentUploadRequest{},
		&hivev1.InitDocumentAttachmentUploadResponse{},
	} {
		fields := m.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			fd := fields.Get(i)
			if got := fd.Options().(*descriptorpb.FieldOptions).GetDebugRedact(); got != (fd.Name() == "upload_url") {
				t.Errorf("%s: debug_redact is %t", fd.FullName(), got)
			}
		}
	}
}
