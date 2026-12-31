package wire_test

import (
	"bytes"
	"encoding/binary"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"maps"
	"net/url"
	"os"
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

// The limits at the top of browser_bridge.proto.
const (
	bridgeHelloFrame      = 16 << 10
	bridgeRequestFrame    = 256 << 10
	bridgeResponseFrame   = 1 << 20
	bridgeScreenshotChunk = 512 << 10
	bridgeScreenshot      = 32 << 20
	bridgeScreenshotSide  = 8192
	bridgeRequestID       = 128
)

const (
	bridgeStale     = scopev1.BrowserErrorCode_BROWSER_ERROR_CODE_STALE_SESSION_GENERATION
	bridgeOrigin    = scopev1.BrowserErrorCode_BROWSER_ERROR_CODE_ORIGIN_APPROVAL_REQUIRED
	bridgeNoFile    = scopev1.BrowserErrorCode_BROWSER_ERROR_CODE_FILE_NOT_APPROVED
	bridgeFileOther = scopev1.BrowserErrorCode_BROWSER_ERROR_CODE_FILE_ORIGIN_MISMATCH
	bridgeCancelled = scopev1.BrowserErrorCode_BROWSER_ERROR_CODE_CANCELLED
	bridgeClosed    = scopev1.BrowserErrorCode_BROWSER_ERROR_CODE_TARGET_CLOSED
	bridgeDenied    = scopev1.BrowserErrorCode_BROWSER_ERROR_CODE_CAPABILITY_DENIED
	bridgeInvalid   = scopev1.BrowserErrorCode_BROWSER_ERROR_CODE_INVALID_REQUEST
	bridgeTooLarge  = scopev1.BrowserErrorCode_BROWSER_ERROR_CODE_FRAME_TOO_LARGE
	bridgeQueueFull = scopev1.BrowserErrorCode_BROWSER_ERROR_CODE_QUEUE_FULL
)

type bridgeBody struct {
	ID        string          `json:"id"`
	Body      json.RawMessage `json:"body"`
	BinaryHex string          `json:"binary_hex"`
}

// bridgeDocument is what an iframe has loaded.
type bridgeDocument struct {
	Origin   string   `json:"origin"`
	Elements []string `json:"elements"`
}

type bridgeVectors struct {
	Limits    map[string]int `json:"limits"`
	Requests  []bridgeBody   `json:"requests"`
	Responses []struct {
		bridgeBody
		Terminal bool   `json:"terminal"`
		Effects  string `json:"effects"`
	} `json:"responses"`
	Hellos []struct {
		bridgeBody
		Accepted bool           `json:"accepted"`
		Limits   map[string]int `json:"limits"`
	} `json:"hellos"`
	RequestChecks []struct {
		bridgeBody
		Code string `json:"code"`
	} `json:"request_checks"`
	Framing []struct {
		ID         string   `json:"id"`
		Frame      string   `json:"frame"`
		Reads      []string `json:"reads"`
		Messages   []string `json:"messages"`
		Error      string   `json:"error"`
		Incomplete bool     `json:"incomplete"`
	} `json:"framing"`
	Screenshots []struct {
		ID            string            `json:"id"`
		MaxBytes      int               `json:"max_bytes"`
		MaxChunkBytes int               `json:"max_chunk_bytes"`
		Chunks        []json.RawMessage `json:"chunks"`
		Result        string            `json:"result"`
		PictureHex    string            `json:"picture_hex"`
	} `json:"screenshots"`
	Sessions []struct {
		ID              string                    `json:"id"`
		Capabilities    []string                  `json:"capabilities"`
		ApprovedOrigins []string                  `json:"approved_origins"`
		Files           map[string][]string       `json:"files"`
		MaxWaiting      int                       `json:"max_waiting"`
		PageOrigin      string                    `json:"page_origin"`
		Elements        []string                  `json:"elements"`
		Iframes         map[string]bridgeDocument `json:"iframes"`
		Multiple        []string                  `json:"multiple"`
		Listing         []json.RawMessage         `json:"listing"`
		MaxFrameBytes   int                       `json:"max_frame_bytes"`
		Steps           []struct {
			Op                string              `json:"op"`
			SessionGeneration uint64              `json:"session_generation,string"`
			Request           json.RawMessage     `json:"request"`
			Error             string              `json:"error"`
			PageOrigin        string              `json:"page_origin"`
			Iframe            string              `json:"iframe"`
			Origin            string              `json:"origin"`
			ApprovedOrigins   []string            `json:"approved_origins"`
			Files             map[string][]string `json:"files"`
			Sends             []json.RawMessage   `json:"sends"`
		} `json:"steps"`
		Executed []string `json:"executed"`
		Open     bool     `json:"open"`
	} `json:"sessions"`
	ScreenshotIframes []struct {
		ID              string         `json:"id"`
		PageOrigin      string         `json:"page_origin"`
		ApprovedOrigins []string       `json:"approved_origins"`
		CanIsolate      bool           `json:"can_isolate"`
		Iframes         []bridgeIframe `json:"iframes"`
		Shows           []string       `json:"shows"`
		Code            string         `json:"code"`
	} `json:"screenshot_iframes"`
	UnknownValues []struct {
		ID        string          `json:"id"`
		Type      string          `json:"type"`
		JSON      json.RawMessage `json:"json"`
		BinaryHex string          `json:"binary_hex"`
		Effects   string          `json:"effects"`
		Code      string          `json:"code"`
	} `json:"unknown_values"`
	Fields         map[string][]string `json:"fields"`
	Enums          map[string][]string `json:"enums"`
	ForbiddenNames string              `json:"forbidden_names"`
	// The names that match ForbiddenNames all the same, as "Message.field".
	ForbiddenExceptions []string `json:"forbidden_exceptions"`
	ApprovedPaths       []struct {
		RelativePath string `json:"relative_path"`
		Valid        bool   `json:"valid"`
	} `json:"approved_paths"`
}

func loadBridgeVectors(t *testing.T) bridgeVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/scope_browser_bridge_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v bridgeVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"requests": len(v.Requests), "responses": len(v.Responses), "hellos": len(v.Hellos),
		"request_checks": len(v.RequestChecks), "framing": len(v.Framing), "screenshots": len(v.Screenshots),
		"sessions": len(v.Sessions), "screenshot_iframes": len(v.ScreenshotIframes), "unknown_values": len(v.UnknownValues), "fields": len(v.Fields), "enums": len(v.Enums),
		"approved_paths": len(v.ApprovedPaths),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

func bridgeCode(t *testing.T, name string) scopev1.BrowserErrorCode {
	t.Helper()
	n, ok := scopev1.BrowserErrorCode_value[name]
	if !ok && name != "" {
		t.Fatalf("no error code %s", name)
	}
	return scopev1.BrowserErrorCode(n)
}

func unhex(t *testing.T, s string) []byte {
	t.Helper()
	b, err := hex.DecodeString(s)
	if err != nil {
		t.Fatal(err)
	}
	return b
}

// bridgeReader takes frames out of reads of any size.
type bridgeReader struct {
	limit  uint32
	header []byte
	body   []byte // allocated once the length is accepted
	want   int
	failed scopev1.BrowserErrorCode
	allocs []int
}

func (r *bridgeReader) read(p []byte) (messages [][]byte) {
	for len(p) > 0 && r.failed == 0 {
		if r.body == nil {
			n := min(4-len(r.header), len(p))
			r.header, p = append(r.header, p[:n]...), p[n:]
			if len(r.header) < 4 {
				return messages
			}
			size := binary.BigEndian.Uint32(r.header)
			switch {
			case size == 0:
				r.failed = bridgeInvalid
				return messages
			case size > r.limit:
				r.failed = bridgeTooLarge
				return messages
			}
			r.want = int(size)
			r.allocs = append(r.allocs, r.want)
			r.body = make([]byte, 0, r.want)
		}
		n := min(r.want-len(r.body), len(p))
		r.body, p = append(r.body, p[:n]...), p[n:]
		if len(r.body) == r.want {
			messages = append(messages, r.body)
			r.header, r.body = nil, nil
		}
	}
	return messages
}

func (r *bridgeReader) incomplete() bool {
	return r.failed == 0 && (len(r.header) > 0 || r.body != nil)
}

func bridgeFrame(message []byte) []byte {
	return append(binary.BigEndian.AppendUint32(nil, uint32(len(message))), message...)
}

func TestScopeBrowserBridgeFraming(t *testing.T) {
	limits := map[string]uint32{"hello": bridgeHelloFrame, "request": bridgeRequestFrame, "response": bridgeResponseFrame}
	for _, c := range loadBridgeVectors(t).Framing {
		var whole []byte
		var reads [][]byte
		for _, r := range c.Reads {
			reads = append(reads, unhex(t, r))
			whole = append(whole, unhex(t, r)...)
		}
		var single [][]byte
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
				if !slices.Equal(got, c.Messages) {
					t.Errorf("messages %v, want %v", got, c.Messages)
				}
				if want := bridgeCode(t, c.Error); r.failed != want {
					t.Errorf("error %v, want %v", r.failed, want)
				}
				if r.incomplete() != c.Incomplete {
					t.Errorf("incomplete %v, want %v", r.incomplete(), c.Incomplete)
				}
				// Nothing was allocated for a refused frame.
				if want := len(c.Messages); c.Error != "" && len(r.allocs) != want {
					t.Errorf("allocated %v for %d messages", r.allocs, want)
				}
			})
		}
	}
	for name, limit := range limits {
		r := &bridgeReader{limit: limit}
		if got := r.read(bridgeFrame(make([]byte, limit))); len(got) != 1 || len(got[0]) != int(limit) || r.failed != 0 {
			t.Errorf("%s: refused a frame at the limit", name)
		}
		r = &bridgeReader{limit: limit}
		if got := r.read(bridgeFrame(make([]byte, limit+1))); len(got) != 0 || r.failed != bridgeTooLarge || len(r.allocs) != 0 {
			t.Errorf("%s: accepted a frame over the limit", name)
		}
	}
}

