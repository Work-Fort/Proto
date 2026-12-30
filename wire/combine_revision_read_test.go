package wire_test

import (
	"bytes"
	"encoding/base64"
	"encoding/json"
	"net/url"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"
	"unicode/utf8"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	"github.com/Work-Fort/Proto/wire"
)

type readRepo struct {
	ID            string            `json:"id"`
	DefaultBranch string            `json:"default_branch"`
	Refs          map[string]string `json:"refs"`
	HiddenRefs    map[string]string `json:"hidden_refs"`
}

type readBlob struct {
	Size int64  `json:"size_bytes"`
	Fill string `json:"fill"`
	Tail []byte `json:"tail"`
}

// window makes only the bytes asked for: fill up to the tail, then the tail.
func (b readBlob) window(from, to int64) []byte {
	out := make([]byte, 0, to-from)
	for i := from; i < to; i++ {
		if start := b.Size - int64(len(b.Tail)); i >= start {
			out = append(out, b.Tail[i-start])
		} else {
			out = append(out, b.Fill[0])
		}
	}
	return out
}

type readTreeEntry struct {
	Name []byte `json:"name"`
	Mode string `json:"mode"`
	Oid  string `json:"oid"`
}

type readCursor struct {
	RepoID    string `json:"repo_id"`
	CommitSha string `json:"commit_sha"`
	Path      []byte `json:"path_bytes"`
	After     int    `json:"after"`
}

type readWorld struct {
	Limits struct {
		Entries int   `json:"scanned_entries"`
		Bytes   int64 `json:"scanned_bytes"`
	} `json:"limits"`
	States  map[string]map[string]readRepo `json:"states"`
	Commits map[string]struct {
		Tree    string   `json:"tree"`
		Parents []string `json:"parents"`
	} `json:"commits"`
	Trees      map[string][]readTreeEntry `json:"trees"`
	Blobs      map[string]readBlob        `json:"blobs"`
	PageTokens map[string]readCursor      `json:"page_tokens"`
}

type readCall struct {
	Route   string          `json:"route"`
	State   string          `json:"state"`
	Caller  string          `json:"caller"`
	Grants  []string        `json:"grants"`
	Request json.RawMessage `json:"request"`
	Status  int             `json:"status"`
	Type    string          `json:"type"`
	Body    json.RawMessage `json:"body"`
}

type revisionReadVectors struct {
	CacheControl string `json:"cache_control"`
	PageLimits   []struct {
		Limit   int32 `json:"limit"`
		Entries int   `json:"entries"`
	} `json:"page_limits"`
	Windows []struct {
		Total    int64 `json:"total"`
		Offset   int64 `json:"offset"`
		MaxBytes int32 `json:"max_bytes"`
		Status   int   `json:"status"`
		Length   int64 `json:"length"`
		EOF      bool  `json:"eof"`
	} `json:"windows"`
	Errors []struct {
		Status int             `json:"status"`
		Body   json.RawMessage `json:"body"`
	} `json:"errors"`
	World     readWorld `json:"world"`
	Sequences []struct {
		ID    string     `json:"id"`
		Calls []readCall `json:"calls"`
	} `json:"sequences"`
}

func loadRevisionReadVectors(t *testing.T) revisionReadVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/combine_revision_read.json")
	if err != nil {
		t.Fatal(err)
	}
	var v revisionReadVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	return v
}

const defaultScannedBytes = 16 << 20

// readWindow is the arithmetic of a read: the length of the window, or a code.
func readWindow(total, offset int64, maxBytes int32, scanCap int64) (int64, string) {
	size := int64(maxBytes)
	if size == 0 {
		size = 64 << 10
	}
	size = min(size, 256<<10)
	if offset > total {
		return 0, "invalid_request"
	}
	size = min(size, total-offset)
	// The end of the file needs no content.
	if size > 0 && offset+size > scanCap {
		return 0, "limit_exceeded"
	}
	return size, ""
}

func pageLimit(limit int32) int {
	if limit == 0 {
		return 200
	}
	return min(int(limit), 500)
}

