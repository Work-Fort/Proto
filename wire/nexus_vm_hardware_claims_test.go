package wire_test

import (
	"encoding/json"
	"net/http"
	"os"
	"slices"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type hardwareClaimVectors struct {
	Creates []struct {
		ID         string          `json:"id"`
		Path       string          `json:"path"`
		Body       json.RawMessage `json:"body"`
		Status     int             `json:"status"`
		AnswerType string          `json:"answer_type"`
		Answer     json.RawMessage `json:"answer"`
	} `json:"creates"`
	Projections []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"projections"`
	PathFields []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"path_fields"`
	Replays []struct {
		ID                   string          `json:"id"`
		First                json.RawMessage `json:"first"`
		Again                json.RawMessage `json:"again"`
		Status               int             `json:"status"`
		MayConditionalDelete bool            `json:"may_conditional_delete"`
		AnswerType           string          `json:"answer_type"`
		Answer               json.RawMessage `json:"answer"`
	} `json:"replays"`
	Capabilities []struct {
		ID         string            `json:"id"`
		Target     string            `json:"target"`
		NodeStatus json.RawMessage   `json:"node_status"`
		Request    json.RawMessage   `json:"request"`
		Sent       []json.RawMessage `json:"sent"`
	} `json:"capabilities"`
	HostDevices []struct {
		ID       string          `json:"id"`
		Body     json.RawMessage `json:"body"`
		Shared   bool            `json:"shared"`
		Accepted bool            `json:"accepted"`
		Answer   json.RawMessage `json:"answer"`
	} `json:"host_devices"`
}

func loadHardwareClaimVectors(t *testing.T) hardwareClaimVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/nexus_vm_hardware_claims.json")
	if err != nil {
		t.Fatal(err)
	}
	var v hardwareClaimVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for _, n := range []int{
		len(v.Creates), len(v.Projections), len(v.PathFields), len(v.Replays), len(v.Capabilities), len(v.HostDevices),
	} {
		if n == 0 {
			t.Fatal("no vectors")
		}
	}
	return v
}

// normalizeClasses applies the rules of CreateVmRequest.device_classes.
func normalizeClasses(classes []string) (out []string, ok bool) {
	for _, c := range classes {
		if !slices.Contains([]string{"gpu", "npu", "rdma"}, c) {
			return nil, false
		}
		if !slices.Contains(out, c) {
			out = append(out, c)
		}
	}
	return out, true
}

// checkHardware checks what VmHardware says about when its fields are set.
func checkHardware(t *testing.T, vm *nexusv1.Vm) {
	t.Helper()
	hw := vm.Hardware
	if hw == nil {
		return
	}
	if len(hw.DeviceClasses) == 0 && len(hw.Devices) == 0 {
		t.Error("hardware is present without declarations or attached devices")
	}
	if got, ok := normalizeClasses(hw.DeviceClasses); !ok || !slices.Equal(got, hw.DeviceClasses) {
		t.Errorf("device_classes %v aren't normalized", hw.DeviceClasses)
	}
	if vm.State != "running" && len(hw.Resolved) != 0 {
		t.Errorf("a VM that is %s has resolved devices", vm.State)
	}
	for _, r := range hw.Resolved {
		if !slices.Contains(hw.DeviceClasses, r.Class) {
			t.Errorf("resolved %q was not declared", r.Class)
		}
	}
	for _, d := range hw.Devices {
		if d.Id == "" || !slices.Contains([]string{"gpu", "npu", "rdma", "device"}, d.Class) {
			t.Errorf("attached device %v", d)
		}
	}
}