func TestScopeBrowserBridgeLimits(t *testing.T) {
	want := map[string]int{
		"hello_frame": bridgeHelloFrame, "request_frame": bridgeRequestFrame, "response_frame": bridgeResponseFrame,
		"screenshot_chunk": bridgeScreenshotChunk, "screenshot": bridgeScreenshot,
		"screenshot_side": bridgeScreenshotSide, "request_id": bridgeRequestID,
	}
	if got := loadBridgeVectors(t).Limits; fmt.Sprint(got) != fmt.Sprint(want) {
		t.Errorf("limits %v, want %v", got, want)
	}
	full := &scopev1.BrowserBridgeResponse{
		RequestId: strings.Repeat("a", bridgeRequestID), SessionGeneration: 1<<64 - 1,
		Result: &scopev1.BrowserBridgeResponse_Screenshot{Screenshot: &scopev1.BrowserScreenshotChunk{
			Format: scopev1.BrowserImageFormat_BROWSER_IMAGE_FORMAT_PNG, Width: bridgeScreenshotSide, Height: bridgeScreenshotSide,
			TotalBytes: bridgeScreenshot, Offset: bridgeScreenshot - bridgeScreenshotChunk, Data: make([]byte, bridgeScreenshotChunk),
		}},
	}
	if n := proto.Size(full); n > bridgeResponseFrame {
		t.Errorf("the largest chunk makes a message of %d bytes", n)
	}
}

