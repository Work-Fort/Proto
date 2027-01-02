package wire_test

import (
	"encoding/base64"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	scopev1 "github.com/Work-Fort/Proto/gen/go/workfort/scope/v1"
)

// The limits at the top of shell_bridge.proto.
const (
	shellHelloFrame    = 16 << 10
	shellRequestFrame  = 256 << 10
	shellRequestFrame2 = 1280 << 10 // in version 2
	shellResponseFrame = 1 << 20
	shellOutputChunk   = 512 << 10
	shellRequestID     = 128
	shellSudoArgv      = 64 << 10
	shellSudoScript    = 1 << 20
	shellSudoReason    = 1 << 10
	shellSudoCwd       = 4096
	shellErrorReason   = 1024
)

const (
	shellInvalid   = scopev1.ShellErrorCode_SHELL_ERROR_CODE_INVALID_REQUEST
	shellTooLarge  = scopev1.ShellErrorCode_SHELL_ERROR_CODE_FRAME_TOO_LARGE
	shellStale     = scopev1.ShellErrorCode_SHELL_ERROR_CODE_STALE_SESSION_GENERATION
	shellClosed    = scopev1.ShellErrorCode_SHELL_ERROR_CODE_TARGET_CLOSED
	shellCancelled = scopev1.ShellErrorCode_SHELL_ERROR_CODE_CANCELLED
	shellQueueFull = scopev1.ShellErrorCode_SHELL_ERROR_CODE_QUEUE_FULL
	shellDenied    = scopev1.ShellErrorCode_SHELL_ERROR_CODE_CAPABILITY_DENIED
	shellLimited   = scopev1.ShellErrorCode_SHELL_ERROR_CODE_SUDO_RATE_LIMITED
	shellNotFound  = scopev1.ShellErrorCode_SHELL_ERROR_CODE_SUDO_NOT_FOUND

	shellExec = scopev1.ShellCapability_SHELL_CAPABILITY_EXEC
	shellSudo = scopev1.ShellCapability_SHELL_CAPABILITY_SUDO

	sudoPending   = scopev1.SudoRequestState_SUDO_REQUEST_STATE_PENDING
	sudoApproved  = scopev1.SudoRequestState_SUDO_REQUEST_STATE_APPROVED
	sudoRunning   = scopev1.SudoRequestState_SUDO_REQUEST_STATE_RUNNING
	sudoCancelled = scopev1.SudoRequestState_SUDO_REQUEST_STATE_CANCELLED
)

// shellVectors are the vectors of one protocol version.
type shellVectors struct {
	Version uint32         `json:"version"`
	Limits  map[string]int `json:"limits"`
	Hellos  []struct {
		bridgeBody
		Accepted bool           `json:"accepted"`
		V1Client bool           `json:"v1_client"`
		Limits   map[string]int `json:"limits"`
	} `json:"hellos"`
	Requests  []bridgeBody `json:"requests"`
	Responses []struct {
		bridgeBody
		Terminal bool   `json:"terminal"`
		Effects  string `json:"effects"`
	} `json:"responses"`
	RequestChecks []struct {
		bridgeBody
		Capabilities []string `json:"capabilities"`
		Code         string   `json:"code"`
	} `json:"request_checks"`
	Framing []struct {
		ID         string   `json:"id"`
		Frame      string   `json:"frame"`
		Reads      []string `json:"reads"`
		Messages   []string `json:"messages"`
		Error      string   `json:"error"`
		Incomplete bool     `json:"incomplete"`
	} `json:"framing"`
	Outputs []struct {
		ID        string            `json:"id"`
		MaxChunk  int               `json:"max_output_chunk_bytes"`
		Chunks    []json.RawMessage `json:"chunks"`
		Result    string            `json:"result"`
		StdoutHex string            `json:"stdout_hex"`
		StderrHex string            `json:"stderr_hex"`
	} `json:"outputs"`
	Sessions []struct {
		ID         string `json:"id"`
		MaxWaiting int    `json:"max_waiting"`
		Steps      []struct {
			Op                string            `json:"op"`
			SessionGeneration uint64            `json:"session_generation,string"`
			Agent             string            `json:"agent"`
			Capabilities      []string          `json:"capabilities"`
			ID                string            `json:"id"`
			State             string            `json:"state"`
			Request           json.RawMessage   `json:"request"`
			Error             string            `json:"error"`
			Stream            string            `json:"stream"`
			Data              string            `json:"data"`
			Result            json.RawMessage   `json:"result"`
			Sends             []json.RawMessage `json:"sends"`
		} `json:"steps"`
		Started []string `json:"started"`
		Open    bool     `json:"open"`
	} `json:"sessions"`
	UnknownValues []struct {
		ID        string          `json:"id"`
		Type      string          `json:"type"`
		JSON      json.RawMessage `json:"json"`
		BinaryHex string          `json:"binary_hex"`
		Effects   string          `json:"effects"`
		Code      string          `json:"code"`
	} `json:"unknown_values"`
	Fields              map[string][]string `json:"fields"`
	Enums               map[string][]string `json:"enums"`
	ForbiddenNames      string              `json:"forbidden_names"`
	ForbiddenExceptions []string            `json:"forbidden_exceptions"`
}

