package wire_test

import (
	"encoding/json"
	"net/http"
	"os"
	"reflect"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type setVMOwnerVectors struct {
	Requests []struct {
		ID           string          `json:"id"`
		CurrentOwner string          `json:"current_owner"`
		State        string          `json:"state"`
		Status       int             `json:"status"`
		Body         json.RawMessage `json:"body"`
		Written      json.RawMessage `json:"written"`
	} `json:"requests"`
	Transfers []struct {
		ID      string          `json:"id"`
		Before  json.RawMessage `json:"before"`
		Request json.RawMessage `json:"request"`
		After   json.RawMessage `json:"after"`
	} `json:"transfers"`
}

func loadSetVMOwnerVectors(t *testing.T) setVMOwnerVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/nexus_set_vm_owner.json")
	if err != nil {
		t.Fatal(err)
	}
	var v setVMOwnerVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Requests) == 0 || len(v.Transfers) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// setVMOwnerStatus is the answer to an operator's request, as vm_api.proto
// documents it, when quota and attachments are in order.
func setVMOwnerStatus(req *nexusv1.SetVmOwnerRequest, currentOwner, state string) int {
	owner := req.GetOwner()
	switch {
	case req.ExpectedOwner == nil, owner == "", owner == "*", strings.HasPrefix(owner, "group:"):
		return http.StatusBadRequest
	case req.GetExpectedOwner() != currentOwner, state != "stopped":
		return http.StatusConflict
	}
	return http.StatusOK
}

func TestSetVMOwnerRequests(t *testing.T) {
	for _, v := range loadSetVMOwnerVectors(t).Requests {
		t.Run(v.ID, func(t *testing.T) {
			written := v.Written
			if written == nil {
				written = v.Body
			}
			want := decodeStrict(t, "workfort.nexus.v1.SetVmOwnerRequest", written)
			checkBinary(t, want)
			req := &nexusv1.SetVmOwnerRequest{}
			if err := wire.Unmarshal(v.Body, req); err != nil {
				t.Fatal(err)
			}
			if !proto.Equal(req, want) {
				t.Errorf("got %v, want %v", req, want)
			}
			if got := setVMOwnerStatus(req, v.CurrentOwner, v.State); got != v.Status {
				t.Errorf("status %d, want %d", got, v.Status)
			}
		})
	}
}

// TestSetVMOwnerKeepsEmptyExpectedOwner checks what a writer sends for a VM
// without an owner, and that it differs from leaving the field out.
func TestSetVMOwnerKeepsEmptyExpectedOwner(t *testing.T) {
	for _, tc := range []struct {
		expected *string
		want     map[string]any
	}{
		{proto.String(""), map[string]any{"owner": "agent:lead-a", "expected_owner": ""}},
		{nil, map[string]any{"owner": "agent:lead-a"}},
	} {
		out, err := wire.Marshal(&nexusv1.SetVmOwnerRequest{Owner: "agent:lead-a", ExpectedOwner: tc.expected})
		if err != nil {
			t.Fatal(err)
		}
		var got map[string]any
		if err := json.Unmarshal(out, &got); err != nil {
			t.Fatal(err)
		}
		if !reflect.DeepEqual(got, tc.want) {
			t.Errorf("got %v, want %v", got, tc.want)
		}
	}
}

func TestSetVMOwnerChangesOnlyTheOwner(t *testing.T) {
	for _, v := range loadSetVMOwnerVectors(t).Transfers {
		t.Run(v.ID, func(t *testing.T) {
			before := decodeStrict(t, "workfort.nexus.v1.Vm", v.Before).(*nexusv1.Vm)
			after := decodeStrict(t, "workfort.nexus.v1.Vm", v.After).(*nexusv1.Vm)
			req := decodeStrict(t, "workfort.nexus.v1.SetVmOwnerRequest", v.Request).(*nexusv1.SetVmOwnerRequest)
			checkBinary(t, after)
			if got := setVMOwnerStatus(req, before.GetOwner(), before.GetState()); got != http.StatusOK {
				t.Errorf("status %d", got)
			}
			before.Owner = req.GetOwner()
			if !proto.Equal(before, after) {
				t.Errorf("got %v\nwant %v", after, before)
			}
		})
	}
}