// bridgeOriginOf is the origin of an http or https URL, or empty.
func bridgeOriginOf(raw string) string {
	u, err := url.Parse(raw)
	if err != nil || u.User != nil || u.Host == "" || u.Scheme != "http" && u.Scheme != "https" {
		return ""
	}
	port := map[string]string{"http": ":80", "https": ":443"}[u.Scheme]
	return u.Scheme + "://" + strings.TrimSuffix(strings.ToLower(u.Host), port)
}

// bridgeHelloLimits are the limits after a hello, or nil when a client refuses it.
func bridgeHelloLimits(h *scopev1.BrowserBridgeHello) map[string]int {
	origin := h.GetTargetOrigin()
	if h.GetProtocolVersion() != 1 || h.GetSessionGeneration() == 0 || h.GetCapabilities() == nil ||
		h.GetMaxFrameBytes() == 0 || h.GetMaxScreenshotChunkBytes() == 0 || origin != "" && bridgeOriginOf(origin) != origin {
		return nil
	}
	return map[string]int{
		"request":          int(min(bridgeRequestFrame, h.GetMaxFrameBytes())),
		"response":         int(min(bridgeResponseFrame, h.GetMaxFrameBytes())),
		"screenshot_chunk": int(min(bridgeScreenshotChunk, h.GetMaxScreenshotChunkBytes())),
	}
}

func TestScopeBrowserBridgeHellos(t *testing.T) {
	for _, c := range loadBridgeVectors(t).Hellos {
		t.Run(c.ID, func(t *testing.T) {
			h := decodeStrict(t, "workfort.scope.v1.BrowserBridgeHello", c.Body).(*scopev1.BrowserBridgeHello)
			checkBridgeBinary(t, h, c.BinaryHex)
			got := bridgeHelloLimits(h)
			if (got != nil) != c.Accepted || fmt.Sprint(got) != fmt.Sprint(c.Limits) {
				t.Errorf("limits %v, want %v", got, c.Limits)
			}
		})
	}
}

func checkBridgeBinary(t *testing.T, m proto.Message, want string) {
	t.Helper()
	bin, err := proto.MarshalOptions{Deterministic: true}.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	if got := hex.EncodeToString(bin); got != want {
		t.Errorf("binary %s, want %s", got, want)
	}
	back := m.ProtoReflect().New().Interface()
	if err := proto.Unmarshal(bin, back); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(m, back) {
		t.Errorf("read back as %v, want %v", back, m)
	}
}

// bridgeEffects is what a client knows about the page after a response.
func bridgeEffects(r *scopev1.BrowserBridgeResponse) (terminal bool, effects string) {
	switch x := r.GetResult().(type) {
	case *scopev1.BrowserBridgeResponse_Error:
		if x.Error.GetNotExecuted() {
			return true, "none"
		}
		return true, "unknown"
	case *scopev1.BrowserBridgeResponse_Screenshot:
		s := x.Screenshot
		if uint64(s.GetOffset())+uint64(len(s.GetData())) < uint64(s.GetTotalBytes()) {
			return false, "pending"
		}
		return true, "completed"
	case nil:
		return true, "unknown"
	}
	return true, "completed"
}