// shellVersions runs a test on the vectors of each version.
func shellVersions(t *testing.T, test func(t *testing.T, v shellVectors)) {
	t.Helper()
	for version := uint32(1); version <= 2; version++ {
		t.Run(fmt.Sprintf("v%d", version), func(t *testing.T) { test(t, loadShellVectors(t, version)) })
	}
}

func loadShellVectors(t *testing.T, version uint32) shellVectors {
	t.Helper()
	raw, err := os.ReadFile(fmt.Sprintf("../contract-tests/scope_shell_bridge_v%d.json", version))
	if err != nil {
		t.Fatal(err)
	}
	var v shellVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"hellos": len(v.Hellos), "requests": len(v.Requests), "responses": len(v.Responses),
		"request_checks": len(v.RequestChecks), "framing": len(v.Framing),
		"sessions": len(v.Sessions), "unknown_values": len(v.UnknownValues), "fields": len(v.Fields), "enums": len(v.Enums),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	if v.Version != version || version == 1 && len(v.Outputs) == 0 {
		t.Fatalf("version %d with %d outputs, want version %d", v.Version, len(v.Outputs), version)
	}
	return v
}

// shellRights is what a session allows.
type shellRights struct {
	capabilities                  []scopev1.ShellCapability
	command, argv, script, reason int
}

// shellAll are the rights with the highest limits.
func shellAll(capabilities ...scopev1.ShellCapability) shellRights {
	return shellRights{capabilities, shellRequestFrame, shellSudoArgv, shellSudoScript, shellSudoReason}
}

func shellCapabilities(t *testing.T, names []string, otherwise ...scopev1.ShellCapability) []scopev1.ShellCapability {
	t.Helper()
	if names == nil {
		return otherwise
	}
	got := []scopev1.ShellCapability{}
	for _, name := range names {
		n, ok := scopev1.ShellCapability_value[name]
		if !ok {
			t.Fatalf("no capability %s", name)
		}
		got = append(got, scopev1.ShellCapability(n))
	}
	return got
}

func shellCode(t *testing.T, name string) scopev1.ShellErrorCode {
	t.Helper()
	n, ok := scopev1.ShellErrorCode_value[name]
	if !ok && name != "" {
		t.Fatalf("no error code %s", name)
	}
	return scopev1.ShellErrorCode(n)
}

// shellReaderError is the shell code for what bridgeReader refused. The framing is
// the same as for the browser, but the codes have other numbers.
func shellReaderError(r *bridgeReader) scopev1.ShellErrorCode {
	switch r.failed {
	case 0:
		return 0
	case bridgeTooLarge:
		return shellTooLarge
	}
	return shellInvalid
}

func TestScopeShellBridgeFraming(t *testing.T) { shellVersions(t, testShellFraming) }

func testShellFraming(t *testing.T, v shellVectors) {
	limits := map[string]uint32{"hello": shellHelloFrame, "request": shellRequestFrame, "response": shellResponseFrame}
	if v.Version == 2 {
		limits["request"] = shellRequestFrame2
	}
	for _, c := range v.Framing {
		whole := unhex(t, strings.Join(c.Reads, ""))
		var reads, single [][]byte
		for _, r := range c.Reads {
			reads = append(reads, unhex(t, r))
		}
		for i := range whole {
			single = append(single, whole[i:i+1])
		}
		for name, reads := range map[string][][]byte{"as given": reads, "byte by byte": single, "at once": {whole}} {
			t.Run(c.ID+", "+name, func(t *testing.T) {
				if limits[c.Frame] == 0 {
					t.Fatalf("unknown frame %q", c.Frame)
				}
				r := &bridgeReader{limit: limits[c.Frame]}
				got := []string{}
				for _, p := range reads {
					for _, m := range r.read(p) {
						got = append(got, hex.EncodeToString(m))
					}
				}
				if !slices.Equal(got, c.Messages) || r.incomplete() != c.Incomplete {
					t.Errorf("messages %v, incomplete %v; want %v, %v", got, r.incomplete(), c.Messages, c.Incomplete)
				}
				if got, want := shellReaderError(r), shellCode(t, c.Error); got != want {
					t.Errorf("error %v, want %v", got, want)
				}
				if c.Error != "" && len(r.allocs) != len(c.Messages) {
					t.Errorf("allocated %v for %d messages", r.allocs, len(c.Messages))
				}
			})
		}
	}
	for name, limit := range limits {
		r := &bridgeReader{limit: limit}
		if got := r.read(bridgeFrame(make([]byte, limit))); len(got) != 1 || r.failed != 0 {
			t.Errorf("%s: refused a frame at the limit", name)
		}
		r = &bridgeReader{limit: limit}
		if got := r.read(bridgeFrame(make([]byte, limit+1))); len(got) != 0 || shellReaderError(r) != shellTooLarge || len(r.allocs) != 0 {
			t.Errorf("%s: accepted a frame over the limit", name)
		}
	}
}

