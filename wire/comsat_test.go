package wire_test

import (
	"encoding/json"
	"os"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/descriptorpb"

	comsatv1 "github.com/Work-Fort/Proto/gen/go/workfort/comsat/v1"
)

type comsatBody struct {
	ID   string          `json:"id"`
	Type string          `json:"type"`
	Body json.RawMessage `json:"body"`
}

type comsatVectors struct {
	Messages          []comsatBody                `json:"messages"`
	RefusedBodies     []comsatBody                `json:"refused_bodies"`
	Enums             map[string]map[string]int32 `json:"enums"`
	RedactedFields    []string                    `json:"redacted_fields"`
	RequestOnlyFields []string                    `json:"request_only_fields"`
}

var comsatFiles = []protoreflect.FileDescriptor{
	comsatv1.File_workfort_comsat_v1_connection_proto,
	comsatv1.File_workfort_comsat_v1_phone_number_proto,
	comsatv1.File_workfort_comsat_v1_schedule_proto,
	comsatv1.File_workfort_comsat_v1_directory_proto,
	comsatv1.File_workfort_comsat_v1_call_flow_proto,
	comsatv1.File_workfort_comsat_v1_call_proto,
	comsatv1.File_workfort_comsat_v1_escalation_proto,
	comsatv1.File_workfort_comsat_v1_preferences_proto,
}

func loadComsatVectors(t *testing.T) comsatVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/comsat_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v comsatVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.RefusedBodies) == 0 || len(v.Enums) == 0 || len(v.RedactedFields) == 0 || len(v.RequestOnlyFields) == 0 {
		t.Fatal("missing vectors")
	}
	return v
}

func TestComsatMessages(t *testing.T) {
	for _, c := range loadComsatVectors(t).Messages {
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, c.Type, c.Body)
			raw, err := proto.Marshal(m)
			if err != nil {
				t.Fatal(err)
			}
			back := m.ProtoReflect().New().Interface()
			if err := proto.Unmarshal(raw, back); err != nil {
				t.Fatal(err)
			}
			if !proto.Equal(m, back) {
				t.Errorf("binary changes %v to %v", m, back)
			}
		})
	}
}

func TestComsatRefusedBodies(t *testing.T) {
	for _, c := range loadComsatVectors(t).RefusedBodies {
		t.Run(c.ID, func(t *testing.T) {
			mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(c.Type))
			if err != nil {
				t.Fatal(err)
			}
			if err := protojson.Unmarshal(c.Body, mt.New().Interface()); err == nil {
				t.Error("accepted")
			}
		})
	}
}

func TestComsatEnums(t *testing.T) {
	got := map[string]map[string]int32{}
	for _, f := range comsatFiles {
		for i := range f.Enums().Len() {
			e := f.Enums().Get(i)
			values := map[string]int32{}
			for j := range e.Values().Len() {
				values[string(e.Values().Get(j).Name())] = int32(e.Values().Get(j).Number())
			}
			got[string(e.Name())] = values
		}
	}
	gotJSON, _ := json.Marshal(got)
	wantJSON, _ := json.Marshal(loadComsatVectors(t).Enums)
	if string(gotJSON) != string(wantJSON) {
		t.Errorf("enums are\n%s, want\n%s", gotJSON, wantJSON)
	}
}

