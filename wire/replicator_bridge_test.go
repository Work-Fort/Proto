package wire_test

import (
	"encoding/json"
	"os"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	replicatorv1 "github.com/Work-Fort/Proto/gen/go/workfort/replicator/v1"
)

type printerBridgeVectors struct {
	ClientFrames []printerBody       `json:"client_frames"`
	ServerFrames []printerBody       `json:"server_frames"`
	Fields       map[string][]string `json:"fields"`
}

func loadPrinterBridgeVectors(t *testing.T) printerBridgeVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/replicator_bridge_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v printerBridgeVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.ClientFrames) == 0 || len(v.ServerFrames) == 0 || len(v.Fields) == 0 {
		t.Fatal("vectors are missing")
	}
	return v
}

// collectSet adds the oneof members and enum values that are set in m to seen.
func collectSet(m protoreflect.Message, seen map[protoreflect.FullName]bool) {
	m.Range(func(f protoreflect.FieldDescriptor, v protoreflect.Value) bool {
		if f.ContainingOneof() != nil {
			seen[f.FullName()] = true
		}
		switch {
		case f.IsList():
			for i := range v.List().Len() {
				if f.Message() != nil {
					collectSet(v.List().Get(i).Message(), seen)
				}
			}
		case f.Message() != nil:
			collectSet(v.Message(), seen)
		case f.Enum() != nil:
			if value := f.Enum().Values().ByNumber(v.Enum()); value != nil {
				seen[value.FullName()] = true
			}
		}
		return true
	})
}

func TestReplicatorBridgeFrames(t *testing.T) {
	v := loadPrinterBridgeVectors(t)
	seen := map[protoreflect.FullName]bool{}
	run := func(frames []printerBody, typ string, empty func() proto.Message) {
		for _, c := range frames {
			t.Run(c.ID, func(t *testing.T) {
				m := decodeStrict(t, typ, c.Body)
				checkPrinterBinary(t, m, empty(), c.BinaryHex)
				if m.ProtoReflect().WhichOneof(m.ProtoReflect().Descriptor().Oneofs().ByName("payload")) == nil {
					t.Error("no payload")
				}
				collectSet(m.ProtoReflect(), seen)
			})
		}
	}
	run(v.ClientFrames, "workfort.replicator.v1.BridgeClientFrame", func() proto.Message { return &replicatorv1.BridgeClientFrame{} })
	run(v.ServerFrames, "workfort.replicator.v1.BridgeServerFrame", func() proto.Message { return &replicatorv1.BridgeServerFrame{} })

	// Every payload, verb and enum value of the file has a case.
	file := replicatorv1.File_workfort_replicator_v1_bridge_proto
	for i := range file.Messages().Len() {
		oneofs := file.Messages().Get(i).Oneofs()
		for j := range oneofs.Len() {
			if oneofs.Get(j).IsSynthetic() {
				continue
			}
			for k := range oneofs.Get(j).Fields().Len() {
				if name := oneofs.Get(j).Fields().Get(k).FullName(); !seen[name] {
					t.Errorf("no case for %s", name)
				}
			}
		}
	}
	for i := range file.Enums().Len() {
		values := file.Enums().Get(i).Values()
		for j := range values.Len() {
			if value := values.Get(j); value.Number() != 0 && !seen[value.FullName()] {
				t.Errorf("no case for %s", value.FullName())
			}
		}
	}
}

// What a frame leaves out must be the safe reading of it.
func TestReplicatorBridgeDefaults(t *testing.T) {
	if (&replicatorv1.BridgeHello{}).GetAllowControl() || (&replicatorv1.BridgeLinkUpdate{}).GetAllowControl() {
		t.Error("control is allowed by default")
	}
	if got := (&replicatorv1.BridgeCommandReply{}).GetOutcome(); got != replicatorv1.BridgeCommandOutcome_BRIDGE_COMMAND_OUTCOME_UNSPECIFIED {
		t.Errorf("default outcome %v", got)
	}
	if got := (&replicatorv1.BridgeDriverObservation{}).GetPauseCause(); got == replicatorv1.BridgePauseCause_BRIDGE_PAUSE_CAUSE_REQUESTED {
		t.Error("a pause can be resumed by default")
	}
	zero := &replicatorv1.Telemetry{}
	if zero.SubStatus != nil || zero.GetBedTemp() != nil || zero.GetProgress() != nil {
		t.Errorf("an absent value became present: %v", zero)
	}
}

// secretFieldWords are the words of field names that would carry an address or a
// credential of the printer, or a way around the typed verbs.
var secretFieldWords = strings.Fields(`ip ipv4 ipv6 mac lan host hostname addr address port serial sn access
	password passwd passcode pin token secret credential credentials key bearer cookie
	url uri path topic mqtt http tcp method header headers body raw`)

// The bridge has only the fields in the vectors, and neither they nor those of the
// messages they use have an address or a credential. The one URL is the signed link
// to the storage.
func TestReplicatorBridgeFields(t *testing.T) {
	file := replicatorv1.File_workfort_replicator_v1_bridge_proto
	want := loadPrinterBridgeVectors(t).Fields
	if file.Services().Len() != 0 || file.Messages().Len() != len(want) {
		t.Errorf("%d services and %d messages, want 0 and %d", file.Services().Len(), file.Messages().Len(), len(want))
	}
	visited := map[protoreflect.FullName]bool{}
	var check func(m protoreflect.MessageDescriptor)
	check = func(m protoreflect.MessageDescriptor) {
		if visited[m.FullName()] {
			return
		}
		visited[m.FullName()] = true
		for i := range m.Fields().Len() {
			f := m.Fields().Get(i)
			if f.Kind() == protoreflect.BytesKind {
				t.Errorf("%s is raw bytes", f.FullName())
			}
			if f.Message() != nil {
				check(f.Message())
			}
			if f.FullName() == "workfort.replicator.v1.BridgeUploadCommand.download_url" {
				continue
			}
			for _, word := range strings.Split(string(f.Name()), "_") {
				if slices.Contains(secretFieldWords, word) {
					t.Errorf("%s has %q in its name", f.FullName(), word)
				}
			}
		}
	}
	for i := range file.Messages().Len() {
		m := file.Messages().Get(i)
		check(m)
		got := []string{}
		for j := range m.Fields().Len() {
			got = append(got, string(m.Fields().Get(j).Name()))
		}
		if !slices.Equal(got, want[string(m.Name())]) {
			t.Errorf("%s has %v, want %v", m.Name(), got, want[string(m.Name())])
		}
	}
}