func TestScopeBrowserBridgeMessages(t *testing.T) {
	v := loadBridgeVectors(t)
	actions := map[string]bool{}
	for _, c := range v.Requests {
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, "workfort.scope.v1.BrowserBridgeRequest", c.Body).(*scopev1.BrowserBridgeRequest)
			checkBridgeBinary(t, m, c.BinaryHex)
			if code := bridgeRequestProblem(m, m.GetSessionGeneration()); code != 0 {
				t.Errorf("refused with %v", code)
			}
			actions[fmt.Sprintf("%T", m.GetAction())] = true
		})
	}
	codes := map[scopev1.BrowserErrorCode]bool{}
	results := map[string]bool{}
	for _, c := range v.Responses {
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, "workfort.scope.v1.BrowserBridgeResponse", c.Body).(*scopev1.BrowserBridgeResponse)
			checkBridgeBinary(t, m, c.BinaryHex)
			if terminal, effects := bridgeEffects(m); terminal != c.Terminal || effects != c.Effects {
				t.Errorf("terminal %v and effects %s, want %v and %s", terminal, effects, c.Terminal, c.Effects)
			}
			for _, f := range m.GetApprovedFiles().GetFiles() {
				if !bridgeRelativePath(f.GetRelativePath()) || f.GetFileId() == "" || f.GetSizeBytes() < 0 {
					t.Errorf("listed %v", f)
				}
			}
			codes[m.GetError().GetCode()] = true
			results[fmt.Sprintf("%T", m.GetResult())] = true
		})
	}
	if len(actions) != 12 || len(results) != 7 || len(codes) != len(scopev1.BrowserErrorCode_name) {
		t.Errorf("vectors for %d actions, %d results and %d codes", len(actions), len(results), len(codes))
	}
}

func bridgeCapability(r *scopev1.BrowserBridgeRequest) scopev1.BrowserCapability {
	switch r.GetAction().(type) {
	case *scopev1.BrowserBridgeRequest_Snapshot:
		return scopev1.BrowserCapability_BROWSER_CAPABILITY_SNAPSHOT
	case *scopev1.BrowserBridgeRequest_Screenshot:
		return scopev1.BrowserCapability_BROWSER_CAPABILITY_SCREENSHOT
	case *scopev1.BrowserBridgeRequest_Navigate:
		return scopev1.BrowserCapability_BROWSER_CAPABILITY_NAVIGATE
	case *scopev1.BrowserBridgeRequest_Click:
		return scopev1.BrowserCapability_BROWSER_CAPABILITY_CLICK
	case *scopev1.BrowserBridgeRequest_Type:
		return scopev1.BrowserCapability_BROWSER_CAPABILITY_TYPE
	case *scopev1.BrowserBridgeRequest_Select:
		return scopev1.BrowserCapability_BROWSER_CAPABILITY_SELECT
	case *scopev1.BrowserBridgeRequest_Scroll:
		return scopev1.BrowserCapability_BROWSER_CAPABILITY_SCROLL
	case *scopev1.BrowserBridgeRequest_UploadApprovedFile, *scopev1.BrowserBridgeRequest_ListApprovedFiles:
		return scopev1.BrowserCapability_BROWSER_CAPABILITY_UPLOAD_APPROVED_FILE
	case *scopev1.BrowserBridgeRequest_Wait:
		return scopev1.BrowserCapability_BROWSER_CAPABILITY_WAIT
	}
	return scopev1.BrowserCapability_BROWSER_CAPABILITY_UNSPECIFIED
}

// bridgeRelativePath is whether BrowserApprovedFile.relative_path can have a value.
func bridgeRelativePath(path string) bool {
	if strings.HasPrefix(path, `\\`) || regexp.MustCompile(`^[A-Za-z]:`).MatchString(path) {
		return false
	}
	return !slices.ContainsFunc(strings.Split(path, "/"), func(part string) bool {
		return part == "" || part == "." || part == ".."
	})
}

func TestScopeBrowserBridgeApprovedPaths(t *testing.T) {
	for _, c := range loadBridgeVectors(t).ApprovedPaths {
		if got := bridgeRelativePath(c.RelativePath); got != c.Valid {
			t.Errorf("%q: %v, want %v", c.RelativePath, got, c.Valid)
		}
	}
}

// bridgeRequestProblem is what Scope checks when a request arrives.
func bridgeRequestProblem(r *scopev1.BrowserBridgeRequest, generation uint64) scopev1.BrowserErrorCode {
	if r.GetSessionGeneration() != generation || generation == 0 {
		return bridgeStale
	}
	ok := true
	switch a := r.GetAction().(type) {
	case nil:
		ok = false
	case *scopev1.BrowserBridgeRequest_Screenshot:
		s := a.Screenshot
		_, known := scopev1.BrowserImageFormat_name[int32(s.GetFormat())]
		ok = known && max(s.GetMaxWidth(), s.GetMaxHeight()) <= bridgeScreenshotSide && s.GetMaxBytes() <= bridgeScreenshot
	case *scopev1.BrowserBridgeRequest_Navigate:
		ok = bridgeOriginOf(a.Navigate.GetUrl()) != ""
	case *scopev1.BrowserBridgeRequest_Click:
		ok = a.Click.GetElementRef() != ""
	case *scopev1.BrowserBridgeRequest_Type:
		ok = a.Type.GetElementRef() != ""
	case *scopev1.BrowserBridgeRequest_Select:
		ok = a.Select.GetElementRef() != ""
	case *scopev1.BrowserBridgeRequest_UploadApprovedFile:
		u := a.UploadApprovedFile
		ok = u.GetElementRef() != "" && (u.GetFileId() != "") != (len(u.GetFileIds()) > 0)
	case *scopev1.BrowserBridgeRequest_Wait:
		ok = a.Wait.GetDurationMs() > 0 || a.Wait.GetVisibleText() != ""
	case *scopev1.BrowserBridgeRequest_Cancel:
		ok = a.Cancel.GetTargetRequestId() != ""
	}
	if !ok {
		return bridgeInvalid
	}
	return 0
}