func TestHardwareClaimCreates(t *testing.T) {
	for _, v := range loadHardwareClaimVectors(t).Creates {
		t.Run(v.ID, func(t *testing.T) {
			req := decodeStrict(t, "workfort.nexus.v1.CreateVmRequest", v.Body).(*nexusv1.CreateVmRequest)
			checkBinary(t, req)
			if (v.Path == "/v1/keyed/vms") != (req.IdempotencyKey != "") {
				t.Errorf("key %q on %s", req.IdempotencyKey, v.Path)
			}
			want, ok := normalizeClasses(req.DeviceClasses)
			if !ok {
				if v.Status != http.StatusBadRequest || v.Answer != nil {
					t.Errorf("status %d, answer %s", v.Status, v.Answer)
				}
				return
			}
			if v.Status != http.StatusCreated {
				t.Fatalf("status %d", v.Status)
			}
			answer := decodeStrict(t, v.AnswerType, v.Answer)
			checkBinary(t, answer)
			vm, ordinary := answer.(*nexusv1.Vm)
			if !ordinary {
				vm = answer.(*nexusv1.CreateVmResponse).Vm
			}
			if ordinary != (v.Path == "/v1/vms") {
				t.Errorf("%s answers %s", v.Path, v.AnswerType)
			}
			checkHardware(t, vm)
			if got := vm.GetHardware().GetDeviceClasses(); !slices.Equal(got, want) {
				t.Errorf("stored %v, want %v", got, want)
			}
		})
	}
}

func TestHardwareClaimProjections(t *testing.T) {
	for _, v := range loadHardwareClaimVectors(t).Projections {
		t.Run(v.ID, func(t *testing.T) {
			vm := decodeStrict(t, "workfort.nexus.v1.Vm", v.Body).(*nexusv1.Vm)
			checkBinary(t, vm)
			checkHardware(t, vm)
			if none := v.ID == "stopped-empty" || v.ID == "running-empty"; none != (vm.Hardware == nil) {
				t.Errorf("hardware is %v", vm.Hardware)
			}
		})
	}
}

// TestHardwareProjectionHasNoPaths pins every field of the hardware messages, so
// that none can gain a path or a physical key unnoticed.
func TestHardwareProjectionHasNoPaths(t *testing.T) {
	for _, tc := range []struct {
		msg  proto.Message
		want []protoreflect.Name
	}{
		{&nexusv1.VmHardware{}, []protoreflect.Name{"device_classes", "resolved", "devices"}},
		{&nexusv1.VmResolvedDevice{}, []protoreflect.Name{"class", "shared"}},
		{&nexusv1.VmHardwareDevice{}, []protoreflect.Name{"id", "name", "class", "shared"}},
	} {
		desc := tc.msg.ProtoReflect().Descriptor()
		var got []protoreflect.Name
		for i := range desc.Fields().Len() {
			got = append(got, desc.Fields().Get(i).Name())
		}
		if !slices.Equal(got, tc.want) {
			t.Errorf("%s has %v, want %v", desc.Name(), got, tc.want)
		}
	}
	for _, v := range loadHardwareClaimVectors(t).PathFields {
		t.Run(v.ID, func(t *testing.T) {
			if err := protojson.Unmarshal(v.Body, &nexusv1.Vm{}); err == nil {
				t.Error("a strict reader took it")
			}
			vm := &nexusv1.Vm{}
			if err := wire.Unmarshal(v.Body, vm); err != nil {
				t.Fatal(err)
			}
			out, err := wire.Marshal(vm)
			if err != nil {
				t.Fatal(err)
			}
			decodeStrict(t, "workfort.nexus.v1.Vm", out)
		})
	}
}