func TestScopeShellBridgeLimits(t *testing.T) {
	want := map[string]int{
		"hello_frame": shellHelloFrame, "request_frame": shellRequestFrame, "response_frame": shellResponseFrame,
		"output_chunk": shellOutputChunk, "request_id": shellRequestID,
	}
	if got := loadShellVectors(t, 1).Limits; !reflect.DeepEqual(got, want) {
		t.Errorf("limits %v, want %v", got, want)
	}
	want["request_frame"] = shellRequestFrame2
	want["sudo_argv"], want["sudo_script"], want["sudo_reason"] = shellSudoArgv, shellSudoScript, shellSudoReason
	want["sudo_cwd"], want["sudo_error_reason"] = shellSudoCwd, shellErrorReason
	if got := loadShellVectors(t, 2).Limits; !reflect.DeepEqual(got, want) {
		t.Errorf("limits of version 2 %v, want %v", got, want)
	}
	// Empty arguments take the most room in the message for their size in argv.
	for name, argv := range map[string][]string{
		"one long argument": {strings.Repeat("a", shellSudoArgv-1)}, "empty arguments": make([]string, shellSudoArgv),
	} {
		submit := &scopev1.ShellBridgeRequest{
			RequestId: strings.Repeat("a", shellRequestID), SessionGeneration: 1<<64 - 1,
			Payload: &scopev1.ShellBridgeRequest_SudoSubmit{SudoSubmit: &scopev1.SudoSubmitRequest{
				Argv: argv, Cwd: "/" + strings.Repeat("a", shellSudoCwd-1),
				Script: proto.String("#!" + strings.Repeat("a", shellSudoScript-2)), Reason: proto.String(strings.Repeat("a", shellSudoReason)),
			}},
		}
		if code := shellRequestProblem(submit, 1<<64-1, shellAll(shellSudo)); code != 0 {
			t.Errorf("%s: the largest sudo_submit is refused with %v", name, code)
		}
		if n := proto.Size(submit); n > shellRequestFrame2 || n <= shellRequestFrame {
			t.Errorf("%s: the largest sudo_submit makes a message of %d bytes", name, n)
		}
	}
	full := &scopev1.ShellBridgeResponse{
		RequestId: strings.Repeat("a", shellRequestID), SessionGeneration: 1<<64 - 1,
		Payload: &scopev1.ShellBridgeResponse_Output{Output: &scopev1.ShellOutputChunk{
			Stream: scopev1.ShellOutputStream_SHELL_OUTPUT_STREAM_STDERR, Data: make([]byte, shellOutputChunk), Seq: 1<<64 - 1,
		}},
	}
	if n := proto.Size(full); n > shellResponseFrame {
		t.Errorf("the largest chunk makes a message of %d bytes", n)
	}
}

func shellDialect(d string) bool {
	distro, wsl := strings.CutPrefix(d, "wsl:")
	return d == "posix" || d == "powershell" || wsl && distro != ""
}

// shellHelloLimits are the limits after a hello, or nil when a client that knows the
// versions up to the given one refuses it.
func shellHelloLimits(h *scopev1.ShellBridgeHello, known uint32) map[string]int {
	version := h.GetProtocolVersion()
	if version == 0 || version > known || h.GetSessionGeneration() == 0 || h.GetMaxFrameBytes() == 0 || h.GetMaxOutputChunkBytes() == 0 {
		return nil
	}
	exec := slices.Contains(h.GetCapabilities().GetCapabilities(), shellExec)
	sudo := version >= 2 && slices.Contains(h.GetCapabilities().GetCapabilities(), shellSudo)
	if !exec && !sudo {
		return nil
	}
	request := uint32(shellRequestFrame)
	if version >= 2 {
		request = shellRequestFrame2
	}
	request = min(request, h.GetMaxFrameBytes())
	limits := map[string]int{
		"request":      int(request),
		"response":     int(min(shellResponseFrame, h.GetMaxFrameBytes())),
		"output_chunk": int(min(shellOutputChunk, h.GetMaxOutputChunkBytes())),
	}
	if exec != shellDialect(h.GetDialect()) || exec != (h.GetMaxCommandBytes() != 0) || !exec && h.GetDialect() != "" {
		return nil
	}
	if exec {
		limits["command"] = int(min(request, h.GetMaxCommandBytes()))
	}
	if version == 1 {
		return limits
	}
	for name, l := range map[string]struct{ most, got uint32 }{
		"sudo_argv":   {shellSudoArgv, h.GetMaxSudoArgvBytes()},
		"sudo_script": {shellSudoScript, h.GetMaxSudoScriptBytes()},
		"sudo_reason": {shellSudoReason, h.GetMaxSudoReasonBytes()},
	} {
		if sudo != (l.got != 0) {
			return nil
		}
		if sudo {
			limits[name] = int(min(l.most, l.got))
		}
	}
	return limits
}

func TestScopeShellBridgeHellos(t *testing.T) { shellVersions(t, testShellHellos) }

func testShellHellos(t *testing.T, v shellVectors) {
	for _, c := range v.Hellos {
		t.Run(c.ID, func(t *testing.T) {
			h := decodeStrict(t, "workfort.scope.v1.ShellBridgeHello", c.Body).(*scopev1.ShellBridgeHello)
			checkBridgeBinary(t, h, c.BinaryHex)
			got := shellHelloLimits(h, v.Version)
			if (got != nil) != c.Accepted || !reflect.DeepEqual(got, c.Limits) {
				t.Errorf("limits %v, want %v", got, c.Limits)
			}
			if v.Version == 1 && h.GetProtocolVersion() != 2 && !reflect.DeepEqual(shellHelloLimits(h, 2), got) {
				t.Errorf("limits %v for a client of version 2, want %v", shellHelloLimits(h, 2), got)
			}
			if v.Version == 2 && (shellHelloLimits(h, 1) != nil) != c.V1Client {
				t.Errorf("a client of version 1 accepts it: %v, want %v", !c.V1Client, c.V1Client)
			}
		})
	}
}