var (
	readRoute  = regexp.MustCompile(`^GET /api/v1/repos/(.+)/revisions/(?:(resolve)|([^/]+)/(tree|file))$`)
	fullSha    = regexp.MustCompile(`^[0-9a-f]{40}$`)
	invalidRef = regexp.MustCompile("^[-/.]|[/.]$|//|/\\.|\\.\\.|@\\{|^@$|[\\x00-\\x20\\x7f~^:?*\\[\\\\]|\\.lock(/|$)")
	readParams = map[string][]string{
		"resolve": {"ref"},
		"tree":    {"repo_id", "path", "path_bytes", "limit", "page_token"},
		"file":    {"repo_id", "path", "path_bytes", "offset_bytes", "max_bytes"},
	}
)

// parseRead reads a route into its request, or gives nil for a malformed one.
func parseRead(t *testing.T, route string) proto.Message {
	t.Helper()
	target, query, _ := strings.Cut(route, "?")
	m := readRoute.FindStringSubmatch(target)
	if m == nil {
		t.Fatalf("no route for %s", route)
	}
	op := m[2] + m[4]
	q, err := url.ParseQuery(query)
	if err != nil {
		return nil
	}
	for name, values := range q {
		if len(values) != 1 || !slices.Contains(readParams[op], name) || !utf8.ValidString(values[0]) {
			return nil
		}
	}
	number := func(name string, bits int) int64 {
		if q.Get(name) == "" {
			return 0
		}
		n, nErr := strconv.ParseInt(q.Get(name), 10, bits)
		if nErr != nil || n < 0 {
			err = strconv.ErrRange
		}
		return n
	}
	if op == "resolve" {
		if invalidRef.MatchString(q.Get("ref")) {
			return nil
		}
		return &combinev1.ResolveRevisionRequest{Repo: m[1], Ref: q.Get("ref")}
	}
	// Both keys are refused even when empty: the message can't tell that any more.
	if q.Has("path") && q.Has("path_bytes") {
		return nil
	}
	// The decoder skips newlines, so only the same text again is exact.
	pathBytes, decodeErr := base64.RawURLEncoding.DecodeString(q.Get("path_bytes"))
	if decodeErr != nil || base64.RawURLEncoding.EncodeToString(pathBytes) != q.Get("path_bytes") {
		return nil
	}
	path := []byte(q.Get("path"))
	if len(path) == 0 {
		path = pathBytes
	}
	if !fullSha.MatchString(m[3]) || q.Get("repo_id") == "" ||
		len(path) > 4096 || bytes.IndexByte(path, 0) >= 0 {
		return nil
	}
	if len(path) > 0 {
		for _, name := range strings.Split(string(path), "/") {
			if name == "" || name == "." || name == ".." {
				return nil
			}
		}
	}
	var req proto.Message
	if op == "tree" {
		req = &combinev1.ListRevisionTreeRequest{
			Repo: m[1], RepoId: q.Get("repo_id"), CommitSha: m[3], Path: q.Get("path"), PathBytes: pathBytes,
			Limit: int32(number("limit", 32)), PageToken: q.Get("page_token"),
		}
	} else {
		if len(path) == 0 {
			return nil
		}
		req = &combinev1.ReadRevisionFileRequest{
			Repo: m[1], RepoId: q.Get("repo_id"), CommitSha: m[3], Path: q.Get("path"), PathBytes: pathBytes,
			OffsetBytes: number("offset_bytes", 64), MaxBytes: int32(number("max_bytes", 32)),
		}
	}
	if err != nil {
		return nil
	}
	return req
}

// readModel is a small Combine: it answers by the rules in revision_read.proto. Its
// cache lives as long as a sequence.
type readModel struct {
	readWorld
	cache map[string]proto.Message
}

func (m *readModel) reachable(repo readRepo, sha string) bool {
	var todo []string
	for _, head := range repo.Refs {
		todo = append(todo, head)
	}
	for len(todo) > 0 {
		c := todo[0]
		if c == sha {
			return true
		}
		todo = append(todo[1:], m.Commits[c].Parents...)
	}
	return false
}

