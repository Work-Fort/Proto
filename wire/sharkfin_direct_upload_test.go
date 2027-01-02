package wire_test

import (
	"encoding/json"
	"os"
	"testing"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
)

func TestSharkfinDirectUpload(t *testing.T) {
	raw, err := os.ReadFile("../contract-tests/sharkfin_direct_upload.json")
	if err != nil {
		t.Fatal(err)
	}
	var v struct {
		Messages []struct {
			ID      string          `json:"id"`
			Message string          `json:"message"`
			Body    json.RawMessage `json:"body"`
		} `json:"messages"`
	}
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 {
		t.Fatal("no vectors")
	}
	for _, c := range v.Messages {
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, "workfort.sharkfin.v1."+c.Message, c.Body)
			checkBinaryRoundTrip(t, m)
			checkSameJSON(t, m, c.Body)
		})
	}

	checkFieldNames(t, &sharkfinv1.InitDirectUploadRequest{},
		"filename", "declared_content_type", "size_bytes", "sha256", "width", "height", "duration_ms")
	checkFieldNames(t, &sharkfinv1.InitDirectUploadResponse{},
		"upload_id", "upload_url", "method", "headers", "expires_at")
	checkFieldNames(t, &sharkfinv1.CommitDirectUploadRequest{}, "width", "height", "duration_ms")
}
