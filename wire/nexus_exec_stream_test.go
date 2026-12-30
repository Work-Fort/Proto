package wire_test

import (
	"bytes"
	"encoding/hex"
	"encoding/json"
	"os"
	"testing"

	"google.golang.org/protobuf/proto"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type execStreamMessage struct {
	ID        string          `json:"id"`
	Body      json.RawMessage `json:"body"`
	BinaryHex string          `json:"binary_hex"`
}

type execStreamVectors struct {
	ClientMessages  []execStreamMessage `json:"client_messages"`
	ServerMessages  []execStreamMessage `json:"server_messages"`
	ClientSequences []struct {
		ID       string   `json:"id"`
		Messages []string `json:"messages"`
		Error    string   `json:"error"`
	} `json:"client_sequences"`
	Outcomes []struct {
		ID       string   `json:"id"`
		Messages []string `json:"messages"`
		Valid    bool     `json:"valid"`
		Usable   bool     `json:"usable"`
	} `json:"outcomes"`
	Configs []struct {
		ID     string `json:"id"`
		Type   string `json:"type"`
		Limits struct {
			MaxInputBytes   int64 `json:"max_input_bytes,string"`
			MaxOutputBytes  int64 `json:"max_output_bytes,string"`
			MaxMessageBytes int64 `json:"max_message_bytes,string"`
		} `json:"limits"`
		Body    json.RawMessage `json:"body"`
		Written json.RawMessage `json:"written"`
	} `json:"configs"`
}

func loadExecStreamVectors(t *testing.T) execStreamVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/nexus_exec_stream.json")
	if err != nil {
		t.Fatal(err)
	}
	var v execStreamVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.ClientMessages) == 0 || len(v.ServerMessages) == 0 || len(v.ClientSequences) == 0 || len(v.Outcomes) == 0 || len(v.Configs) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// decodeExecStream reads the binary form of each message into a new T, by ID.
func decodeExecStream[T proto.Message](t *testing.T, messages []execStreamMessage) map[string]T {
	t.Helper()
	out := map[string]T{}
	for _, v := range messages {
		raw, err := hex.DecodeString(v.BinaryHex)
		if err != nil {
			t.Fatalf("%s: %v", v.ID, err)
		}
		var zero T
		m := zero.ProtoReflect().New().Interface().(T)
		if err := proto.Unmarshal(raw, m); err != nil {
			t.Fatalf("%s: %v", v.ID, err)
		}
		if _, ok := out[v.ID]; ok {
			t.Fatalf("%s is there twice", v.ID)
		}
		out[v.ID] = m
	}
	return out
}

func checkExecStreamBinary[T proto.Message](t *testing.T, typ string, messages []execStreamMessage) {
	t.Helper()
	decoded := decodeExecStream[T](t, messages)
	for _, v := range messages {
		t.Run(v.ID, func(t *testing.T) {
			want := decodeStrict(t, typ, v.Body)
			checkBinary(t, want)
			if got := decoded[v.ID]; !proto.Equal(got, want) {
				t.Errorf("binary_hex is %v, want %v", got, want)
			}
			raw, err := proto.MarshalOptions{Deterministic: true}.Marshal(want)
			if err != nil {
				t.Fatal(err)
			}
			if got := hex.EncodeToString(raw); got != v.BinaryHex {
				t.Errorf("written as %s, want %s", got, v.BinaryHex)
			}
		})
	}
}

func TestExecStreamClientMessages(t *testing.T) {
	v := loadExecStreamVectors(t)
	checkExecStreamBinary[*nexusv1.ExecStreamClientMessage](t, "workfort.nexus.v1.ExecStreamClientMessage", v.ClientMessages)
}

func TestExecStreamServerMessages(t *testing.T) {
	v := loadExecStreamVectors(t)
	checkExecStreamBinary[*nexusv1.ExecStreamServerMessage](t, "workfort.nexus.v1.ExecStreamServerMessage", v.ServerMessages)
}