// Absent, empty and false are different in these fields, and stay different.
func TestComsatPresence(t *testing.T) {
	for body, want := range map[string]proto.Message{
		`{}`: &comsatv1.CreatePhoneNumberRequest{},
		`{"recording_consent_enabled":false,"pci_warning_enabled":false}`: &comsatv1.CreatePhoneNumberRequest{RecordingConsentEnabled: proto.Bool(false), PciWarningEnabled: proto.Bool(false)},
		`{"screen_calls":false}`:                  &comsatv1.CreateForwardingPersonRequest{ScreenCalls: proto.Bool(false)},
		`{"name":"On call","screen_calls":false}`: &comsatv1.CreateRingGroupRequest{Name: "On call", ScreenCalls: proto.Bool(false)},
		`{"max_retries":0}`:                       &comsatv1.IvrMenuNode{MaxRetries: proto.Int32(0)},
		`{"transcription_enabled":false}`:         &comsatv1.VoicemailNode{TranscriptionEnabled: proto.Bool(false)},
		`{"cooldown_sec":0}`:                      &comsatv1.CreateEscalationPolicyRequest{CooldownSec: proto.Int32(0)},
	} {
		if got := decodeStrict(t, string(want.ProtoReflect().Descriptor().FullName()), json.RawMessage(body)); !proto.Equal(got, want) {
			t.Errorf("%s is %v", body, got)
		}
	}
	patch := decodeStrict(t, "workfort.comsat.v1.UpdatePhoneNumberRequest", json.RawMessage(`{"call_flow_id":"","enabled":false}`)).(*comsatv1.UpdatePhoneNumberRequest)
	if patch.Label != nil || patch.CallFlowId == nil || patch.Enabled == nil || patch.RecordingConsentEnabled != nil {
		t.Errorf("lost presence: %v", patch)
	}
}

// Every type of node has a config and a CallFlowNodeType with the same name.
func TestComsatNodeTypes(t *testing.T) {
	var want []string
	values := comsatv1.CallFlowNodeType(0).Descriptor().Values()
	for i := 1; i < values.Len(); i++ {
		want = append(want, strings.ToLower(strings.TrimPrefix(string(values.Get(i).Name()), "CALL_FLOW_NODE_TYPE_")))
	}
	var got []string
	configs := (&comsatv1.CallFlowNode{}).ProtoReflect().Descriptor().Oneofs().ByName("config").Fields()
	for i := range configs.Len() {
		got = append(got, string(configs.Get(i).Name()))
	}
	if len(got) != 8 || !slices.Equal(got, want) {
		t.Errorf("configs are %v, types are %v", got, want)
	}
}

// Only a person whom an admin enters has a number to dial.
func TestComsatDialableNumbers(t *testing.T) {
	want := []string{
		"PhoneNumber.e164", "CreatePhoneNumberRequest.e164",
		"ForwardingPerson.e164", "CreateForwardingPersonRequest.e164", "UpdateForwardingPersonRequest.e164",
		"VoiceCall.called_e164", "VoiceCall.unverified_caller_e164",
	}
	var got []string
	for _, f := range comsatFiles {
		for i := range f.Messages().Len() {
			m := f.Messages().Get(i)
			for j := range m.Fields().Len() {
				if name := string(m.Fields().Get(j).Name()); strings.Contains(name, "e164") {
					got = append(got, string(m.Name())+"."+name)
				}
			}
		}
	}
	slices.Sort(got)
	slices.Sort(want)
	if !slices.Equal(got, want) {
		t.Errorf("phone numbers in %v, want %v", got, want)
	}
}

// Exactly the listed fields are debug_redact, secrets are only in requests, and there is
// no field for the URL of a recording or for a caller's number without "unverified".
func TestComsatSensitiveFields(t *testing.T) {
	v := loadComsatVectors(t)
	var redacted []string
	for _, f := range comsatFiles {
		if f.Services().Len() != 0 {
			t.Errorf("%s has a service", f.Path())
		}
		for i := range f.Messages().Len() {
			m := f.Messages().Get(i)
			for j := range m.Fields().Len() {
				field := m.Fields().Get(j)
				name := string(field.Name())
				id := string(m.Name()) + "." + name
				if field.Options().(*descriptorpb.FieldOptions).GetDebugRedact() {
					redacted = append(redacted, id)
				}
				if slices.Contains(v.RequestOnlyFields, name) && !strings.HasSuffix(string(m.Name()), "Request") {
					t.Errorf("%s is a secret outside a request", id)
				}
				if strings.Contains(name, "recording_url") || strings.Contains(name, "caller_e164") && name != "unverified_caller_e164" {
					t.Errorf("%s must not exist", id)
				}
				if strings.HasSuffix(name, "_at") && field.Kind() != protoreflect.StringKind {
					t.Errorf("%s is %v, want an RFC 3339 string", id, field.Kind())
				}
			}
		}
	}
	slices.Sort(redacted)
	if !slices.Equal(redacted, v.RedactedFields) {
		t.Errorf("debug_redact on %v, want %v", redacted, v.RedactedFields)
	}
}
