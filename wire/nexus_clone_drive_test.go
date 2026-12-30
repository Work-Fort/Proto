package wire_test

import (
	"encoding/json"
	"net/http"
	"os"
	"testing"

	"google.golang.org/protobuf/proto"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type cloneDriveVectors struct {
	Requests []struct {
		ID            string          `json:"id"`
		AllowFullCopy bool            `json:"allow_full_copy"`
		Body          json.RawMessage `json:"body"`
		Written       json.RawMessage `json:"written"`
	} `json:"requests"`
	Behaviors []struct {
		ID                  string `json:"id"`
		Request             string `json:"request"`
		SourceGrouped       bool   `json:"source_grouped"`
		Result              string `json:"result"`
		Status              int    `json:"status"`
		ResultIfNotAdmitted string `json:"result_if_not_admitted"`
	} `json:"behaviors"`
}

func loadCloneDriveVectors(t *testing.T) cloneDriveVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/nexus_clone_drive.json")
	if err != nil {
		t.Fatal(err)
	}
	var v cloneDriveVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Requests) == 0 || len(v.Behaviors) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

func TestCloneDriveAllowFullCopy(t *testing.T) {
	for _, v := range loadCloneDriveVectors(t).Requests {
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

// cloneDriveResult is what Nexus does with a valid request, as vm_api.proto
// documents it. The status is 0 where the contract doesn't fix one.
func cloneDriveResult(req *nexusv1.CloneDriveRequest, sourceGrouped, admitted bool) (result string, status int) {
	switch {
	case !sourceGrouped:
		return "copy_on_write", 0
	case !req.GetAllowFullCopy():
		return "refused", http.StatusConflict
	case !admitted:
		return "refused", 0
	}
	return "full_copy", 0
}

func TestCloneDriveBehavior(t *testing.T) {
	vectors := loadCloneDriveVectors(t)
	bodies := map[string]json.RawMessage{}
	for _, r := range vectors.Requests {
		bodies[r.ID] = r.Body
	}
	type input struct {
		request string
		grouped bool
	}
	covered := map[input]bool{}
	for _, v := range vectors.Behaviors {
		covered[input{v.Request, v.SourceGrouped}] = true
		t.Run(v.ID, func(t *testing.T) {
			body, ok := bodies[v.Request]
			if !ok {
				t.Fatalf("no request %q", v.Request)
			}
			req := &nexusv1.CloneDriveRequest{}
			if err := wire.Unmarshal(body, req); err != nil {
				t.Fatal(err)
			}
			if got, status := cloneDriveResult(req, v.SourceGrouped, true); got != v.Result || status != v.Status {
				t.Errorf("admitted: got %s %d, want %s %d", got, status, v.Result, v.Status)
			}
			want := v.ResultIfNotAdmitted
			if want == "" {
				want = v.Result
			}
			if got, status := cloneDriveResult(req, v.SourceGrouped, false); got != want || status != v.Status {
				t.Errorf("not admitted: got %s %d, want %s %d", got, status, want, v.Status)
			}
		})
	}
	for _, request := range []string{"omitted", "explicit-false", "allowed"} {
		for _, grouped := range []bool{false, true} {
			if !covered[input{request, grouped}] {
				t.Errorf("no vector for request %s with source_grouped %v", request, grouped)
			}
		}
	}
}