func allBytes() []byte {
	b := make([]byte, 256)
	for i := range b {
		b[i] = byte(i)
	}
	return b
}

func TestExecStreamRawBytes(t *testing.T) {
	v := loadExecStreamVectors(t)
	client := decodeExecStream[*nexusv1.ExecStreamClientMessage](t, v.ClientMessages)
	server := decodeExecStream[*nexusv1.ExecStreamServerMessage](t, v.ServerMessages)
	notUTF8 := []byte{0x00, 0xff, 0xfe, 0x80, 0xc3, 0x28, 0x0a, 0x0d}
	for id, c := range map[string]struct{ got, want []byte }{
		"stdin-raw":        {client["stdin-raw"].GetStdin(), notUTF8},
		"stdin-all-bytes":  {client["stdin-all-bytes"].GetStdin(), allBytes()},
		"stdout-raw":       {server["stdout-raw"].GetStdout(), notUTF8},
		"stdout-all-bytes": {server["stdout-all-bytes"].GetStdout(), allBytes()},
		"stderr-raw":       {server["stderr-raw"].GetStderr(), notUTF8},
		"stderr-all-bytes": {server["stderr-all-bytes"].GetStderr(), allBytes()},
	} {
		if !bytes.Equal(c.got, c.want) {
			t.Errorf("%s: got %x, want %x", id, c.got, c.want)
		}
	}
}

// execStreamError is the code that a sequence from the caller is rejected with,
// as vm_api.proto documents it, or "".
func execStreamError(messages []*nexusv1.ExecStreamClientMessage) string {
	started, eof := false, false
	for _, m := range messages {
		if start := m.GetStart(); start != nil {
			if started {
				return "protocol_error"
			}
			if len(start.GetCmd()) == 0 {
				return "invalid_argument"
			}
			started, eof = true, start.GetStdinEof()
			continue
		}
		if !started {
			return "protocol_error"
		}
		switch p := m.GetPayload().(type) {
		case *nexusv1.ExecStreamClientMessage_Stdin:
			if eof {
				return "protocol_error"
			}
		case *nexusv1.ExecStreamClientMessage_StdinEof:
			if eof || !p.StdinEof {
				return "protocol_error"
			}
			eof = true
		case *nexusv1.ExecStreamClientMessage_Cancel:
			if !p.Cancel {
				return "protocol_error"
			}
		default:
			return "protocol_error"
		}
	}
	return ""
}

func TestExecStreamClientSequences(t *testing.T) {
	v := loadExecStreamVectors(t)
	byID := decodeExecStream[*nexusv1.ExecStreamClientMessage](t, v.ClientMessages)
	for _, s := range v.ClientSequences {
		t.Run(s.ID, func(t *testing.T) {
			messages := pickExecStream(t, byID, s.Messages)
			if got := execStreamError(messages); got != s.Error {
				t.Errorf("error %q, want %q", got, s.Error)
			}
			// Only the last message is the reason.
			if got := execStreamError(messages[:len(messages)-1]); got != "" {
				t.Errorf("already rejected with %q before the last message", got)
			}
		})
	}
}

// execStreamOutcome is whether the messages from Nexus are complete, and
// whether the caller may use the output.
func execStreamOutcome(messages []*nexusv1.ExecStreamServerMessage) (valid, usable bool) {
	for i, m := range messages {
		if m.GetExit() == nil && m.GetError() == nil {
			continue
		}
		if i != len(messages)-1 {
			return false, false
		}
		exit := m.GetExit()
		return true, exit != nil && exit.GetExitCode() == 0 && !exit.GetTimedOut() && !exit.GetTruncated()
	}
	return false, false
}