func (m *readModel) answer(t *testing.T, c readCall) (proto.Message, string) {
	if c.Caller == "" {
		return nil, "unauthenticated"
	}
	req := parseRead(t, c.Route)
	if req == nil {
		return nil, "invalid_request"
	}
	name := req.(interface{ GetRepo() string }).GetRepo()
	repo, exists := m.States[c.State][name]
	if !exists || !slices.ContainsFunc(c.Grants, func(g string) bool { return strings.HasSuffix(g, ":"+name) }) {
		return nil, "not_found"
	}
	if pinned, ok := req.(interface{ GetRepoId() string }); ok && pinned.GetRepoId() != repo.ID {
		return nil, "not_found"
	}
	if !slices.Contains(c.Grants, "repo:read:"+name) {
		return nil, "forbidden"
	}
	if r, ok := req.(*combinev1.ResolveRevisionRequest); ok {
		return m.resolve(repo, r)
	}
	if !m.reachable(repo, req.(interface{ GetCommitSha() string }).GetCommitSha()) {
		return nil, "revision_not_found"
	}
	// Only now the cache, whose key has no caller.
	if cached := m.cache[c.Route]; cached != nil {
		return cached, ""
	}
	var body proto.Message
	var code string
	switch r := req.(type) {
	case *combinev1.ListRevisionTreeRequest:
		body, code = m.list(r)
	case *combinev1.ReadRevisionFileRequest:
		body, code = m.read(r)
	}
	if code == "" {
		m.cache[c.Route] = body
	}
	return body, code
}

func (m *readModel) resolve(repo readRepo, r *combinev1.ResolveRevisionRequest) (proto.Message, string) {
	var ref, sha string
	switch {
	case fullSha.MatchString(r.Ref):
		if !m.reachable(repo, r.Ref) {
			return nil, "revision_not_found"
		}
		sha = r.Ref
	case r.Ref == "":
		ref = "refs/heads/" + repo.DefaultBranch
	case strings.HasPrefix(r.Ref, "refs/"):
		ref = r.Ref
	default:
		if ref = "refs/heads/" + r.Ref; repo.Refs[ref] == "" {
			ref = "refs/tags/" + r.Ref
		}
	}
	if ref != "" {
		sha = repo.Refs[ref]
	}
	if sha == "" {
		return nil, "revision_not_found"
	}
	return &combinev1.ResolveRevisionResponse{
		RepoId: repo.ID, Repo: r.Repo, Ref: ref, CommitSha: sha, TreeSha: m.Commits[sha].Tree,
	}, ""
}

// find walks to a path and counts the entries it reads.
func (m *readModel) find(commit string, path []byte) (e readTreeEntry, scanned int, code string) {
	e = readTreeEntry{Mode: "040000", Oid: m.Commits[commit].Tree}
	if len(path) == 0 {
		return e, 0, ""
	}
	for _, name := range bytes.Split(path, []byte("/")) {
		if e.Mode != "040000" {
			return e, scanned, "path_not_found"
		}
		found := false
		for _, child := range m.Trees[e.Oid] {
			if scanned++; scanned > m.Limits.Entries {
				return e, scanned, "limit_exceeded"
			}
			if found = bytes.Equal(child.Name, name); found {
				e = child
				break
			}
		}
		if !found {
			return e, scanned, "path_not_found"
		}
	}
	return e, scanned, ""
}

var readKinds = map[string]combinev1.RevisionTreeEntryKind{
	"100644": combinev1.RevisionTreeEntryKind_REVISION_TREE_ENTRY_KIND_FILE,
	"100755": combinev1.RevisionTreeEntryKind_REVISION_TREE_ENTRY_KIND_EXECUTABLE,
	"040000": combinev1.RevisionTreeEntryKind_REVISION_TREE_ENTRY_KIND_DIRECTORY,
	"120000": combinev1.RevisionTreeEntryKind_REVISION_TREE_ENTRY_KIND_SYMLINK,
	"160000": combinev1.RevisionTreeEntryKind_REVISION_TREE_ENTRY_KIND_SUBMODULE,
}

func display(b []byte) string { return strings.ToValidUTF8(string(b), "\ufffd") }

