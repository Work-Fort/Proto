package wire_test

import (
	"encoding/hex"
	"encoding/json"
	"errors"
	"os"
	"reflect"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

type cardFunctionVectors struct {
	Calls []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"calls"`
	Responses []struct {
		ID        string          `json:"id"`
		Kind      string          `json:"kind"`
		CallID    *string         `json:"call_function_call_id"`
		Response  json.RawMessage `json:"response"`
		BinaryHex string          `json:"binary_hex"`
	} `json:"responses"`
	InvalidCalls []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"invalid_calls"`
	InvalidResponses []struct {
		ID       string          `json:"id"`
		CallID   *string         `json:"call_function_call_id"`
		Response json.RawMessage `json:"response"`
	} `json:"invalid_responses"`
	Refusals []struct {
		ID      string          `json:"id"`
		Message string          `json:"message"`
		Status  int             `json:"status"`
		Body    json.RawMessage `json:"body"`
	} `json:"refusals"`
	Frames []struct {
		ID      string          `json:"id"`
		Message string          `json:"message"`
		Frame   json.RawMessage `json:"frame"`
	} `json:"frames"`
}

func loadCardFunctionVectors(t *testing.T) cardFunctionVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_card_function_calls.json")
	if err != nil {
		t.Fatal(err)
	}
	var v cardFunctionVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"calls": len(v.Calls), "responses": len(v.Responses), "invalid_calls": len(v.InvalidCalls),
		"invalid_responses": len(v.InvalidResponses), "refusals": len(v.Refusals), "frames": len(v.Frames),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

// readCardFunctionCall reads a request by the rules of card_api.proto.
func readCardFunctionCall(raw []byte) (*sharkfinv1.CallCardFunctionRequest, error) {
	req := &sharkfinv1.CallCardFunctionRequest{}
	if err := protojson.Unmarshal(raw, req); err != nil { // refuses unknown fields
		return nil, err
	}
	call := req.GetCall().GetCallAgentFunction()
	function := call.GetCallFunction().GetFields()
	name := function["@call"].GetStringValue()
	switch {
	case req.GetRevision() == 0 || req.GetRequestId() == "":
		return nil, errors.New("no revision or request_id")
	case req.GetMessageId() != 0 && (req.GetChannel() != "" || req.GetSeq() != 0):
		return nil, errors.New("the card is named twice")
	case req.GetCall().GetVersion() != "1.0":
		return nil, errors.New("version is not 1.0")
	case call == nil || call.SurfaceId == nil || call.FunctionCallId == nil: // empty is valid
		return nil, errors.New("no surfaceId or functionCallId")
	case name == "" || strings.HasPrefix(name, "@"):
		return nil, errors.New("no function name, or a system function")
	case function["catalogId"].GetStringValue() == "":
		return nil, errors.New("no catalogId")
	}
	for key, value := range function {
		switch key {
		case "@call", "catalogId":
		case "args":
			if value.GetStructValue() == nil {
				return nil, errors.New("args is not an object")
			}
		default:
			return nil, errors.New("unknown key in callFunction: " + key)
		}
	}
	return req, nil
}

// calledID is the functionCallId of the call that a response vector answers.
func calledID(id *string) string {
	if id == nil {
		return "fc-1"
	}
	return *id
}

// readFunctionResponse reads a response to the call functionCallID.
func readFunctionResponse(raw []byte, functionCallID string) (*sharkfinv1.AgentFunctionResponseMessage, error) {
	msg := &sharkfinv1.AgentFunctionResponseMessage{}
	if err := protojson.Unmarshal(raw, msg); err != nil { // refuses unknown fields, and value with error
		return nil, err
	}
	response := msg.GetAgentFunctionResponse()
	if msg.GetVersion() != "1.0" || response == nil || response.FunctionCallId == nil || *response.FunctionCallId != functionCallID {
		return nil, errors.New("another version or functionCallId")
	}
	switch r := response.GetResult().(type) {
	case *sharkfinv1.FunctionResponse_Value:
	case *sharkfinv1.FunctionResponse_Error:
		if r.Error.Code == nil || r.Error.Message == nil { // empty is valid
			return nil, errors.New("error without code or message")
		}
	default:
		return nil, errors.New("neither value nor error")
	}
	return msg, nil
}

// checkSameJSON checks that m is written as want, and survives the binary format.
func checkSameJSON(t *testing.T, m proto.Message, want []byte) {
	t.Helper()
	bin, err := proto.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	back := m.ProtoReflect().New().Interface()
	if err := proto.Unmarshal(bin, back); err != nil {
		t.Fatal(err)
	}
	raw, err := wire.Marshal(back)
	if err != nil {
		t.Fatal(err)
	}
	var got, exp any
	if err := errors.Join(json.Unmarshal(raw, &got), json.Unmarshal(want, &exp)); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(got, exp) {
		t.Errorf("written as\n%s\nwant\n%s", raw, want)
	}
}

func TestCardFunctionCalls(t *testing.T) {
	v := loadCardFunctionVectors(t)
	for _, c := range v.Calls {
		t.Run(c.ID, func(t *testing.T) {
			req, err := readCardFunctionCall(c.Body)
			if err != nil {
				t.Fatal(err)
			}
			checkSameJSON(t, req, c.Body)
		})
	}
	for _, c := range v.InvalidCalls {
		t.Run("refuses "+c.ID, func(t *testing.T) {
			if req, err := readCardFunctionCall(c.Body); err == nil {
				t.Errorf("accepted: %v", req)
			}
		})
	}
}

func TestCardFunctionResponses(t *testing.T) {
	v := loadCardFunctionVectors(t)
	for _, c := range v.Responses {
		t.Run(c.ID, func(t *testing.T) {
			msg, err := readFunctionResponse(c.Response, calledID(c.CallID))
			if err != nil {
				t.Fatal(err)
			}
			result := msg.ProtoReflect().Descriptor().Fields().ByName("agentFunctionResponse").Message().Oneofs().ByName("result")
			if got := msg.GetAgentFunctionResponse().ProtoReflect().WhichOneof(result); string(got.Name()) != c.Kind {
				t.Errorf("%s is set, want %s", got.Name(), c.Kind)
			}
			checkSameJSON(t, msg, c.Response)
			if c.BinaryHex != "" {
				bin, err := proto.MarshalOptions{Deterministic: true}.Marshal(msg)
				if got := hex.EncodeToString(bin); err != nil || got != c.BinaryHex {
					t.Errorf("binary %s (%v), want %s", got, err, c.BinaryHex)
				}
			}

			// The agent's request and the viewer's answer carry it unchanged.
			body := []byte(`{"call_id":"cfc_1","response":` + string(c.Response) + `}`)
			for _, m := range []proto.Message{&sharkfinv1.RespondCardFunctionRequest{}, &sharkfinv1.CallCardFunctionResponse{}} {
				if err := wire.Unmarshal(body, m); err != nil {
					t.Fatal(err)
				}
				checkSameJSON(t, m, body)
			}
		})
	}
	for _, c := range v.InvalidResponses {
		t.Run("refuses "+c.ID, func(t *testing.T) {
			if msg, err := readFunctionResponse(c.Response, calledID(c.CallID)); err == nil {
				t.Errorf("accepted: %v", msg)
			}
		})
	}
}

// A function that returns void answers null. That must stay apart from no value.
func TestCardFunctionNullValueIsAValue(t *testing.T) {
	write := func(r *sharkfinv1.FunctionResponse) string {
		t.Helper()
		raw, err := wire.Marshal(r)
		if err != nil {
			t.Fatal(err)
		}
		return string(raw)
	}
	void := &sharkfinv1.FunctionResponse{FunctionCallId: proto.String("fc-1"), Result: &sharkfinv1.FunctionResponse_Value{Value: structpb.NewNullValue()}}
	if got, want := write(void), `{"functionCallId":"fc-1","value":null}`; got != want {
		t.Errorf("null: got %s, want %s", got, want)
	}
	if got, want := write(&sharkfinv1.FunctionResponse{FunctionCallId: proto.String("fc-1")}), `{"functionCallId":"fc-1"}`; got != want {
		t.Errorf("absent: got %s, want %s", got, want)
	}
	back := &sharkfinv1.FunctionResponse{}
	if err := wire.Unmarshal([]byte(write(void)), back); err != nil {
		t.Fatal(err)
	}
	if _, isNull := back.GetValue().GetKind().(*structpb.Value_NullValue); !isNull || !proto.Equal(back, void) {
		t.Errorf("read back as %v", back)
	}
}

// Both refusals are 409, so a client tells them apart by `code`.
func TestCardFunctionRefusals(t *testing.T) {
	codes := map[string]bool{}
	for _, c := range loadCardFunctionVectors(t).Refusals {
		t.Run(c.ID, func(t *testing.T) {
			if c.Status != 409 {
				t.Errorf("status %d", c.Status)
			}
			conflict := &sharkfinv1.CardFunctionCallConflict{}
			if err := wire.Unmarshal(c.Body, conflict); err != nil {
				t.Fatal(err)
			}
			var m proto.Message = &sharkfinv1.StaleCardError{}
			if conflict.GetCode() != "" {
				m = &sharkfinv1.CardFunctionCallConflict{}
				codes[conflict.GetCode()] = true
			}
			if got := string(m.ProtoReflect().Descriptor().Name()); got != c.Message {
				t.Fatalf("read as %s, want %s", got, c.Message)
			}
			if err := protojson.Unmarshal(c.Body, m); err != nil {
				t.Fatal(err)
			}
			checkSameJSON(t, m, c.Body)
		})
	}
	if want := map[string]bool{"call_pending": true, "call_finished": true, "request_id_reused": true}; !reflect.DeepEqual(codes, want) {
		t.Errorf("codes %v, want %v", codes, want)
	}
}

func TestCardFunctionFrames(t *testing.T) {
	messages := map[string]proto.Message{}
	for _, m := range []proto.Message{
		&sharkfinv1.SetCardFunctionHandlerRequest{}, &sharkfinv1.SetCardFunctionHandlerResponse{},
		&sharkfinv1.CallCardFunctionRequest{}, &sharkfinv1.CallCardFunctionResponse{},
		&sharkfinv1.RespondCardFunctionRequest{}, &sharkfinv1.RespondCardFunctionResponse{},
		&sharkfinv1.CardFunctionCalled{}, &sharkfinv1.CardFunctionCallConflict{}, &sharkfinv1.StaleCardError{},
	} {
		messages[string(m.ProtoReflect().Descriptor().Name())] = m
	}
	seen := map[string]bool{}
	for _, c := range loadCardFunctionVectors(t).Frames {
		t.Run(c.ID, func(t *testing.T) {
			frame := &sharkfinv1.SocketFrame{}
			if err := protojson.Unmarshal(c.Frame, frame); err != nil {
				t.Fatal(err)
			}
			checkSameJSON(t, frame, c.Frame)

			var data struct {
				D json.RawMessage `json:"d"`
			}
			if err := json.Unmarshal(c.Frame, &data); err != nil {
				t.Fatal(err)
			}
			kind, ok := messages[c.Message]
			if !ok {
				t.Fatalf("unknown message %s", c.Message)
			}
			seen[c.Message] = true
			m := kind.ProtoReflect().New().Interface()
			if err := protojson.Unmarshal(data.D, m); err != nil {
				t.Fatal(err)
			}
			checkSameJSON(t, m, data.D)
			if event, ok := m.(*sharkfinv1.CardFunctionCalled); ok {
				for i := range event.ProtoReflect().Descriptor().Fields().Len() {
					if f := event.ProtoReflect().Descriptor().Fields().Get(i); !event.ProtoReflect().Has(f) {
						t.Errorf("the event has no %s", f.Name())
					}
				}
			}
		})
	}
	for name := range messages {
		if !seen[name] {
			t.Errorf("no frame with %s", name)
		}
	}
}
