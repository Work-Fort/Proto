package wire_test

import (
	"encoding/json"
	"fmt"
	"os"
	"reflect"
	"slices"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/descriptorpb"

	replicatorv1 "github.com/Work-Fort/Proto/gen/go/workfort/replicator/v1"
	"github.com/Work-Fort/Proto/wire"
)

type cadBody struct {
	ID   string          `json:"id"`
	Type string          `json:"type"`
	Body json.RawMessage `json:"body"`
}

type cadVectors struct {
	// The keys of every object in args and result are sorted, so that the binary is
	// the same in each language.
	Messages []struct {
		cadBody
		BinaryHex  string `json:"binary_hex"`
		ResultKind string `json:"result_kind"`
	} `json:"messages"`
	Accepted []struct {
		cadBody
		Canonical json.RawMessage `json:"canonical"`
	} `json:"accepted"`
	Invalid []cadBody `json:"invalid"`
	// Number, name and type of each field.
	Fields   map[string][]string `json:"fields"`
	Redacted []string            `json:"redacted"`
}

func loadCADVectors(t *testing.T) cadVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/replicator_cad_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v cadVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.Accepted) == 0 || len(v.Invalid) == 0 || len(v.Fields) == 0 || len(v.Redacted) == 0 {
		t.Fatal("a list of vectors is empty")
	}
	return v
}

func newCADMessage(t *testing.T, name string) proto.Message {
	t.Helper()
	m := replicatorv1.File_workfort_replicator_v1_cad_proto.Messages().ByName(protoreflect.Name(name))
	if m == nil {
		t.Fatalf("no message %s in cad.proto", name)
	}
	return decodeStrict(t, string(m.FullName()), json.RawMessage("{}"))
}

func TestCADWireRoundTrip(t *testing.T) {
	v := loadCADVectors(t)
	covered := map[string]bool{}
	for _, c := range v.Messages {
		covered[c.Type] = true
		t.Run(c.Type+", "+c.ID, func(t *testing.T) {
			back := newCADMessage(t, c.Type)
			checkPrinterBinary(t, decodeStrict(t, "workfort.replicator.v1."+c.Type, c.Body), back, c.BinaryHex)
			if res, ok := back.(*replicatorv1.CADStepResult); ok {
				r := res.GetResult().ProtoReflect()
				kind := r.WhichOneof(r.Descriptor().Oneofs().ByName("kind"))
				if kind == nil || string(kind.Name()) != c.ResultKind {
					t.Errorf("result is %v, want %s", kind, c.ResultKind)
				}
			}
		})
	}
	for name := range v.Fields {
		if !covered[name] {
			t.Errorf("no vector for %s", name)
		}
	}
	for _, c := range v.Accepted {
		t.Run("accepts "+c.ID, func(t *testing.T) {
			m := newCADMessage(t, c.Type)
			if err := protojson.Unmarshal(c.Body, m); err != nil {
				t.Fatal(err)
			}
			out, err := wire.Marshal(m)
			if err != nil {
				t.Fatal(err)
			}
			var got, want any
			if json.Unmarshal(out, &got) != nil || json.Unmarshal(c.Canonical, &want) != nil || !reflect.DeepEqual(got, want) {
				t.Errorf("got %s, want %s", out, c.Canonical)
			}
		})
	}
	for _, c := range v.Invalid {
		t.Run("never "+c.ID, func(t *testing.T) {
			if err := protojson.Unmarshal(c.Body, newCADMessage(t, c.Type)); err == nil {
				t.Error("accepted")
			}
		})
	}
}

// The file has only the fields in the vectors, and only the page token is a secret.
func TestCADFields(t *testing.T) {
	v := loadCADVectors(t)
	file := replicatorv1.File_workfort_replicator_v1_cad_proto
	if file.Services().Len() != 0 || file.Enums().Len() != 0 {
		t.Errorf("%d services and %d enums, want none", file.Services().Len(), file.Enums().Len())
	}
	got := map[string][]string{}
	var redacted []string
	for i := range file.Messages().Len() {
		m := file.Messages().Get(i)
		for j := range m.Fields().Len() {
			f := m.Fields().Get(j)
			typ := f.Kind().String()
			if f.Message() != nil {
				typ = string(f.Message().FullName())
			}
			if f.Cardinality() == protoreflect.Repeated || f.HasOptionalKeyword() {
				typ = "not singular " + typ
			}
			got[string(m.Name())] = append(got[string(m.Name())], fmt.Sprintf("%d %s %s", f.Number(), f.Name(), typ))
			if f.Options().(*descriptorpb.FieldOptions).GetDebugRedact() {
				redacted = append(redacted, fmt.Sprintf("%s.%s", m.Name(), f.Name()))
			}
		}
	}
	if !reflect.DeepEqual(got, v.Fields) {
		t.Errorf("fields are %v, want %v", got, v.Fields)
	}
	if !slices.Equal(redacted, v.Redacted) {
		t.Errorf("debug_redact is on %v, want %v", redacted, v.Redacted)
	}
}
