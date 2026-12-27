package wire_test

import (
	"encoding/json"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

// customMediaStatus is the HTTP status of each code, as custom_media.proto
// documents it.
var customMediaStatus = map[sharkfinv1.CustomMediaErrorCode]int{
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_INVALID_SCOPE:            400,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_INVALID_KIND:             400,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_INVALID_METADATA:         400,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_INVALID_MEDIA:            400,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_FILE_TOO_LARGE:           413,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_DIMENSIONS_EXCEEDED:      400,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_ANIMATION_LIMIT_EXCEEDED: 400,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_QUOTA_EXCEEDED:           409,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_NAME_TAKEN:               409,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_NOT_FOUND:                404,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_ASSET_RETIRED:            410,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_INVALID_SPAN:             400,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_INVALID_STICKER_FALLBACK: 400,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_SELECTOR_CONFLICT:        400,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_INVALID_LIMITS:           400,
	sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_PERMISSION_DENIED:        403,
}

// message is what the types that carry a message with custom emojis share.
type message interface {
	GetBody() string
	GetCustomEmojiSpans() []*sharkfinv1.CustomEmojiSpan
}

// reaction is what the types that name or show one reaction share.
type reaction interface {
	GetEmoji() string
	GetCustomEmojiId() string
}

// spanNames returns the names that the spans cover, and false when the offsets
// break a rule. It doesn't parse Markdown.
func spanNames(m message) ([]string, bool) {
	body := []rune(m.GetBody())
	var names []string
	last := uint32(0)
	for _, s := range m.GetCustomEmojiSpans() {
		if s.Start < last || s.End < s.Start+4 || int(s.End) > len(body) {
			return nil, false
		}
		text := string(body[s.Start:s.End])
		name := strings.Trim(text, ":")
		if text != ":"+name+":" || strings.ContainsAny(name, ": \n`") {
			return nil, false
		}
		names = append(names, name)
		last = s.End
	}
	return names, true
}

func TestCustomMediaVectors(t *testing.T) {
	if got, want := len(customMediaStatus), sharkfinv1.CustomMediaErrorCode(0).Descriptor().Values().Len()-1; got != want {
		t.Errorf("%d codes have a status, want %d", got, want)
	}
	seen, codes := map[string]bool{}, map[sharkfinv1.CustomMediaErrorCode]bool{}
	for _, v := range loadContractVectors(t, "custom_media.json") {
		if seen[v.ID] {
			t.Errorf("%s is there twice", v.ID)
		}
		seen[v.ID] = true
		t.Run(v.ID, func(t *testing.T) {
			if v.Title == "" || len(v.Services) == 0 || len(v.Steps) == 0 {
				t.Fatal("title, services and steps are required")
			}
			for i, s := range v.Steps {
				if code := checkCustomMediaStep(t, v.ID, i, s); code != 0 {
					codes[code] = true
				}
			}
		})
	}
	// The cases that the review of the contract asked for (wi_92a85f6a). Removing
	// one needs that review again.
	for _, id := range []string{
		"upload", "upload-scope", "upload-limits", "permissions", "limits",
		"span-code-points", "span-order", "span-plain-text", "span-asset", "sticker",
		"reaction-routes", "reaction-selector", "reaction-alias", "rename", "retire", "reupload",
		"reaction-retired-remove", "reaction-wake", "redacted", "audit", "image-cache",
	} {
		if !seen[id] {
			t.Errorf("vector %s is missing", id)
		}
	}
	for code := range customMediaStatus {
		if !codes[code] {
			t.Errorf("no vector has %s", code)
		}
	}
}

// checkCustomMediaStep checks a step against the types and returns the error
// code it expects.
func checkCustomMediaStep(t *testing.T, id string, i int, s contractStep) (code sharkfinv1.CustomMediaErrorCode) {
	t.Helper()
	switch s.Kind {
	case "event":
		if s.Description == "" {
			t.Errorf("step %d: an event needs a description", i)
		}
	case "message":
		checkCustomMediaAnswer(t, i, decodeStrict(t, s.MessageType, s.Message))
	case "call":
		if s.Caller == "" || s.Route == "" || s.Expect == nil || s.Expect.HTTPStatus == 0 {
			t.Fatalf("step %d: a call needs caller, route and expect.http_status", i)
		}
		if s.Expect.ResponseType == "" {
			if s.Expect.HTTPStatus != 304 {
				t.Errorf("step %d: only a 304 has no response", i)
			}
			return 0
		}
		res := decodeStrict(t, s.Expect.ResponseType, s.Expect.Response)
		if e, is := res.(*sharkfinv1.CustomMediaError); is {
			code = e.Code
			if want := customMediaStatus[code]; want != s.Expect.HTTPStatus {
				t.Errorf("step %d: %s has status %d, want %d", i, code, s.Expect.HTTPStatus, want)
			}
		} else if s.Expect.HTTPStatus >= 300 {
			t.Errorf("step %d: %s with status %d", i, s.Expect.ResponseType, s.Expect.HTTPStatus)
		}
		checkCustomMediaAnswer(t, i, res)
		if s.UnknownEnumValue {
			// A tolerant reader gets UNSPECIFIED, which the server refuses.
			var m sharkfinv1.UploadCustomMediaRequest
			if err := wire.Unmarshal(s.Request, &m); err != nil || m.Scope != sharkfinv1.CustomMediaScope_CUSTOM_MEDIA_SCOPE_UNSPECIFIED {
				t.Errorf("step %d: read as %s, err %v", i, m.Scope, err)
			}
		} else if s.RequestType != "" {
			checkCustomMediaRequest(t, id, i, decodeStrict(t, s.RequestType, s.Request), code)
		}
	default:
		t.Errorf("step %d: unknown kind %q", i, s.Kind)
	}
	return code
}

// checkCustomMediaRequest checks the rules that need only the request: a request
// that succeeds keeps them, and one that is refused for them breaks them.
func checkCustomMediaRequest(t *testing.T, id string, i int, m proto.Message, code sharkfinv1.CustomMediaErrorCode) {
	t.Helper()
	switch r := m.(type) {
	case *sharkfinv1.UploadCustomMediaRequest:
		fort := r.Scope == sharkfinv1.CustomMediaScope_CUSTOM_MEDIA_SCOPE_FORT && r.TeamId == ""
		if fort == (code == sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_INVALID_SCOPE) {
			t.Errorf("step %d: scope %s, team %q, code %s", i, r.Scope, r.TeamId, code)
		}
	case message:
		_, valid := spanNames(r)
		// The offsets are right there; Markdown or the asset is the reason.
		other := id == "span-plain-text" || id == "span-asset"
		if want := other || code != sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_INVALID_SPAN; valid != want {
			t.Errorf("step %d: valid offsets: got %v, want %v", i, valid, want)
		}
	case reaction:
		one := (r.GetEmoji() == "") != (r.GetCustomEmojiId() == "")
		if one == (code == sharkfinv1.CustomMediaErrorCode_CUSTOM_MEDIA_ERROR_CODE_SELECTOR_CONFLICT) {
			t.Errorf("step %d: exactly one selector: %v, code %s", i, one, code)
		}
	}
}

// checkCustomMediaAnswer checks what Sharkfin sends.
func checkCustomMediaAnswer(t *testing.T, i int, m proto.Message) {
	t.Helper()
	if n, is := m.(*commonv1.Notification); is {
		raw, err := json.Marshal(n.Metadata.AsMap())
		if err != nil {
			t.Fatal(err)
		}
		var meta sharkfinv1.ReactionWakeMetadata
		if err := wire.Unmarshal(raw, &meta); err != nil {
			t.Fatal(err)
		}
		if meta.Kind != "reaction" || n.Id != "rxn:90" || meta.ReactionId != 90 || meta.TargetId != 41 || meta.TargetSeq != 7 || meta.CustomEmojiId == "" {
			t.Errorf("step %d: metadata %v", i, &meta)
		}
		m = &meta
	}
	if msg, is := m.(message); is && msg.GetBody() != "" {
		names, ok := spanNames(msg)
		if !ok {
			t.Fatalf("step %d: spans don't fit the body", i)
		}
		for j, s := range msg.GetCustomEmojiSpans() {
			if s.AssetId != "" && s.FallbackName != names[j] || s.AssetId == "" && s.FallbackName != "" {
				t.Errorf("step %d: fallback_name %q over %q", i, s.FallbackName, names[j])
			}
		}
	}
	checkCustomMediaRefs(t, i, m.ProtoReflect())
}

// checkCustomMediaRefs checks every asset and reaction in m, at any depth.
func checkCustomMediaRefs(t *testing.T, i int, r protoreflect.Message) {
	t.Helper()
	m := r.Interface()
	if a, is := m.(interface {
		GetRetired() bool
		GetMediaUrl() string
		GetStillUrl() string
		GetAnimated() bool
	}); is {
		redacted := false
		if ref, is := m.(*sharkfinv1.CustomMediaRef); is && ref.Redacted {
			redacted = true
			if !proto.Equal(ref, &sharkfinv1.CustomMediaRef{Kind: ref.Kind, Redacted: true}) {
				t.Errorf("step %d: a redacted asset shows %v", i, ref)
			}
		}
		image := !a.GetRetired() && !redacted
		if (a.GetMediaUrl() != "") != image || (a.GetStillUrl() != "") != (image && a.GetAnimated()) {
			t.Errorf("step %d: wrong URLs: %v", i, a)
		}
	}
	if x, is := m.(interface {
		reaction
		GetCustomEmoji() *sharkfinv1.CustomMediaRef
	}); is {
		ref, want := x.GetCustomEmoji(), ""
		switch {
		case ref.GetRedacted():
			want = ":emoji:"
		case ref != nil:
			want = ":" + ref.Name + ":"
		}
		if x.GetCustomEmojiId() != ref.GetId() || ref != nil && x.GetEmoji() != want {
			t.Errorf("step %d: reaction %q with ID %q and asset %v", i, x.GetEmoji(), x.GetCustomEmojiId(), ref)
		}
	}
	r.Range(func(f protoreflect.FieldDescriptor, v protoreflect.Value) bool {
		if f.Message() == nil || f.IsMap() {
			return true
		}
		if !f.IsList() {
			checkCustomMediaRefs(t, i, v.Message())
			return true
		}
		for j := range v.List().Len() {
			checkCustomMediaRefs(t, i, v.List().Get(j).Message())
		}
		return true
	})
}

// TestCustomMediaUploaderIsPrivate checks that only the audit record can say who
// uploaded an asset.
func TestCustomMediaUploaderIsPrivate(t *testing.T) {
	msgs := sharkfinv1.File_workfort_sharkfin_v1_custom_media_proto.Messages()
	for i := range msgs.Len() {
		m := msgs.Get(i)
		if m.Name() == "CustomMediaAuditRecord" {
			continue
		}
		for j := range m.Fields().Len() {
			f := m.Fields().Get(j)
			if strings.HasSuffix(string(f.Name()), "_by") {
				t.Errorf("%s names a person", f.FullName())
			}
			if f.Message() != nil && f.Message().Name() == "CustomMediaAuditRecord" && m.Name() != "ListCustomMediaAuditResponse" {
				t.Errorf("%s has audit data", f.FullName())
			}
		}
	}
}

// A body from before custom emojis reads as one without any, and what a message
// or Unicode reaction looks like on the wire doesn't change.
func TestCustomMediaOldBodies(t *testing.T) {
	for _, c := range []struct {
		body string
		msg  proto.Message
	}{
		{`{"body":":wave:"}`, &sharkfinv1.SendMessageRequest{}},
		{`{"channel":"design","body":":wave:"}`, &sharkfinv1.SocketSendMessageRequest{}},
		{`{"id":"1","seq":"1","body":":wave:"}`, &sharkfinv1.ChannelMessage{}},
		{`{"id":"1","seq":"1","body":":wave:"}`, &sharkfinv1.NewMessage{}},
		{`{"emoji":"🎉","toggle":true}`, &sharkfinv1.AddReactionRequest{}},
		{`{"message_id":"1","emoji":"🎉"}`, &sharkfinv1.ReactToMessageRequest{}},
		{`{"emoji":"🎉","count":1,"users":["ada"]}`, &sharkfinv1.ReactionGroup{}},
		{`{"message_id":"1","emoji":"🎉"}`, &sharkfinv1.ReactionChanged{}},
		{`{"message":"no"}`, &sharkfinv1.SocketError{}},
	} {
		decodeReencode(t, c.body, c.msg, c.body)
	}
}