// shellEffects is what a client knows after a response.
func shellEffects(r *scopev1.ShellBridgeResponse) string {
	switch x := r.GetPayload().(type) {
	case *scopev1.ShellBridgeResponse_Output:
		return "pending"
	case *scopev1.ShellBridgeResponse_ExecResult:
		e := x.ExecResult
		if e.ExitCode != nil && e.GetExitCode() == 0 && !e.GetTimedOut() && !e.GetCancelled() {
			return "succeeded"
		}
		return "failed"
	case *scopev1.ShellBridgeResponse_Error:
		if x.Error.GetNotExecuted() {
			return "none"
		}
		return "unknown"
	case *scopev1.ShellBridgeResponse_Capabilities:
		return "answered"
	case *scopev1.ShellBridgeResponse_SudoOutputResult:
		return "answered"
	case *scopev1.ShellBridgeResponse_SudoSubmitResult:
		return sudoEffects(x.SudoSubmitResult.GetState())
	case *scopev1.ShellBridgeResponse_SudoStatusResult:
		return sudoEffects(x.SudoStatusResult.GetState())
	case *scopev1.ShellBridgeResponse_SudoCancelResult:
		return sudoEffects(x.SudoCancelResult.GetState())
	case *scopev1.ShellBridgeResponse_CancelResult:
		if _, known := scopev1.ShellCancelOutcome_name[int32(x.CancelResult.GetOutcome())]; known {
			return "answered"
		}
	}
	return "unknown"
}

func sudoEffects(state scopev1.SudoRequestState) string {
	if _, known := scopev1.SudoRequestState_name[int32(state)]; known && state != 0 {
		return "answered"
	}
	return "unknown"
}

// shellNeeds is the capability that a request needs. 0: none.
func shellNeeds(r *scopev1.ShellBridgeRequest) scopev1.ShellCapability {
	switch r.GetPayload().(type) {
	case *scopev1.ShellBridgeRequest_Exec:
		return shellExec
	case *scopev1.ShellBridgeRequest_SudoSubmit, *scopev1.ShellBridgeRequest_SudoStatus,
		*scopev1.ShellBridgeRequest_SudoOutput, *scopev1.ShellBridgeRequest_SudoCancel:
		return shellSudo
	}
	return 0
}

func sudoSubmitValid(s *scopev1.SudoSubmitRequest, rights shellRights) bool {
	size := 0
	for _, a := range s.GetArgv() {
		size += len(a) + 1
	}
	if s.Script == nil && (len(s.GetArgv()) == 0 || s.GetArgv()[0] == "") || s.Script != nil && !strings.HasPrefix(s.GetScript(), "#!") {
		return false
	}
	text := strings.Join(s.GetArgv(), "") + s.GetCwd() + s.GetScript() + s.GetReason()
	return size <= rights.argv && len(s.GetScript()) <= rights.script && len(s.GetReason()) <= rights.reason &&
		len(s.GetCwd()) <= shellSudoCwd && (s.GetCwd() == "" || strings.HasPrefix(s.GetCwd(), "/")) && !strings.Contains(text, "\x00")
}

// shellRequestProblem is what Scope checks when a request arrives.
func shellRequestProblem(r *scopev1.ShellBridgeRequest, generation uint64, rights shellRights) scopev1.ShellErrorCode {
	if generation == 0 || r.GetSessionGeneration() != generation {
		return shellStale
	}
	if need := shellNeeds(r); need != 0 && !slices.Contains(rights.capabilities, need) {
		return shellDenied
	}
	valid := false
	switch p := r.GetPayload().(type) {
	case *scopev1.ShellBridgeRequest_GetCapabilities:
		return 0
	case *scopev1.ShellBridgeRequest_Cancel:
		if p.Cancel.GetTargetRequestId() != "" {
			return 0
		}
	case *scopev1.ShellBridgeRequest_Exec:
		e := p.Exec
		if e.GetCommand() == "" || len(e.GetCommand()) > rights.command || strings.Contains(e.GetCommand()+e.GetCwd(), "\x00") {
			return shellInvalid
		}
		for name, value := range e.GetEnv() {
			if name == "" || strings.ContainsAny(name, "=\x00") || strings.Contains(value, "\x00") {
				return shellInvalid
			}
		}
		return 0
	case *scopev1.ShellBridgeRequest_SudoSubmit:
		valid = sudoSubmitValid(p.SudoSubmit, rights)
	case *scopev1.ShellBridgeRequest_SudoStatus:
		valid = p.SudoStatus.GetRequestId() != ""
	case *scopev1.ShellBridgeRequest_SudoOutput:
		stream := p.SudoOutput.GetStream()
		valid = p.SudoOutput.GetRequestId() != "" && (stream == scopev1.ShellOutputStream_SHELL_OUTPUT_STREAM_STDOUT ||
			stream == scopev1.ShellOutputStream_SHELL_OUTPUT_STREAM_STDERR)
	case *scopev1.ShellBridgeRequest_SudoCancel:
		valid = p.SudoCancel.GetRequestId() != ""
	}
	if valid {
		return 0
	}
	return shellInvalid
}

func TestScopeShellBridgeMessages(t *testing.T) { shellVersions(t, testShellMessages) }