func TestHardwareClaimReplays(t *testing.T) {
	// storedRequest is the request as Nexus compares it in a replay.
	storedRequest := func(t *testing.T, raw json.RawMessage) *nexusv1.CreateVmRequest {
		req := decodeStrict(t, "workfort.nexus.v1.CreateVmRequest", raw).(*nexusv1.CreateVmRequest)
		classes, ok := normalizeClasses(req.DeviceClasses)
		if !ok || req.IdempotencyKey == "" {
			t.Fatalf("not a valid keyed create: %s", raw)
		}
		req.DeviceClasses = classes
		return req
	}
	for _, v := range loadHardwareClaimVectors(t).Replays {
		t.Run(v.ID, func(t *testing.T) {
			first, again := storedRequest(t, v.First), storedRequest(t, v.Again)
			if first.IdempotencyKey != again.IdempotencyKey {
				t.Fatal("not a replay")
			}
			want := http.StatusConflict
			if proto.Equal(first, again) {
				want = http.StatusCreated
			}
			if v.Status != want {
				t.Errorf("status %d, want %d", v.Status, want)
			}
			// Only an answer with the VM and its revision allows a cleanup.
			mayDelete := false
			switch answer := decodeStrict(t, v.AnswerType, v.Answer).(type) {
			case *nexusv1.CreateVmResponse:
				if !slices.Equal(answer.Vm.GetHardware().GetDeviceClasses(), first.DeviceClasses) {
					t.Errorf("the replay returns %v", answer.Vm.GetHardware())
				}
				mayDelete = answer.Vm.GetId() != "" && answer.Revision != 0
			case *commonv1.ProvisioningError:
				if answer.Code != commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_IDEMPOTENCY_CONFLICT {
					t.Errorf("code %v", answer.Code)
				}
			}
			if mayDelete != (want == http.StatusCreated) || mayDelete != v.MayConditionalDelete {
				t.Errorf("conditional delete %v, want %v", mayDelete, v.MayConditionalDelete)
			}
		})
	}
}

// createsToSend is what a caller sends to target for req, given the answer to
// GET /v1/node/status, or nil when there was none.
func createsToSend(req *nexusv1.CreateVmRequest, target string, status *nexusv1.NodeStatus) []*nexusv1.CreateVmRequest {
	if len(req.DeviceClasses) > 0 && (status.GetName() != target || !status.GetSupportsVmDeviceClasses()) {
		return nil
	}
	return []*nexusv1.CreateVmRequest{req}
}

func TestHardwareClaimCapability(t *testing.T) {
	for _, v := range loadHardwareClaimVectors(t).Capabilities {
		t.Run(v.ID, func(t *testing.T) {
			var status *nexusv1.NodeStatus
			if string(v.NodeStatus) != "null" {
				status = &nexusv1.NodeStatus{}
				if err := protojson.Unmarshal(v.NodeStatus, status); err != nil {
					t.Fatal(err)
				}
				checkBinary(t, status)
			}
			req := decodeStrict(t, "workfort.nexus.v1.CreateVmRequest", v.Request).(*nexusv1.CreateVmRequest)
			got := createsToSend(req, v.Target, status)
			if len(got) != len(v.Sent) {
				t.Fatalf("sends %d creates, want %d", len(got), len(v.Sent))
			}
			for i, raw := range v.Sent {
				if want := decodeStrict(t, "workfort.nexus.v1.CreateVmRequest", raw); !proto.Equal(got[i], want) {
					t.Errorf("sends %v, want %v", got[i], want)
				}
			}
		})
	}
}

func TestHardwareClaimHostDevices(t *testing.T) {
	if f := (&nexusv1.CreateHostDeviceRequest{}).ProtoReflect().Descriptor().Fields().ByName("class"); f != nil {
		t.Error("CreateHostDeviceRequest has a class")
	}
	for _, v := range loadHardwareClaimVectors(t).HostDevices {
		t.Run(v.ID, func(t *testing.T) {
			req := &nexusv1.CreateHostDeviceRequest{}
			err := protojson.Unmarshal(v.Body, req)
			if (err == nil) != v.Accepted {
				t.Fatalf("accepted %v: %v", err == nil, err)
			}
			if err != nil {
				return
			}
			checkBinary(t, req)
			if req.Shared != v.Shared {
				t.Errorf("shared is %v", req.Shared)
			}
			dev := decodeStrict(t, "workfort.nexus.v1.HostDevice", v.Answer).(*nexusv1.HostDevice)
			checkBinary(t, dev)
			if dev.Shared != req.Shared || dev.Class == "" {
				t.Errorf("answer %v", dev)
			}
		})
	}
}