func TestExecStreamOutcomes(t *testing.T) {
	v := loadExecStreamVectors(t)
	byID := decodeExecStream[*nexusv1.ExecStreamServerMessage](t, v.ServerMessages)
	for _, o := range v.Outcomes {
		t.Run(o.ID, func(t *testing.T) {
			valid, usable := execStreamOutcome(pickExecStream(t, byID, o.Messages))
			if valid != o.Valid || usable != o.Usable {
				t.Errorf("valid %v, usable %v; want %v, %v", valid, usable, o.Valid, o.Usable)
			}
		})
	}
}

func pickExecStream[T proto.Message](t *testing.T, byID map[string]T, ids []string) []T {
	t.Helper()
	var out []T
	for _, id := range ids {
		m, ok := byID[id]
		if !ok {
			t.Fatalf("no message %q", id)
		}
		out = append(out, m)
	}
	return out
}

func TestExecStreamCoverage(t *testing.T) {
	v := loadExecStreamVectors(t)
	seen := map[string]bool{}
	codes := map[string]bool{}
	note := func(m proto.Message) {
		r := m.ProtoReflect()
		if fd := r.WhichOneof(r.Descriptor().Oneofs().ByName("payload")); fd != nil {
			seen[string(fd.FullName())] = true
		}
	}
	for _, m := range decodeExecStream[*nexusv1.ExecStreamClientMessage](t, v.ClientMessages) {
		note(m)
	}
	for _, m := range decodeExecStream[*nexusv1.ExecStreamServerMessage](t, v.ServerMessages) {
		note(m)
		if e := m.GetError(); e != nil {
			codes[e.GetCode()] = true
		}
	}
	for _, m := range []proto.Message{&nexusv1.ExecStreamClientMessage{}, &nexusv1.ExecStreamServerMessage{}} {
		fields := m.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			if name := string(fields.Get(i).FullName()); !seen[name] {
				t.Errorf("no vector for %s", name)
			}
		}
	}
	for _, code := range []string{
		"invalid_argument", "not_found", "failed_precondition", "input_limit_exceeded",
		"message_too_large", "protocol_error", "internal",
	} {
		if !codes[code] {
			t.Errorf("no vector for the error code %s", code)
		}
	}
}

func TestExecConfig(t *testing.T) {
	limit := func(set, def int64) int64 {
		if set == 0 {
			return def
		}
		return set
	}
	for _, v := range loadExecStreamVectors(t).Configs {
		t.Run(v.ID, func(t *testing.T) {
			written := v.Written
			if written == nil {
				written = v.Body
			}
			want := decodeStrict(t, v.Type, written)
			checkBinary(t, want)
			got := want.ProtoReflect().New().Interface()
			if err := wire.Unmarshal(v.Body, got); err != nil {
				t.Fatal(err)
			}
			if !proto.Equal(got, want) {
				t.Errorf("got %v, want %v", got, want)
			}
			var exec *nexusv1.ExecConfig
			switch m := got.(type) {
			case *nexusv1.ExecConfig:
				exec = m
			case *nexusv1.NexusConfig:
				exec = m.GetExec()
			case *nexusv1.ImportNexusConfigRequest:
				exec = m.GetExec()
			case *nexusv1.ImportNexusConfigResponse:
				exec = m.GetConfig().GetExec()
			default:
				t.Fatalf("unexpected type %s", v.Type)
			}
			if got := limit(exec.GetMaxInputBytes(), 1<<30); got != v.Limits.MaxInputBytes {
				t.Errorf("max_input_bytes is %d, want %d", got, v.Limits.MaxInputBytes)
			}
			if got := limit(exec.GetMaxOutputBytes(), 1<<30); got != v.Limits.MaxOutputBytes {
				t.Errorf("max_output_bytes is %d, want %d", got, v.Limits.MaxOutputBytes)
			}
			if got := limit(exec.GetMaxMessageBytes(), 4<<20); got != v.Limits.MaxMessageBytes {
				t.Errorf("max_message_bytes is %d, want %d", got, v.Limits.MaxMessageBytes)
			}
		})
	}
}