func testShellMessages(t *testing.T, v shellVectors) {
	requests, results := map[string]bool{}, map[string]bool{}
	for _, c := range v.Requests {
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, "workfort.scope.v1.ShellBridgeRequest", c.Body).(*scopev1.ShellBridgeRequest)
			checkBridgeBinary(t, m, c.BinaryHex)
			if code := shellRequestProblem(m, 7, shellAll(shellExec, shellSudo)); code != 0 {
				t.Errorf("refused with %v", code)
			}
			requests[fmt.Sprintf("%T", m.GetPayload())] = true
		})
	}
	codes := map[scopev1.ShellErrorCode]bool{}
	for _, c := range v.Responses {
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, "workfort.scope.v1.ShellBridgeResponse", c.Body).(*scopev1.ShellBridgeResponse)
			checkBridgeBinary(t, m, c.BinaryHex)
			if effects := shellEffects(m); effects != c.Effects || (effects != "pending") != c.Terminal {
				t.Errorf("effects %s, want %s and terminal %v", effects, c.Effects, c.Terminal)
			}
			codes[m.GetError().GetCode()] = true
			results[fmt.Sprintf("%T", m.GetPayload())] = true
		})
	}
	// Each file has every payload and code of its version, without the two ID fields.
	wantRequests, wantResults := len(v.Fields["ShellBridgeRequest"])-2, len(v.Fields["ShellBridgeResponse"])-2
	if len(requests) != wantRequests || len(results) != wantResults || len(codes) != len(v.Enums["ShellErrorCode"]) {
		t.Errorf("vectors for %d requests, %d results and %d codes", len(requests), len(results), len(codes))
	}
}

func TestScopeShellBridgeRequestChecks(t *testing.T) { shellVersions(t, testShellRequestChecks) }

func testShellRequestChecks(t *testing.T, v shellVectors) {
	for _, c := range v.RequestChecks {
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, "workfort.scope.v1.ShellBridgeRequest", c.Body).(*scopev1.ShellBridgeRequest)
			rights := shellRights{shellCapabilities(t, c.Capabilities, shellExec, shellSudo), 16, 16, 32, 16}
			if got, want := shellRequestProblem(m, 7, rights), shellCode(t, c.Code); got != want {
				t.Errorf("%v, want %v", got, want)
			}
		})
	}
}

func TestScopeShellBridgeOutputs(t *testing.T) {
	for _, c := range loadShellVectors(t, 1).Outputs {
		t.Run(c.ID, func(t *testing.T) {
			got := map[scopev1.ShellOutputStream][]byte{
				scopev1.ShellOutputStream_SHELL_OUTPUT_STREAM_STDOUT: nil,
				scopev1.ShellOutputStream_SHELL_OUTPUT_STREAM_STDERR: nil,
			}
			result, seq := "accepted", uint64(0)
			for _, raw := range c.Chunks {
				if result != "accepted" {
					t.Fatal("a chunk after a refused one")
				}
				m := decodeStrict(t, "workfort.scope.v1.ShellOutputChunk", raw).(*scopev1.ShellOutputChunk)
				seq++
				if _, known := got[m.GetStream()]; !known || len(m.GetData()) == 0 || len(m.GetData()) > c.MaxChunk || m.GetSeq() != seq {
					result = "refused"
					continue
				}
				got[m.GetStream()] = append(got[m.GetStream()], m.GetData()...)
			}
			if result != c.Result {
				t.Fatalf("%s, want %s", result, c.Result)
			}
			stdout := hex.EncodeToString(got[scopev1.ShellOutputStream_SHELL_OUTPUT_STREAM_STDOUT])
			stderr := hex.EncodeToString(got[scopev1.ShellOutputStream_SHELL_OUTPUT_STREAM_STDERR])
			if result == "accepted" && (stdout != c.StdoutHex || stderr != c.StderrHex) {
				t.Errorf("stdout %s, stderr %s; want %s, %s", stdout, stderr, c.StdoutHex, c.StderrHex)
			}
		})
	}
}

// shellScope is the part of Scope that decides what runs and what is answered.
type shellScope struct {
	maxWaiting int

	open       bool
	generation uint64
	used       map[string]bool
	// Execs that had their terminal response.
	ended   map[string]bool
	waiting []string
	running string
	seq     uint64
	started []string
	sent    []*scopev1.ShellBridgeResponse

	agent        string
	capabilities []scopev1.ShellCapability
	// The sudo requests of all agents. They outlive sessions.
	sudo []*sudoRecord
}

// sudoRecord is a sudo request on the machine.
type sudoRecord struct {
	id, agent      string
	state          scopev1.SudoRequestState
	exitCode       *int32
	stdout, stderr []byte
}

func (r *sudoRecord) final() bool { return r.state > sudoRunning }

// dropSudo cancels what hasn't started of the agent's.
func (s *shellScope) dropSudo() {
	for _, r := range s.sudo {
		if r.agent == s.agent && (r.state == sudoPending || r.state == sudoApproved) {
			r.state = sudoCancelled
		}
	}
}

// revoke takes back one capability.
func (s *shellScope) revoke(c scopev1.ShellCapability) {
	s.capabilities = slices.DeleteFunc(slices.Clone(s.capabilities), func(x scopev1.ShellCapability) bool { return x == c })
	if c == shellSudo {
		s.dropSudo()
	}
	if len(s.capabilities) == 0 {
		s.end(shellClosed, true)
		return
	}
	if c == shellExec {
		s.complete(&scopev1.ShellExecResult{Cancelled: true})
		for _, id := range s.waiting {
			s.ended[id] = true
			s.fail(id, shellDenied, true)
		}
		s.waiting = nil
	}
}

