package wire_test

import (
	"encoding/json"
	"os"
	"slices"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type resourceShareVectors struct {
	Requests []struct {
		ID         string          `json:"id"`
		Body       json.RawMessage `json:"body"`
		Written    json.RawMessage `json:"written"`
		Action     string          `json:"action"`
		ExpiresAt  *time.Time      `json:"expires_at"`
		OnlineOnly bool            `json:"online_only"`
	} `json:"requests"`
	Responses []struct {
		ID     string          `json:"id"`
		Body   json.RawMessage `json:"body"`
		Status string          `json:"status"`
		WakeID string          `json:"wake_id"`
	} `json:"responses"`
	SessionGrants []struct {
		ID           string          `json:"id"`
		Body         json.RawMessage `json:"body"`
		Written      json.RawMessage `json:"written"`
		NotifyDirect bool            `json:"notify_direct"`
	} `json:"session_grants"`
}

func loadResourceShareVectors(t *testing.T) resourceShareVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/flow_resource_share_events.json")
	if err != nil {
		t.Fatal(err)
	}
	var v resourceShareVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Requests) == 0 || len(v.Responses) == 0 || len(v.SessionGrants) == 0 {
		t.Fatal("vectors are missing")
	}
	return v
}

// readVector reads body into dst and checks that it is written as written, or
// as body without one, and that it survives the binary format.
func readVector(t *testing.T, typ string, body, written json.RawMessage, dst proto.Message) {
	t.Helper()
	if written == nil {
		written = body
	}
	want := decodeStrict(t, typ, written)
	checkBinary(t, want)
	if err := wire.Unmarshal(body, dst); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(dst, want) {
		t.Errorf("got %v, want %v", dst, want)
	}
}

func TestResourceShareEventRequests(t *testing.T) {
	var covered []string
	for _, v := range loadResourceShareVectors(t).Requests {
		t.Run(v.ID, func(t *testing.T) {
			req := &flowv1.CreateResourceShareEventRequest{}
			readVector(t, "workfort.flow.v1.CreateResourceShareEventRequest", v.Body, v.Written, req)
			if req.GetAction() != v.Action || req.GetOnlineOnly() != v.OnlineOnly {
				t.Errorf("got action %q, online_only %v", req.GetAction(), req.GetOnlineOnly())
			}
			if (req.ExpiresAt == nil) != (v.ExpiresAt == nil) {
				t.Fatalf("expires_at is %v, want %v", req.ExpiresAt, v.ExpiresAt)
			}
			if v.ExpiresAt != nil && !req.GetExpiresAt().AsTime().Equal(*v.ExpiresAt) {
				t.Errorf("expires_at is %v, want %v", req.GetExpiresAt().AsTime(), v.ExpiresAt)
			}
			if req.GetAction() == "revoked" && !req.GetOnlineOnly() {
				t.Error("a revocation must be online_only")
			}
		})
		kind := v.Action
		if v.ExpiresAt != nil {
			kind += " with expiry"
		}
		covered = append(covered, kind)
	}
	for _, kind := range []string{"shared", "shared with expiry", "revoked"} {
		if !slices.Contains(covered, kind) {
			t.Errorf("no vector for %s", kind)
		}
	}
}

// The request has no slot for text that Flow would have to trust.
func TestResourceShareEventRequestFields(t *testing.T) {
	want := []string{
		"action", "resource_kind", "resource_id", "recipient_agent_id", "sharer",
		"scope", "version", "expires_at", "online_only",
	}
	fields := (&flowv1.CreateResourceShareEventRequest{}).ProtoReflect().Descriptor().Fields()
	var got []string
	for i := range fields.Len() {
		got = append(got, string(fields.Get(i).Name()))
	}
	if !slices.Equal(got, want) {
		t.Errorf("fields are %v, want %v", got, want)
	}
}

func TestResourceShareEventResponses(t *testing.T) {
	var statuses []string
	for _, v := range loadResourceShareVectors(t).Responses {
		t.Run(v.ID, func(t *testing.T) {
			res := &flowv1.CreateResourceShareEventResponse{}
			readVector(t, "workfort.flow.v1.CreateResourceShareEventResponse", v.Body, nil, res)
			if res.GetStatus() != v.Status || res.GetWakeId() != v.WakeID {
				t.Errorf("got %v, want %s %q", res, v.Status, v.WakeID)
			}
			hasWake := v.Status == "queued" || v.Status == "delivered"
			if (res.GetWakeId() != "") != hasWake {
				t.Errorf("wake_id is %q with status %s", res.GetWakeId(), v.Status)
			}
		})
		statuses = append(statuses, v.Status)
	}
	if want := []string{"delivered", "queued", "coalesced", "suppressed", "ignored_offline"}; !slices.Equal(statuses, want) {
		t.Errorf("statuses are %v, want %v", statuses, want)
	}
}

func TestSessionGrantsNotifyDirect(t *testing.T) {
	for _, v := range loadResourceShareVectors(t).SessionGrants {
		t.Run(v.ID, func(t *testing.T) {
			req := &nexusv1.PutRemoteDeviceSessionGrantsRequest{}
			readVector(t, "workfort.nexus.v1.PutRemoteDeviceSessionGrantsRequest", v.Body, v.Written, req)
			if req.GetNotifyDirect() != v.NotifyDirect {
				t.Errorf("notify_direct is %v, want %v", req.GetNotifyDirect(), v.NotifyDirect)
			}
		})
	}
}