func TestScopeBrowserBridgeRequestChecks(t *testing.T) {
	for _, c := range loadBridgeVectors(t).RequestChecks {
		t.Run(c.ID, func(t *testing.T) {
			m := &scopev1.BrowserBridgeRequest{}
			if err := protojson.Unmarshal(c.Body, m); err != nil {
				t.Fatal(err)
			}
			if got, want := bridgeRequestProblem(m, 7), bridgeCode(t, c.Code); got != want {
				t.Errorf("%v, want %v", got, want)
			}
		})
	}
}

func TestScopeBrowserBridgeScreenshots(t *testing.T) {
	for _, c := range loadBridgeVectors(t).Screenshots {
		t.Run(c.ID, func(t *testing.T) {
			var first *scopev1.BrowserScreenshotChunk
			var picture []byte
			result := "incomplete"
			for _, raw := range c.Chunks {
				if result != "incomplete" {
					t.Fatalf("a chunk after the picture was %s", result)
				}
				if bytes.Contains(raw, []byte(`"error"`)) {
					picture, result = nil, "dropped"
					continue
				}
				k := &scopev1.BrowserScreenshotChunk{}
				if err := protojson.Unmarshal(raw, k); err != nil {
					t.Fatal(err)
				}
				if first == nil {
					first = k
				}
				size, end := uint64(k.GetTotalBytes()), uint64(k.GetOffset())+uint64(len(k.GetData()))
				if size == 0 || size > uint64(c.MaxBytes) || len(k.GetData()) == 0 || len(k.GetData()) > c.MaxChunkBytes ||
					int(k.GetOffset()) != len(picture) || end > size || k.GetTotalBytes() != first.GetTotalBytes() ||
					k.GetFormat() != first.GetFormat() || k.GetWidth() != first.GetWidth() || k.GetHeight() != first.GetHeight() {
					picture, result = nil, "refused"
					continue
				}
				if picture == nil {
					picture = make([]byte, 0, size)
				}
				if picture = append(picture, k.GetData()...); end == size {
					result = "complete"
				}
			}
			if result != c.Result || result == "complete" && hex.EncodeToString(picture) != c.PictureHex {
				t.Errorf("%s %x, want %s %s", result, picture, c.Result, c.PictureHex)
			}
		})
	}
}

// bridgeScope is the part of Scope that decides what runs and what is answered.
type bridgeScope struct {
	capabilities []scopev1.BrowserCapability
	approved     []string
	files        map[string][]string
	maxWaiting   int
	page         string
	elements     []string
	iframes      map[string]bridgeDocument
	// File fields that take several files.
	multiple []string
	// The shared files in order. Only those in files are approved.
	listing  []*scopev1.BrowserApprovedFile
	maxFrame int
	// Where the page of each cursor of this session starts in listing.
	cursors map[string]int

	open       bool
	generation uint64
	used       map[string]bool
	// Requests that went into the queue or were refused, with their end.
	ended    map[string]bool
	waiting  []*scopev1.BrowserBridgeRequest
	running  *scopev1.BrowserBridgeRequest
	executed []string
	sent     []*scopev1.BrowserBridgeResponse
}

func (s *bridgeScope) send(id string, r *scopev1.BrowserBridgeResponse) {
	r.RequestId, r.SessionGeneration = id, s.generation
	s.sent = append(s.sent, r)
}

func (s *bridgeScope) fail(id string, code scopev1.BrowserErrorCode, notExecuted bool) {
	if id != "" {
		s.ended[id] = true
	}
	s.send(id, &scopev1.BrowserBridgeResponse{Result: &scopev1.BrowserBridgeResponse_Error{
		Error: &scopev1.BrowserBridgeError{Code: code, NotExecuted: notExecuted},
	}})
}

// end closes the session. With a reason that is for all requests, each gets it.
func (s *bridgeScope) end(code scopev1.BrowserErrorCode, all bool) {
	if !s.open {
		return
	}
	if all {
		if s.running != nil {
			s.fail(s.running.GetRequestId(), code, false)
		}
		for _, r := range s.waiting {
			s.fail(r.GetRequestId(), code, true)
		}
	}
	if code != 0 {
		s.fail("", code, false)
	}
	s.open, s.running, s.waiting = false, nil, nil
}

func (s *bridgeScope) request(r *scopev1.BrowserBridgeRequest) {
	if !s.open {
		return
	}
	id := r.GetRequestId()
	if id == "" || len(id) > bridgeRequestID || s.used[id] {
		s.end(bridgeInvalid, false)
		return
	}
	s.used[id] = true
	if code := bridgeRequestProblem(r, s.generation); code != 0 {
		s.fail(id, code, true)
		return
	}
	switch {
	case r.GetGetCapabilities() != nil:
		s.send(id, &scopev1.BrowserBridgeResponse{Result: &scopev1.BrowserBridgeResponse_Capabilities{
			Capabilities: &scopev1.BrowserCapabilities{Capabilities: s.capabilities},
		}})
	case r.GetCancel() != nil:
		target := r.GetCancel().GetTargetRequestId()
		s.send(id, &scopev1.BrowserBridgeResponse{Result: &scopev1.BrowserBridgeResponse_CancelResult{
			CancelResult: &scopev1.BrowserCancelResult{TargetRequestId: target, Outcome: s.cancel(target)},
		}})
	case len(s.waiting) >= s.maxWaiting:
		s.fail(id, bridgeQueueFull, true)
	default:
		s.waiting = append(s.waiting, r)
	}
}