// sudoAnswer answers a sudo request that passed the checks.
func (s *shellScope) sudoAnswer(id string, r *scopev1.ShellBridgeRequest) {
	if r.GetSudoSubmit() != nil {
		if slices.ContainsFunc(s.sudo, func(r *sudoRecord) bool { return r.agent == s.agent && !r.final() }) {
			s.fail(id, shellLimited, true)
			return
		}
		record := &sudoRecord{id: fmt.Sprintf("s-%d", len(s.sudo)+1), agent: s.agent, state: sudoPending}
		s.sudo = append(s.sudo, record)
		s.send(id, &scopev1.ShellBridgeResponse{Payload: &scopev1.ShellBridgeResponse_SudoSubmitResult{
			SudoSubmitResult: &scopev1.SudoSubmitResult{RequestId: record.id, State: record.state},
		}})
		return
	}
	target := r.GetSudoStatus().GetRequestId() + r.GetSudoOutput().GetRequestId() + r.GetSudoCancel().GetRequestId()
	i := slices.IndexFunc(s.sudo, func(r *sudoRecord) bool { return r.agent == s.agent && r.id == target })
	if i < 0 {
		s.fail(id, shellNotFound, true)
		return
	}
	record := s.sudo[i]
	answer := &scopev1.ShellBridgeResponse{}
	switch {
	case r.GetSudoStatus() != nil:
		answer.Payload = &scopev1.ShellBridgeResponse_SudoStatusResult{SudoStatusResult: &scopev1.SudoStatusResult{
			RequestId: target, State: record.state, ExitCode: record.exitCode,
			StdoutBytes: uint64(len(record.stdout)), StderrBytes: uint64(len(record.stderr)),
		}}
	case r.GetSudoOutput() != nil:
		o := r.GetSudoOutput()
		all := record.stdout
		if o.GetStream() == scopev1.ShellOutputStream_SHELL_OUTPUT_STREAM_STDERR {
			all = record.stderr
		}
		if o.GetOffset() > uint64(len(all)) {
			s.fail(id, shellInvalid, true)
			return
		}
		data := all[o.GetOffset():]
		if most := o.GetMaxBytes(); most != 0 {
			data = data[:min(len(data), int(most))]
		}
		next := o.GetOffset() + uint64(len(data))
		answer.Payload = &scopev1.ShellBridgeResponse_SudoOutputResult{SudoOutputResult: &scopev1.SudoOutputResult{
			RequestId: target, Stream: o.GetStream(), Data: data, NextOffset: next, Eof: record.final() && next == uint64(len(all)),
		}}
	default:
		cancelled := record.state == sudoPending || record.state == sudoApproved
		if cancelled {
			record.state = sudoCancelled
		}
		answer.Payload = &scopev1.ShellBridgeResponse_SudoCancelResult{SudoCancelResult: &scopev1.SudoCancelResult{
			RequestId: target, State: record.state, Cancelled: cancelled,
		}}
	}
	s.send(id, answer)
}

func (s *shellScope) send(id string, r *scopev1.ShellBridgeResponse) {
	r.RequestId, r.SessionGeneration = id, s.generation
	s.sent = append(s.sent, r)
}

func (s *shellScope) fail(id string, code scopev1.ShellErrorCode, notExecuted bool) {
	s.send(id, &scopev1.ShellBridgeResponse{Payload: &scopev1.ShellBridgeResponse_Error{
		Error: &scopev1.ShellBridgeError{Code: code, NotExecuted: notExecuted},
	}})
}

// complete ends the running command.
func (s *shellScope) complete(result *scopev1.ShellExecResult) {
	if s.running == "" {
		return
	}
	id := s.running
	s.running, s.ended[id] = "", true
	s.send(id, &scopev1.ShellBridgeResponse{Payload: &scopev1.ShellBridgeResponse_ExecResult{ExecResult: result}})
}

// end closes the session. With a reason that is for all execs, each gets its answer.
func (s *shellScope) end(code scopev1.ShellErrorCode, all bool) {
	if all {
		s.complete(&scopev1.ShellExecResult{Cancelled: true})
		for _, id := range s.waiting {
			s.fail(id, code, true)
		}
	}
	if code != 0 {
		s.fail("", code, false)
	}
	s.open, s.running, s.waiting = false, "", nil
}

func (s *shellScope) request(r *scopev1.ShellBridgeRequest) {
	if !s.open {
		return
	}
	id := r.GetRequestId()
	if id == "" || len(id) > shellRequestID || s.used[id] {
		s.end(shellInvalid, false)
		return
	}
	s.used[id] = true
	code := shellRequestProblem(r, s.generation, shellAll(s.capabilities...))
	if code == 0 && r.GetExec() != nil && len(s.waiting) >= s.maxWaiting {
		code = shellQueueFull
	}
	switch {
	case code != 0:
		s.ended[id] = r.GetExec() != nil
		s.fail(id, code, true)
	case r.GetGetCapabilities() != nil:
		s.send(id, &scopev1.ShellBridgeResponse{Payload: &scopev1.ShellBridgeResponse_Capabilities{
			Capabilities: &scopev1.ShellCapabilitiesResult{Capabilities: &scopev1.ShellCapabilities{
				Capabilities: s.capabilities,
			}},
		}})
	case r.GetCancel() != nil:
		target := r.GetCancel().GetTargetRequestId()
		outcome := s.cancel(target)
		s.send(id, &scopev1.ShellBridgeResponse{Payload: &scopev1.ShellBridgeResponse_CancelResult{
			CancelResult: &scopev1.ShellCancelResult{TargetRequestId: target, Outcome: outcome},
		}})
	case r.GetExec() != nil:
		s.waiting = append(s.waiting, id)
	default:
		s.sudoAnswer(id, r)
	}
}