func exactPath(path string, pathBytes []byte) []byte {
	if path != "" {
		return []byte(path)
	}
	return pathBytes
}

func (m *readModel) list(r *combinev1.ListRevisionTreeRequest) (proto.Message, string) {
	path := exactPath(r.Path, r.PathBytes)
	bound := func(c readCursor) bool {
		return c.RepoID == r.RepoId && c.CommitSha == r.CommitSha && bytes.Equal(c.Path, path)
	}
	start := 0
	if r.PageToken != "" {
		cursor, ok := m.PageTokens[r.PageToken]
		if !ok || !bound(cursor) {
			return nil, "invalid_request"
		}
		start = cursor.After
	}
	dir, scanned, code := m.find(r.CommitSha, path)
	if code != "" {
		return nil, code
	}
	if dir.Mode != "040000" {
		return nil, "not_a_directory"
	}
	entries := m.Trees[dir.Oid]
	readable := min(len(entries), m.Limits.Entries-scanned)
	if start > readable {
		return nil, "limit_exceeded"
	}
	end := min(start+pageLimit(r.Limit), readable)
	body := &combinev1.ListRevisionTreeResponse{
		RepoId: r.RepoId, CommitSha: r.CommitSha, TreeSha: m.Commits[r.CommitSha].Tree,
		Path: display(path), PathBytes: path, Truncated: end == readable && readable < len(entries),
	}
	if end < readable {
		for token, c := range m.PageTokens {
			if bound(c) && c.After == end {
				body.NextPageToken = token
			}
		}
	}
	for _, e := range entries[start:end] {
		full := e.Name
		if len(path) > 0 {
			full = slices.Concat(path, []byte("/"), e.Name)
		}
		entry := &combinev1.RevisionTreeEntry{
			Path: display(full), Name: display(e.Name), PathBytes: full, NameBytes: e.Name,
			Kind: readKinds[e.Mode], Mode: e.Mode, Oid: e.Oid,
		}
		if e.Mode != "040000" && e.Mode != "160000" {
			entry.SizeBytes = proto.Int64(m.Blobs[e.Oid].Size)
		}
		body.Entries = append(body.Entries, entry)
	}
	return body, ""
}

func (m *readModel) read(r *combinev1.ReadRevisionFileRequest) (proto.Message, string) {
	path := exactPath(r.Path, r.PathBytes)
	file, _, code := m.find(r.CommitSha, path)
	if code != "" {
		return nil, code
	}
	if file.Mode != "100644" && file.Mode != "100755" {
		return nil, "not_a_file"
	}
	blob := m.Blobs[file.Oid]
	length, code := readWindow(blob.Size, r.OffsetBytes, r.MaxBytes, m.Limits.Bytes)
	if code != "" {
		return nil, code
	}
	end := r.OffsetBytes + length
	return &combinev1.ReadRevisionFileResponse{
		RepoId: r.RepoId, CommitSha: r.CommitSha, Path: display(path), PathBytes: path, BlobOid: file.Oid,
		TotalSizeBytes: blob.Size, OffsetBytes: r.OffsetBytes, Content: blob.window(r.OffsetBytes, end), Eof: end == blob.Size,
		IsBinary: bytes.IndexByte(blob.window(0, min(blob.Size, 8000)), 0) >= 0,
	}, ""
}

func readMessage(t *testing.T, name string) proto.Message {
	t.Helper()
	for _, m := range []proto.Message{
		&combinev1.ResolveRevisionResponse{}, &combinev1.ListRevisionTreeResponse{},
		&combinev1.ReadRevisionFileResponse{}, &combinev1.ApiError{},
	} {
		if string(m.ProtoReflect().Descriptor().FullName()) == name {
			return m
		}
	}
	t.Fatalf("unknown type %s", name)
	return nil
}

// checkReadBody reads a body strictly and checks that wire writes the same JSON.
func checkReadBody(t *testing.T, raw json.RawMessage, m proto.Message) {
	t.Helper()
	if err := protojson.Unmarshal(raw, m); err != nil {
		t.Fatalf("%s: %v", raw, err)
	}
	out, err := wire.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	var got, want any
	if json.Unmarshal(out, &got) != nil || json.Unmarshal(raw, &want) != nil || !reflect.DeepEqual(got, want) {
		t.Errorf("wire JSON = %s, want %s", out, raw)
	}
}