func (s *bridgeScope) cancel(target string) scopev1.BrowserCancelOutcome {
	if s.running.GetRequestId() == target {
		s.running = nil
		s.fail(target, bridgeCancelled, false)
		return scopev1.BrowserCancelOutcome_BROWSER_CANCEL_OUTCOME_CANCELLED_IN_FLIGHT
	}
	for i, r := range s.waiting {
		if r.GetRequestId() == target {
			s.waiting = slices.Delete(s.waiting, i, i+1)
			s.fail(target, bridgeCancelled, true)
			return scopev1.BrowserCancelOutcome_BROWSER_CANCEL_OUTCOME_CANCELLED_BEFORE_EXECUTION
		}
	}
	if s.ended[target] {
		return scopev1.BrowserCancelOutcome_BROWSER_CANCEL_OUTCOME_ALREADY_COMPLETED
	}
	return scopev1.BrowserCancelOutcome_BROWSER_CANCEL_OUTCOME_NOT_FOUND
}

// bridgeApproved is whether the user approved an origin. Opaque and unverified
// ones never are.
func bridgeApproved(approved []string, origin string) bool {
	return origin != "" && bridgeOriginOf(origin) == origin && slices.Contains(approved, origin)
}

func bridgeElementRef(r *scopev1.BrowserBridgeRequest) string {
	switch a := r.GetAction().(type) {
	case *scopev1.BrowserBridgeRequest_Click:
		return a.Click.GetElementRef()
	case *scopev1.BrowserBridgeRequest_Type:
		return a.Type.GetElementRef()
	case *scopev1.BrowserBridgeRequest_Select:
		return a.Select.GetElementRef()
	case *scopev1.BrowserBridgeRequest_Scroll:
		return a.Scroll.GetElementRef()
	case *scopev1.BrowserBridgeRequest_UploadApprovedFile:
		return a.UploadApprovedFile.GetElementRef()
	}
	return ""
}

// originOfElement is the origin of the document that has the element now.
func (s *bridgeScope) originOfElement(ref string) (origin string, found bool) {
	if slices.Contains(s.elements, ref) {
		return s.page, true
	}
	for _, d := range s.iframes {
		if slices.Contains(d.Elements, ref) {
			return d.Origin, true
		}
	}
	return "", false
}

// refusal is what Scope checks right before an action touches the page.
func (s *bridgeScope) refusal(r *scopev1.BrowserBridgeRequest) scopev1.BrowserErrorCode {
	if !slices.Contains(s.capabilities, bridgeCapability(r)) {
		return bridgeDenied
	}
	origin := s.page
	if n := r.GetNavigate(); n != nil {
		origin = bridgeOriginOf(n.GetUrl())
	}
	if !bridgeApproved(s.approved, origin) {
		return bridgeOrigin
	}
	if ref := bridgeElementRef(r); ref != "" {
		var found bool
		if origin, found = s.originOfElement(ref); !found {
			return bridgeInvalid
		}
		if !bridgeApproved(s.approved, origin) {
			return bridgeOrigin
		}
	}
	if upload := r.GetUploadApprovedFile(); upload != nil {
		ids := upload.GetFileIds()
		if len(ids) == 0 {
			ids = []string{upload.GetFileId()}
		}
		if len(ids) > 1 && !slices.Contains(s.multiple, upload.GetElementRef()) {
			return bridgeInvalid
		}
		// All files are checked before any is attached.
		for _, id := range ids {
			origins, known := s.files[id]
			if !known {
				return bridgeNoFile
			}
			if !slices.Contains(origins, origin) {
				return bridgeFileOther
			}
		}
	}
	if list := r.GetListApprovedFiles(); list.GetCursor() != "" {
		if _, known := s.cursors[list.GetCursor()]; !known {
			return bridgeInvalid
		}
	}
	return 0
}

// list answers with as many of the files approved now as fit in one frame.
func (s *bridgeScope) list(r *scopev1.BrowserBridgeRequest) {
	page := &scopev1.BrowserListApprovedFilesResult{}
	answer := &scopev1.BrowserBridgeResponse{
		RequestId: r.GetRequestId(), SessionGeneration: s.generation,
		Result: &scopev1.BrowserBridgeResponse_ApprovedFiles{ApprovedFiles: page},
	}
	var approved []int
	for i := s.cursors[r.GetListApprovedFiles().GetCursor()]; i < len(s.listing); i++ {
		if _, ok := s.files[s.listing[i].GetFileId()]; ok {
			approved = append(approved, i)
		}
	}
	// The most files that fit, together with the cursor for the rest.
	for n := len(approved); n >= 0; n-- {
		page.Files, page.NextCursor = nil, ""
		for _, i := range approved[:n] {
			page.Files = append(page.Files, s.listing[i])
		}
		next := 0
		if n < len(approved) {
			next = approved[n]
			page.NextCursor = fmt.Sprintf("bc_%d_%d", s.generation, next)
		}
		if proto.Size(answer) <= s.maxFrame {
			if page.NextCursor != "" {
				s.cursors[page.NextCursor] = next
			}
			break
		}
	}
	s.ended[r.GetRequestId()] = true
	s.send(r.GetRequestId(), answer)
}