func (s *shellScope) cancel(target string) scopev1.ShellCancelOutcome {
	if s.running == target {
		s.complete(&scopev1.ShellExecResult{Cancelled: true})
		return scopev1.ShellCancelOutcome_SHELL_CANCEL_OUTCOME_CANCELLED_IN_FLIGHT
	}
	if i := slices.Index(s.waiting, target); i >= 0 {
		s.waiting = slices.Delete(s.waiting, i, i+1)
		s.ended[target] = true
		s.fail(target, shellCancelled, true)
		return scopev1.ShellCancelOutcome_SHELL_CANCEL_OUTCOME_CANCELLED_BEFORE_EXECUTION
	}
	if s.ended[target] {
		return scopev1.ShellCancelOutcome_SHELL_CANCEL_OUTCOME_ALREADY_COMPLETED
	}
	return scopev1.ShellCancelOutcome_SHELL_CANCEL_OUTCOME_NOT_FOUND
}

// start runs the next command, or refuses it with a code and runs nothing instead.
func (s *shellScope) start(code scopev1.ShellErrorCode) {
	if !s.open || s.running != "" || len(s.waiting) == 0 {
		return
	}
	id := s.waiting[0]
	s.waiting = s.waiting[1:]
	if code != 0 {
		s.ended[id] = true
		s.fail(id, code, true)
		return
	}
	s.running, s.seq = id, 0
	s.started = append(s.started, id)
}

func TestScopeShellBridgeSessions(t *testing.T) { shellVersions(t, testShellSessions) }

func testShellSessions(t *testing.T, v shellVectors) {
	for _, c := range v.Sessions {
		t.Run(c.ID, func(t *testing.T) {
			s := &shellScope{maxWaiting: c.MaxWaiting, started: []string{}}
			terminal := map[string]int{}
			for i, step := range c.Steps {
				s.sent = nil
				switch step.Op {
				case "open":
					if step.SessionGeneration <= s.generation {
						t.Fatal("a generation must be greater than all before it")
					}
					s.open, s.generation = true, step.SessionGeneration
					s.used, s.ended = map[string]bool{}, map[string]bool{}
					s.agent, s.capabilities = step.Agent, shellCapabilities(t, step.Capabilities, shellExec)
				case "revoke":
					for _, c := range shellCapabilities(t, step.Capabilities) {
						s.revoke(c)
					}
				case "sudo":
					i := slices.IndexFunc(s.sudo, func(r *sudoRecord) bool { return r.id == step.ID })
					state, ok := scopev1.SudoRequestState_value[step.State]
					if i < 0 || !ok || s.sudo[i].final() {
						t.Fatalf("step %d: no such change", i)
					}
					data, err := base64.StdEncoding.DecodeString(step.Data)
					if err != nil {
						t.Fatal(err)
					}
					s.sudo[i].state = scopev1.SudoRequestState(state)
					s.sudo[i].stdout = append(s.sudo[i].stdout, data...)
					if step.Result != nil {
						s.sudo[i].exitCode = decodeStrict(t, "workfort.scope.v1.SudoStatusResult", step.Result).(*scopev1.SudoStatusResult).ExitCode
					}
				case "request":
					s.request(decodeStrict(t, "workfort.scope.v1.ShellBridgeRequest", step.Request).(*scopev1.ShellBridgeRequest))
				case "start":
					s.start(shellCode(t, step.Error))
				case "output":
					data, err := base64.StdEncoding.DecodeString(step.Data)
					stream, ok := scopev1.ShellOutputStream_value[step.Stream]
					if err != nil || !ok || s.running == "" {
						t.Fatalf("step %d: no output possible", i)
					}
					s.seq++
					s.send(s.running, &scopev1.ShellBridgeResponse{Payload: &scopev1.ShellBridgeResponse_Output{
						Output: &scopev1.ShellOutputChunk{Stream: scopev1.ShellOutputStream(stream), Data: data, Seq: s.seq},
					}})
				case "complete":
					s.complete(decodeStrict(t, "workfort.scope.v1.ShellExecResult", step.Result).(*scopev1.ShellExecResult))
				case "lose":
					s.ended[s.running] = true
					s.fail(s.running, shellCode(t, step.Error), false)
					s.running = ""
				case "stop":
					s.dropSudo()
					s.end(shellCancelled, true)
				case "close_target":
					s.dropSudo()
					s.end(shellClosed, true)
				case "disconnect":
					s.end(0, false)
				default:
					t.Fatalf("unknown step %q", step.Op)
				}
				if len(s.sent) != len(step.Sends) {
					t.Fatalf("step %d sends %v, want %d responses", i, s.sent, len(step.Sends))
				}
				for j, raw := range step.Sends {
					want := decodeStrict(t, "workfort.scope.v1.ShellBridgeResponse", raw)
					if !proto.Equal(s.sent[j], want) {
						t.Errorf("step %d sends %v, want %v", i, s.sent[j], want)
					}
					if id := s.sent[j].GetRequestId(); id != "" && s.sent[j].GetOutput() == nil {
						terminal[fmt.Sprintf("%d %s", s.generation, id)]++
					}
				}
			}
			for id, n := range terminal {
				if n != 1 {
					t.Errorf("%s had %d terminal responses", id, n)
				}
			}
			if !slices.Equal(s.started, c.Started) || s.open != c.Open {
				t.Errorf("started %v, open %v; want %v, %v", s.started, s.open, c.Started, c.Open)
			}
		})
	}
}