func TestCombineRevisionReadSequences(t *testing.T) {
	v := loadRevisionReadVectors(t)
	errors := map[string]*combinev1.ApiError{}
	statuses := map[string]int{"": 200}
	for _, e := range v.Errors {
		body := &combinev1.ApiError{}
		checkReadBody(t, e.Body, body)
		errors[body.Code], statuses[body.Code] = body, e.Status
	}
	seen := map[string]bool{}
	for _, s := range v.Sequences {
		t.Run(s.ID, func(t *testing.T) {
			model := &readModel{readWorld: v.World, cache: map[string]proto.Message{}}
			for i, c := range s.Calls {
				want := readMessage(t, c.Type)
				checkReadBody(t, c.Body, want)
				got, code := model.answer(t, c)
				if code != "" {
					// One body per code: the text can't tell cases apart either.
					got = errors[code]
				}
				seen[code] = true
				if statuses[code] != c.Status || !proto.Equal(got, want) {
					t.Errorf("call %d %.200s (%s, %v)\n got %d %v\nwant %d %v", i, c.Route, c.State, c.Grants, statuses[code], got, c.Status, want)
				}
				if len(c.Request) == 0 || code == "invalid_request" {
					continue
				}
				if req := parseRead(t, c.Route); req != nil {
					wantReq := req.ProtoReflect().New().Interface()
					checkReadBody(t, c.Request, wantReq)
					if !proto.Equal(req, wantReq) {
						t.Errorf("call %d: request = %v, want %v", i, req, wantReq)
					}
				}
			}
		})
	}
	for code := range statuses {
		if !seen[code] && code != "timeout" && code != "internal" {
			t.Errorf("no call answers %q", code)
		}
	}
}

func TestCombineRevisionReadLimits(t *testing.T) {
	v := loadRevisionReadVectors(t)
	if v.CacheControl != "private, no-store" {
		t.Errorf("Cache-Control = %q", v.CacheControl)
	}
	for _, p := range v.PageLimits {
		if got := pageLimit(p.Limit); got != p.Entries {
			t.Errorf("limit %d = %d entries, want %d", p.Limit, got, p.Entries)
		}
	}
	statuses := map[string]int{"": 200, "invalid_request": 400, "limit_exceeded": 413}
	for _, w := range v.Windows {
		n, code := readWindow(w.Total, w.Offset, w.MaxBytes, defaultScannedBytes)
		if eof := code == "" && w.Offset+n == w.Total; statuses[code] != w.Status || n != w.Length || eof != w.EOF {
			t.Errorf("%+v: got %d bytes, eof %v, %q", w, n, eof, code)
		}
	}
}

// An empty file and a directory must stay apart.
func TestCombineRevisionReadSizePresence(t *testing.T) {
	for want, e := range map[string]*combinev1.RevisionTreeEntry{
		`{"size_bytes":"0"}`: {SizeBytes: proto.Int64(0)},
		`{}`:                 {},
	} {
		checkReadBody(t, json.RawMessage(want), &combinev1.RevisionTreeEntry{})
		if raw, err := wire.Marshal(e); err != nil || strings.ReplaceAll(string(raw), " ", "") != want {
			t.Errorf("got %s, %v, want %s", raw, err, want)
		}
	}
}

// The fixture must be in the order that the contract promises.
func TestCombineRevisionReadTreeOrder(t *testing.T) {
	key := func(e readTreeEntry) string {
		if e.Mode == "040000" {
			return string(e.Name) + "/"
		}
		return string(e.Name)
	}
	for oid, tree := range loadRevisionReadVectors(t).World.Trees {
		if !slices.IsSortedFunc(tree, func(a, b readTreeEntry) int { return strings.Compare(key(a), key(b)) }) {
			t.Errorf("tree %s isn't in Git's order", oid)
		}
	}
}
