package wire_test

import (
	"encoding/json"
	"os"
	"testing"

	"google.golang.org/protobuf/proto"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

func TestCloneDriveAllowFullCopy(t *testing.T) {
	raw, err := os.ReadFile("../contract-tests/nexus_clone_drive.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Requests []struct {
			ID            string          `json:"id"`
			AllowFullCopy bool            `json:"allow_full_copy"`
			Body          json.RawMessage `json:"body"`
			Written       json.RawMessage `json:"written"`
		} `json:"requests"`
	}
	if err := json.Unmarshal(raw, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Requests) == 0 {
		t.Fatal("no vectors")
	}
	for _, v := range vectors.Requests {
		t.Run(v.ID, func(t *testing.T) {
			written := v.Written
			if written == nil {
				written = v.Body
			}
			want := decodeStrict(t, "workfort.nexus.v1.CloneDriveRequest", written)
			checkBinary(t, want)
			req := &nexusv1.CloneDriveRequest{}
			if err := wire.Unmarshal(v.Body, req); err != nil {
				t.Fatal(err)
			}
			if !proto.Equal(req, want) {
				t.Errorf("got %v, want %v", req, want)
			}
			if got := req.GetAllowFullCopy(); got != v.AllowFullCopy {
				t.Errorf("allow_full_copy is %v, want %v", got, v.AllowFullCopy)
			}
		})
	}
}