func (s *bridgeScope) start() {
	if !s.open || s.running != nil || len(s.waiting) == 0 {
		return
	}
	r := s.waiting[0]
	s.waiting = s.waiting[1:]
	if code := s.refusal(r); code != 0 {
		s.fail(r.GetRequestId(), code, true)
		return
	}
	if r.GetListApprovedFiles() != nil {
		s.list(r)
		return
	}
	s.running = r
	s.executed = append(s.executed, r.GetRequestId())
}

func (s *bridgeScope) complete(code scopev1.BrowserErrorCode, page string) {
	if page != "" {
		s.page, s.elements, s.iframes = page, nil, nil
	}
	if s.running == nil {
		return
	}
	id := s.running.GetRequestId()
	s.running = nil
	if code != 0 {
		s.fail(id, code, false)
		return
	}
	s.ended[id] = true
	ok := &scopev1.BrowserActionOk{}
	if slices.Contains(s.approved, s.page) {
		ok.TargetOrigin = s.page
	}
	s.send(id, &scopev1.BrowserBridgeResponse{Result: &scopev1.BrowserBridgeResponse_ActionOk{ActionOk: ok}})
}

func TestScopeBrowserBridgeSessions(t *testing.T) {
	for _, c := range loadBridgeVectors(t).Sessions {
		t.Run(c.ID, func(t *testing.T) {
			s := &bridgeScope{approved: c.ApprovedOrigins, files: c.Files, maxWaiting: c.MaxWaiting, page: c.PageOrigin, executed: []string{}, multiple: c.Multiple, maxFrame: c.MaxFrameBytes}
			for _, raw := range c.Listing {
				f := decodeStrict(t, "workfort.scope.v1.BrowserApprovedFile", raw).(*scopev1.BrowserApprovedFile)
				s.listing = append(s.listing, f)
			}
			if c.MaxWaiting < 1 {
				t.Fatal("at least one action can wait")
			}
			for _, name := range c.Capabilities {
				n, ok := scopev1.BrowserCapability_value[name]
				if !ok {
					t.Fatalf("no capability %s", name)
				}
				s.capabilities = append(s.capabilities, scopev1.BrowserCapability(n))
			}
			terminal := map[string]int{}
			for i, step := range c.Steps {
				s.sent = nil
				switch step.Op {
				case "open":
					if step.SessionGeneration <= s.generation {
						t.Fatal("a generation must be greater than all before it")
					}
					s.open, s.generation = true, step.SessionGeneration
					s.used, s.ended, s.cursors = map[string]bool{}, map[string]bool{}, map[string]int{}
					s.elements, s.iframes = c.Elements, maps.Clone(c.Iframes)
				case "request":
					s.request(decodeStrict(t, "workfort.scope.v1.BrowserBridgeRequest", step.Request).(*scopev1.BrowserBridgeRequest))
				case "start":
					s.start()
				case "complete":
					s.complete(bridgeCode(t, step.Error), step.PageOrigin)
				case "load_iframe":
					if _, ok := s.iframes[step.Iframe]; !ok {
						t.Fatalf("no iframe %q", step.Iframe)
					}
					s.iframes[step.Iframe] = bridgeDocument{Origin: step.Origin}
				case "set_approvals":
					s.approved, s.files = step.ApprovedOrigins, step.Files
				case "stop":
					s.end(bridgeCancelled, true)
				case "close_target":
					s.end(bridgeClosed, true)
				case "disconnect":
					s.end(0, false)
				default:
					t.Fatalf("unknown step %q", step.Op)
				}
				if len(s.sent) != len(step.Sends) {
					t.Fatalf("step %d (%s) sends %v, want %s", i, step.Op, s.sent, step.Sends)
				}
				for j, raw := range step.Sends {
					want := decodeStrict(t, "workfort.scope.v1.BrowserBridgeResponse", raw)
					if !proto.Equal(s.sent[j], want) {
						t.Errorf("step %d (%s) sends %v, want %v", i, step.Op, s.sent[j], want)
					}
					if id := s.sent[j].GetRequestId(); id != "" {
						terminal[fmt.Sprint(s.generation, id)]++
					}
				}
			}
			for id, n := range terminal {
				if n != 1 {
					t.Errorf("%s has %d terminal responses", id, n)
				}
			}
			if !slices.Equal(s.executed, c.Executed) || s.open != c.Open {
				t.Errorf("executed %v, open %v; want %v, %v", s.executed, s.open, c.Executed, c.Open)
			}
		})
	}
}

type bridgeIframe struct {
	ID     string `json:"id"`
	Origin string `json:"origin"`
	Inside string `json:"inside"`
}

