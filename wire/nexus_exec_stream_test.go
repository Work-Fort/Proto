package wire_test

import (
	"bytes"
	"encoding/hex"
	"encoding/json"
	"os"
	"slices"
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
		ID        string   `json:"id"`
		Cancelled bool     `json:"cancelled"`
		Messages  []string `json:"messages"`
		Valid     bool     `json:"valid"`
		Success   bool     `json:"success"`
		Error     string   `json:"error"`
	} `json:"outcomes"`
	Configs []struct {
		ID     string `json:"id"`
		Type   string `json:"type"`
		Limits struct {
			MaxInputBytes   int64 `json:"max_input_bytes,string"`
			MaxOutputBytes  int64 `json:"max_output_bytes,string"`
			MaxMessageBytes int64 `json:"max_message_bytes,string"`
		} `json:"limits"`
		Refused bool            `json:"refused"`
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

// The defaults of ExecConfig, as config_api.proto documents them.
const (
	defaultExecInputBytes   = 1 << 30
	defaultExecOutputBytes  = 1 << 30
	defaultExecMessageBytes = 4 << 20
)

// execStreamError is the code that a sequence from the caller is rejected with,
// as vm_api.proto documents it, or "".
func execStreamError(messages []*nexusv1.ExecStreamClientMessage) string {
	started, eof, cancelled := false, false, false
	for _, m := range messages {
		if cancelled {
			return "protocol_error"
		}
		if start := m.GetStart(); start != nil {
			if started {
				return "protocol_error"
			}
			if len(start.GetCmd()) == 0 || start.GetTimeoutSec() < 0 ||
				start.GetMaxOutputBytes() < 0 || start.GetMaxOutputBytes() > defaultExecOutputBytes {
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
			cancelled = true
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
// whether the call is a success, so that the caller may use the output as a
// complete artifact. A cancel wins against any exit.
func execStreamOutcome(messages []*nexusv1.ExecStreamServerMessage, cancelled bool) (valid, success bool) {
	for i, m := range messages {
		if m.GetExit() == nil && m.GetError() == nil {
			continue
		}
		if i != len(messages)-1 {
			return false, false
		}
		exit := m.GetExit()
		return true, !cancelled && exit != nil && exit.GetExitCode() == 0 && !exit.GetTimedOut() && !exit.GetTruncated()
	}
	return false, false
}

var execStreamCodes = []string{
	"invalid_argument", "not_found", "failed_precondition", "input_limit_exceeded",
	"message_too_large", "protocol_error", "internal",
}

// execStreamCode is the code of a terminal error as a caller treats it, or "".
func execStreamCode(messages []*nexusv1.ExecStreamServerMessage) string {
	for _, m := range messages {
		if e := m.GetError(); e != nil {
			if slices.Contains(execStreamCodes, e.GetCode()) {
				return e.GetCode()
			}
			return "internal"
		}
	}
	return ""
}

func TestExecStreamOutcomes(t *testing.T) {
	v := loadExecStreamVectors(t)
	byID := decodeExecStream[*nexusv1.ExecStreamServerMessage](t, v.ServerMessages)
	for _, o := range v.Outcomes {
		t.Run(o.ID, func(t *testing.T) {
			messages := pickExecStream(t, byID, o.Messages)
			valid, success := execStreamOutcome(messages, o.Cancelled)
			if valid != o.Valid || success != o.Success {
				t.Errorf("valid %v, success %v; want %v, %v", valid, success, o.Valid, o.Success)
			}
			if got := execStreamCode(messages); valid && got != o.Error {
				t.Errorf("error %q, want %q", got, o.Error)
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
	for _, code := range execStreamCodes {
		if !codes[code] {
			t.Errorf("no vector for the error code %s", code)
		}
	}
}

func TestExecConfig(t *testing.T) {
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
			if exec == nil {
				exec = &nexusv1.ExecConfig{}
			}
			refused := false
			for _, l := range []struct {
				name      string
				set       *int64
				def, want int64
			}{
				{"max_input_bytes", exec.MaxInputBytes, defaultExecInputBytes, v.Limits.MaxInputBytes},
				{"max_output_bytes", exec.MaxOutputBytes, defaultExecOutputBytes, v.Limits.MaxOutputBytes},
				{"max_message_bytes", exec.MaxMessageBytes, defaultExecMessageBytes, v.Limits.MaxMessageBytes},
			} {
				// Presence decides, not the value: a 0 that is set is refused.
				limit := l.def
				if l.set != nil {
					limit = *l.set
				}
				if limit <= 0 {
					refused = true
				}
				if !v.Refused && limit != l.want {
					t.Errorf("%s is %d, want %d", l.name, limit, l.want)
				}
			}
			if refused != v.Refused {
				t.Errorf("refused %v, want %v", refused, v.Refused)
			}
		})
	}
}