func TestScopeShellBridgeUnknownValues(t *testing.T) { shellVersions(t, testShellUnknownValues) }

func testShellUnknownValues(t *testing.T, v shellVectors) {
	for _, c := range v.UnknownValues {
		t.Run(c.ID, func(t *testing.T) {
			mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(c.Type))
			if err != nil {
				t.Fatal(err)
			}
			m, known := mt.New().Interface(), mt.New().Interface()
			if err := proto.Unmarshal(unhex(t, c.BinaryHex), m); err != nil {
				t.Fatal(err)
			}
			checkBridgeBinary(t, m, c.BinaryHex)
			if err := protojson.Unmarshal(c.JSON, known); err != nil {
				t.Fatal(err)
			}
			switch m := m.(type) {
			case *scopev1.ShellBridgeResponse:
				if effects := shellEffects(m); effects != c.Effects {
					t.Errorf("effects %s, want %s", effects, c.Effects)
				}
			case *scopev1.ShellBridgeRequest:
				if got, want := shellRequestProblem(m, 7, shellAll(shellExec, shellSudo)), shellCode(t, c.Code); got != want {
					t.Errorf("%v, want %v", got, want)
				}
			default:
				t.Fatalf("unexpected type %s", c.Type)
			}
			m.ProtoReflect().SetUnknown(nil)
			if !proto.Equal(m, known) {
				t.Errorf("known part %v, want %v", m, known)
			}
		})
	}
}

// The file has only the names in the vectors of version 2, and those of version 1
// unchanged: nothing that chooses or reports an account, a way of isolation or an
// approver, nothing that says who asks, and no listener or tunnel.
func TestScopeShellBridgeFields(t *testing.T) { shellVersions(t, testShellFields) }

func testShellFields(t *testing.T, v shellVectors) {
	file := scopev1.File_workfort_scope_v1_shell_bridge_proto
	forbidden := regexp.MustCompile(v.ForbiddenNames)
	names := []string{"mode", "isolation_mode", "account", "username", "run_as_user", "uid", "sid", "sudo_approver", "host_port", "listen_address", "tunnel_id", "pty"}
	if v.Version == 2 {
		names = append(names, "requester", "fort", "fort_id", "notify_agent_id", "target_user", "job_start", "job_switch", "answer", "approve", "sudo_deny", "decision", "lease_generation", "recipient")
	}
	for _, name := range names {
		if !forbidden.MatchString(name) {
			t.Errorf("%s isn't forbidden", name)
		}
	}
	fields, enums := map[string][]string{}, map[string][]string{}
	for i := range file.Messages().Len() {
		m := file.Messages().Get(i)
		got := []string{}
		for j := range m.Fields().Len() {
			f := m.Fields().Get(j)
			got = append(got, fmt.Sprintf("%s=%d", f.Name(), f.Number()))
		}
		fields[string(m.Name())] = got
	}
	for i := range file.Enums().Len() {
		e := file.Enums().Get(i)
		for j := range e.Values().Len() {
			x := e.Values().Get(j)
			enums[string(e.Name())] = append(enums[string(e.Name())], fmt.Sprintf("%s=%d", x.Name(), x.Number()))
		}
	}
	if v.Version == 1 {
		// Later versions only add.
		for _, x := range []struct{ got, want map[string][]string }{{fields, v.Fields}, {enums, v.Enums}} {
			for name, got := range x.got {
				if x.want[name] == nil {
					delete(x.got, name)
					continue
				}
				x.got[name] = slices.DeleteFunc(got, func(s string) bool { return !slices.Contains(x.want[name], s) })
			}
		}
	}
	if !reflect.DeepEqual(fields, v.Fields) || !reflect.DeepEqual(enums, v.Enums) || file.Services().Len() != 0 || file.Extensions().Len() != 0 {
		t.Errorf("fields %v and enums %v, want %v and %v", fields, enums, v.Fields, v.Enums)
	}
	var exceptions []string
	for _, group := range []map[string][]string{fields, enums} {
		for _, list := range group {
			for _, x := range list {
				if name, _, _ := strings.Cut(x, "="); forbidden.MatchString(strings.ToLower(name)) {
					exceptions = append(exceptions, name)
				}
			}
		}
	}
	// Only the code that refuses a command, which doesn't say how it is isolated.
	if want := []string{"SHELL_ERROR_CODE_ISOLATION_DENIED"}; !slices.Equal(exceptions, want) || !slices.Equal(v.ForbiddenExceptions, want) {
		t.Errorf("forbidden names %v and exceptions %v, want %v", exceptions, v.ForbiddenExceptions, want)
	}
}