// bridgeScreenshotShows are the iframes in a screenshot, or why there is none. An
// iframe comes after the one around it.
func bridgeScreenshotShows(page string, approved []string, iframes []bridgeIframe, canIsolate bool) ([]string, scopev1.BrowserErrorCode) {
	if !bridgeApproved(approved, page) {
		return []string{}, bridgeOrigin
	}
	shows := []string{}
	for _, f := range iframes {
		if bridgeApproved(approved, f.Origin) && (f.Inside == "" || slices.Contains(shows, f.Inside)) {
			shows = append(shows, f.ID)
		} else if !canIsolate {
			return []string{}, bridgeOrigin
		}
	}
	return shows, 0
}

func TestScopeBrowserBridgeScreenshotIframes(t *testing.T) {
	for _, c := range loadBridgeVectors(t).ScreenshotIframes {
		t.Run(c.ID, func(t *testing.T) {
			shows, code := bridgeScreenshotShows(c.PageOrigin, c.ApprovedOrigins, c.Iframes, c.CanIsolate)
			if want := bridgeCode(t, c.Code); !slices.Equal(shows, c.Shows) || code != want {
				t.Errorf("shows %v, code %v; want %v, %v", shows, code, c.Shows, want)
			}
		})
	}
}

func TestScopeBrowserBridgeUnknownValues(t *testing.T) {
	for _, c := range loadBridgeVectors(t).UnknownValues {
		t.Run(c.ID, func(t *testing.T) {
			mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(c.Type))
			if err != nil {
				t.Fatal(err)
			}
			m := mt.New().Interface()
			if err := proto.Unmarshal(unhex(t, c.BinaryHex), m); err != nil {
				t.Fatal(err)
			}
			checkBridgeBinary(t, m, c.BinaryHex)
			known := mt.New().Interface()
			if err := protojson.Unmarshal(c.JSON, known); err != nil {
				t.Fatal(err)
			}
			switch m := m.(type) {
			case *scopev1.BrowserBridgeResponse:
				if terminal, effects := bridgeEffects(m); !terminal || effects != c.Effects {
					t.Errorf("terminal %v, effects %s, want %s", terminal, effects, c.Effects)
				}
			case *scopev1.BrowserBridgeRequest:
				if got, want := bridgeRequestProblem(m, 7), bridgeCode(t, c.Code); got != want {
					t.Errorf("%v, want %v", got, want)
				}
			}
			m.ProtoReflect().SetUnknown(nil)
			if !proto.Equal(m, known) {
				t.Errorf("known part %v, want %v", m, known)
			}
		})
	}
}

// The file has only the names in the vectors: no debugger command, path of the
// user's machine or other tab gets in unnoticed.
func TestScopeBrowserBridgeFields(t *testing.T) {
	file := scopev1.File_workfort_scope_v1_browser_bridge_proto
	v := loadBridgeVectors(t)
	forbidden := regexp.MustCompile(v.ForbiddenNames)
	for _, name := range []string{"cdp_method", "host_path", "path", "tab_id", "window_id", "target_id", "frame_id", "document_id", "params"} {
		if !forbidden.MatchString(name) {
			t.Errorf("%s isn't forbidden", name)
		}
	}
	var exceptions []string
	check := func(name string) {
		if forbidden.MatchString(strings.ToLower(name)) {
			t.Errorf("%s must not be in the contract", name)
		}
	}
	if file.Services().Len() != 0 || file.Messages().Len() != len(v.Fields) || file.Enums().Len() != len(v.Enums) || file.Extensions().Len() != 0 {
		t.Errorf("%d messages and %d enums, want %d and %d", file.Messages().Len(), file.Enums().Len(), len(v.Fields), len(v.Enums))
	}
	for i := range file.Messages().Len() {
		m := file.Messages().Get(i)
		got := []string{}
		for j := range m.Fields().Len() {
			f := m.Fields().Get(j)
			if full := fmt.Sprintf("%s.%s", m.Name(), f.Name()); slices.Contains(v.ForbiddenExceptions, full) {
				exceptions = append(exceptions, full)
			} else {
				check(string(f.Name()))
			}
			// The client never says which origin something has.
			if strings.HasSuffix(string(m.Name()), "Action") && strings.Contains(string(f.Name()), "origin") {
				t.Errorf("%s.%s must not be in the contract", m.Name(), f.Name())
			}
			got = append(got, fmt.Sprintf("%s=%d", f.Name(), f.Number()))
		}
		if !slices.Equal(got, v.Fields[string(m.Name())]) || m.Messages().Len()+m.Enums().Len() != 0 {
			t.Errorf("%s has %v, want %v", m.Name(), got, v.Fields[string(m.Name())])
		}
	}
	// Only the display path of an approved file, and nothing that is in a request.
	if want := []string{"BrowserApprovedFile.relative_path"}; !slices.Equal(exceptions, want) || !slices.Equal(v.ForbiddenExceptions, want) {
		t.Errorf("exceptions %v, want %v", v.ForbiddenExceptions, want)
	}
	for i := range file.Enums().Len() {
		e := file.Enums().Get(i)
		var got []string
		for j := range e.Values().Len() {
			x := e.Values().Get(j)
			check(string(x.Name()))
			got = append(got, fmt.Sprintf("%s=%d", x.Name(), x.Number()))
		}
		if !slices.Equal(got, v.Enums[string(e.Name())]) {
			t.Errorf("%s has %v, want %v", e.Name(), got, v.Enums[string(e.Name())])
		}
	}
}
