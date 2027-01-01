package wire_test

import (
	"encoding/json"
	"os"
	"slices"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/descriptorpb"

	replicatorv1 "github.com/Work-Fort/Proto/gen/go/workfort/replicator/v1"
	"github.com/Work-Fort/Proto/wire"
)

type printerModeBody struct {
	printerBody
	MayAsk bool `json:"may_ask"`
}

type printerCredentialVectors struct {
	Summaries    []printerModeBody `json:"summaries"`
	Statuses     []printerModeBody `json:"statuses"`
	UnknownModes []struct {
		printerBody
		Number int32 `json:"number"`
	} `json:"unknown_modes"`
	Requests         []printerBody       `json:"requests"`
	InvalidRequests  []printerBody       `json:"invalid_requests"`
	Responses        []printerBody       `json:"responses"`
	InvalidResponses []printerBody       `json:"invalid_responses"`
	Fields           map[string][]string `json:"fields"`
}

func loadPrinterCredentialVectors(t *testing.T) printerCredentialVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/replicator_credentials_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v printerCredentialVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"summaries": len(v.Summaries), "statuses": len(v.Statuses), "unknown_modes": len(v.UnknownModes),
		"requests": len(v.Requests), "invalid_requests": len(v.InvalidRequests),
		"responses": len(v.Responses), "invalid_responses": len(v.InvalidResponses), "fields": len(v.Fields),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

// mayAskForAccessCode is how a client decides whether it may ask a person for the
// access code of a printer. Only DIRECT allows it.
func mayAskForAccessCode(p interface {
	GetManagementMode() replicatorv1.PrinterManagementMode
}) bool {
	return p.GetManagementMode() == replicatorv1.PrinterManagementMode_PRINTER_MANAGEMENT_MODE_DIRECT
}

func TestReplicatorManagementMode(t *testing.T) {
	v := loadPrinterCredentialVectors(t)
	for _, c := range v.Summaries {
		t.Run("summary, "+c.ID, func(t *testing.T) {
			s := decodeStrict(t, "workfort.replicator.v1.PrinterSummary", c.Body).(*replicatorv1.PrinterSummary)
			back := &replicatorv1.PrinterSummary{}
			checkPrinterBinary(t, s, back, c.BinaryHex)
			if got := mayAskForAccessCode(back); got != c.MayAsk {
				t.Errorf("may ask %v, want %v", got, c.MayAsk)
			}
		})
	}
	for _, c := range v.Statuses {
		t.Run("status, "+c.ID, func(t *testing.T) {
			s := decodeStrict(t, "workfort.replicator.v1.PrinterStatus", c.Body).(*replicatorv1.PrinterStatus)
			back := &replicatorv1.PrinterStatus{}
			checkPrinterBinary(t, s, back, c.BinaryHex)
			if p := printerStatusProblem(back); p != "" {
				t.Error(p)
			}
			if got := mayAskForAccessCode(back); got != c.MayAsk {
				t.Errorf("may ask %v, want %v", got, c.MayAsk)
			}
		})
	}
	for _, c := range v.UnknownModes {
		t.Run("unknown "+c.ID, func(t *testing.T) {
			s := &replicatorv1.PrinterSummary{}
			if err := wire.Unmarshal(c.Body, s); err != nil {
				t.Fatal(err)
			}
			if int32(s.GetManagementMode()) != c.Number || mayAskForAccessCode(s) {
				t.Errorf("mode %d, want %d; may ask %v", s.GetManagementMode(), c.Number, mayAskForAccessCode(s))
			}
		})
	}
}

func TestReplicatorCredentialUpdates(t *testing.T) {
	v := loadPrinterCredentialVectors(t)
	for _, c := range v.Requests {
		t.Run(c.ID, func(t *testing.T) {
			req := decodeStrict(t, "workfort.replicator.v1.UpdatePrinterCredentialsRequest", c.Body).(*replicatorv1.UpdatePrinterCredentialsRequest)
			checkPrinterBinary(t, req, &replicatorv1.UpdatePrinterCredentialsRequest{}, c.BinaryHex)
			if req.GetAccessCode() == "" {
				t.Error("no access_code")
			}
		})
	}
	for _, c := range v.InvalidRequests {
		t.Run("never "+c.ID, func(t *testing.T) {
			req := &replicatorv1.UpdatePrinterCredentialsRequest{}
			if err := protojson.Unmarshal(c.Body, req); err == nil && req.GetAccessCode() != "" {
				t.Error("accepted")
			}
		})
	}
	for _, c := range v.Responses {
		t.Run(c.ID, func(t *testing.T) {
			res := decodeStrict(t, "workfort.replicator.v1.UpdatePrinterCredentialsResponse", c.Body).(*replicatorv1.UpdatePrinterCredentialsResponse)
			checkPrinterBinary(t, res, &replicatorv1.UpdatePrinterCredentialsResponse{}, c.BinaryHex)
			if res.GetPrinterId() == "" || res.GetVerified() == res.GetForced() {
				t.Errorf("incomplete: %v", res)
			}
		})
	}
	for _, c := range v.InvalidResponses {
		t.Run("never "+c.ID, func(t *testing.T) {
			res := &replicatorv1.UpdatePrinterCredentialsResponse{}
			if err := protojson.Unmarshal(c.Body, res); err != nil {
				t.Fatal(err)
			}
			if res.GetPrinterId() != "" && res.GetVerified() != res.GetForced() {
				t.Error("accepted")
			}
		})
	}
}

// The file has only the fields in the vectors: no address or serial number gets in
// unnoticed. The access code is in the request and in no other message of the package.
func TestReplicatorCredentialFields(t *testing.T) {
	file := replicatorv1.File_workfort_replicator_v1_credentials_proto
	want := loadPrinterCredentialVectors(t).Fields
	if file.Services().Len() != 0 || file.Messages().Len() != len(want) {
		t.Errorf("%d services and %d messages, want 0 and %d", file.Services().Len(), file.Messages().Len(), len(want))
	}
	for name, fields := range want {
		m := file.Messages().ByName(protoreflect.Name(name))
		if m == nil {
			t.Errorf("no message %s", name)
			continue
		}
		var got []string
		for i := range m.Fields().Len() {
			got = append(got, string(m.Fields().Get(i).Name()))
		}
		if !slices.Equal(got, fields) {
			t.Errorf("%s has %v, want %v", name, got, fields)
		}
	}

	var holders []protoreflect.FullName
	protoregistry.GlobalFiles.RangeFilesByPackage("workfort.replicator.v1", func(f protoreflect.FileDescriptor) bool {
		for i := range f.Messages().Len() {
			if field := f.Messages().Get(i).Fields().ByName("access_code"); field != nil {
				holders = append(holders, field.FullName())
				if !field.Options().(*descriptorpb.FieldOptions).GetDebugRedact() {
					t.Errorf("%s isn't debug_redact", field.FullName())
				}
			}
		}
		return true
	})
	if !slices.Equal(holders, []protoreflect.FullName{"workfort.replicator.v1.UpdatePrinterCredentialsRequest.access_code"}) {
		t.Errorf("access_code is in %v", holders)
	}
}
