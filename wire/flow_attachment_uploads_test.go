package wire_test

import (
	"encoding/json"
	"net/url"
	"os"
	"regexp"
	"strconv"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/descriptorpb"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

type attachmentUploadCall struct {
	Route    string
	Request  json.RawMessage
	Response json.RawMessage
}

type attachmentUploadVectors struct {
	Uploads []struct {
		ID      string
		Init    attachmentUploadCall
		Commits []attachmentUploadCall
	}
	ResolvedURLs []struct {
		ID       string
		BaseURL  string `json:"base_url"`
		URL      string
		Resolved string
	} `json:"resolved_urls"`
}

func loadAttachmentUploadVectors(t *testing.T) attachmentUploadVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/flow_attachment_uploads.json")
	if err != nil {
		t.Fatal(err)
	}
	var v attachmentUploadVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Uploads) == 0 || len(v.ResolvedURLs) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

func TestFlowAttachmentUploads(t *testing.T) {
	sha256RE := regexp.MustCompile(`^[0-9a-f]{64}$`)
	for _, v := range loadAttachmentUploadVectors(t).Uploads {
		t.Run(v.ID, func(t *testing.T) {
			req := decodeStrict(t, "workfort.flow.v1.InitWorkItemAttachmentUploadRequest", v.Init.Request).(*flowv1.InitWorkItemAttachmentUploadRequest)
			checkBinary(t, req)
			if req.GetSha256() != "" && !sha256RE.MatchString(req.GetSha256()) {
				t.Errorf("sha256 is %q", req.GetSha256())
			}

			res := decodeStrict(t, "workfort.flow.v1.InitWorkItemAttachmentUploadResponse", v.Init.Response).(*flowv1.InitWorkItemAttachmentUploadResponse)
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
			var first *flowv1.WorkItemAttachment
			for _, c := range v.Commits {
				if !strings.HasSuffix(c.Route, "/uploads/"+res.GetUploadId()+"/commit") {
					t.Errorf("%s doesn't commit %s", c.Route, res.GetUploadId())
				}
				checkBinary(t, decodeStrict(t, "workfort.flow.v1.CommitWorkItemAttachmentUploadRequest", c.Request))
				att := decodeStrict(t, "workfort.flow.v1.WorkItemAttachment", c.Response).(*flowv1.WorkItemAttachment)
				checkBinary(t, att)
				if att.GetSizeBytes() != req.GetSizeBytes() || att.GetFilename() != req.GetFilename() {
					t.Errorf("commit answers %v", att)
				}
				att.Url, att.DownloadUrl, att.UrlExpiresAt = "", "", nil
				if first == nil {
					first = att
				} else if !proto.Equal(first, att) {
					t.Errorf("the same commit gives another attachment:\n got %v\nwant %v", att, first)
				}
			}
		})
	}
}

func TestFlowAttachmentUploadSizeAsNumber(t *testing.T) {
	var req flowv1.InitWorkItemAttachmentUploadRequest
	if err := wire.Unmarshal([]byte(`{"filename":"a.txt","size_bytes":5368709120}`), &req); err != nil {
		t.Fatal(err)
	}
	if req.GetSizeBytes() != 5368709120 {
		t.Errorf("size_bytes is %d", req.GetSizeBytes())
	}
}

func TestFlowAttachmentURLForms(t *testing.T) {
	for _, v := range loadAttachmentUploadVectors(t).ResolvedURLs {
		t.Run(v.ID, func(t *testing.T) {
			base, err := url.Parse(v.BaseURL)
			if err != nil {
				t.Fatal(err)
			}
			got, err := base.Parse(v.URL)
			if err != nil || got.String() != v.Resolved {
				t.Errorf("resolves to %v (%v), want %s", got, err, v.Resolved)
			}
		})
	}
}

func TestFlowAttachmentSignedURLsAreRedacted(t *testing.T) {
	secret := map[string]bool{"upload_url": true, "url": true, "download_url": true}
	for _, m := range []proto.Message{
		&flowv1.InitWorkItemAttachmentUploadRequest{},
		&flowv1.InitWorkItemAttachmentUploadResponse{},
		&flowv1.WorkItemAttachment{},
		&flowv1.WorkItemAttachmentUrl{},
	} {
		fields := m.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			fd := fields.Get(i)
			if got := fd.Options().(*descriptorpb.FieldOptions).GetDebugRedact(); got != secret[string(fd.Name())] {
				t.Errorf("%s: debug_redact is %t", fd.FullName(), got)
			}
		}
	}
}
