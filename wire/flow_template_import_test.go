package wire_test

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"maps"
	"net/url"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"
	"unicode"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

type bundleVector struct {
	ID              string
	Bundle          json.RawMessage
	Canonical       string
	BundleDigest    string `json:"bundle_digest"`
	BundleSizeBytes uint32 `json:"bundle_size_bytes"`
}

type templateImportVectors struct {
	MaxBundleBytes int      `json:"max_bundle_bytes"`
	ReservedFields []string `json:"reserved_fields"`
	Bundles        []bundleVector
	RefusedBytes   []struct{ ID, Why, Bytes string } `json:"refused_bytes"`
	InvalidBundles []struct {
		ID       string
		Path     []any
		Value    any
		Location string
	} `json:"invalid_bundles"`
	Requests []struct {
		ID     string
		Body   json.RawMessage
		Status int
		Code   string
	}
	Responses []struct {
		ID, Bundle string
		Status     int
		Body       json.RawMessage
	}
}

func loadTemplateImportVectors(t *testing.T) templateImportVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/flow_template_import_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	dec := json.NewDecoder(bytes.NewReader(raw))
	dec.UseNumber()
	var v templateImportVectors
	if err := dec.Decode(&v); err != nil {
		t.Fatal(err)
	}
	if len(v.Bundles) != 2 || len(v.RefusedBytes) == 0 || len(v.InvalidBundles) == 0 || len(v.Requests) == 0 || len(v.Responses) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

func canonicalJSON(t *testing.T, raw []byte) string {
	t.Helper()
	dec := json.NewDecoder(bytes.NewReader(raw))
	dec.UseNumber()
	var doc any
	if err := dec.Decode(&doc); err != nil {
		t.Fatal(err)
	}
	var b strings.Builder
	writeJCS(t, &b, doc)
	return b.String()
}

var errBundleForm = errors.New("not the one form of a bundle")

// readBundle reads a bundle as workflow_bundle.proto says, "One form, byte for byte".
func readBundle(t *testing.T, raw string) (*flowv1.WorkflowBundle, error) {
	t.Helper()
	var b flowv1.WorkflowBundle
	if err := protojson.Unmarshal([]byte(raw), &b); err != nil { // refuses unknown and repeated keys
		return nil, err
	}
	again, err := wire.Marshal(&b)
	if err != nil {
		return nil, err
	}
	if canonicalJSON(t, again) != raw {
		return nil, errBundleForm
	}
	return &b, nil
}

func decodeBundle(t *testing.T, raw string) *flowv1.WorkflowBundle {
	t.Helper()
	b, err := readBundle(t, raw)
	if err != nil {
		t.Fatal(err)
	}
	return b
}

func TestWorkflowBundleForm(t *testing.T) {
	v := loadTemplateImportVectors(t)
	for _, x := range v.Bundles {
		t.Run(x.ID, func(t *testing.T) {
			b := decodeBundle(t, x.Canonical)
			checkBinary(t, b)
			if got := canonicalJSON(t, x.Bundle); got != x.Canonical {
				t.Errorf("canonical:\n got %s\nwant %s", got, x.Canonical)
			}
			if got := sha256Digest([]byte(x.Canonical)); got != x.BundleDigest {
				t.Errorf("digest %s, want %s", got, x.BundleDigest)
			}
			if len(x.Canonical) != int(x.BundleSizeBytes) || len(x.Canonical) > v.MaxBundleBytes {
				t.Errorf("size %d, want %d", len(x.Canonical), x.BundleSizeBytes)
			}
			if p := bundleProblems(b, v.ReservedFields); len(p) > 0 {
				t.Errorf("problems: %q", p)
			}
		})
	}
	for _, x := range v.RefusedBytes {
		t.Run(x.ID, func(t *testing.T) {
			if _, err := readBundle(t, x.Bytes); err == nil {
				t.Errorf("accepted: %s", x.Why)
			}
		})
	}
}

// The release-approval bundle uses every field, so a new one needs a vector.
func TestWorkflowBundleVectorIsComplete(t *testing.T) {
	seen := map[protoreflect.FullName]bool{}
	var walk func(protoreflect.Message)
	walk = func(m protoreflect.Message) {
		m.Range(func(f protoreflect.FieldDescriptor, v protoreflect.Value) bool {
			seen[f.FullName()] = true
			switch {
			case f.Message() == nil || f.IsMap():
			case f.IsList():
				for i := range v.List().Len() {
					walk(v.List().Get(i).Message())
				}
			default:
				walk(v.Message())
			}
			return true
		})
	}
	for _, b := range loadTemplateImportVectors(t).Bundles {
		walk(decodeBundle(t, b.Canonical).ProtoReflect())
	}
	// Parts that say no more than the others of their kind.
	const pkg = "workfort.flow.v1."
	for _, name := range []protoreflect.FullName{
		"WorkflowBundleApproval.require_signature", "WorkflowBundleApproval.allow_non_approver_close",
		"WorkflowBundleRule.schedule", "WorkflowBundleRule.floor",
		"WorkflowBundleRuleAction.create_item", "WorkflowBundleRuleAction.transition", "WorkflowBundleRuleAction.post",
		"WorkflowBundleRuleAction.link", "WorkflowBundleRuleAction.restart_worker",
		"WorkflowBundleUpdateFields.item", "WorkflowBundleUpdateFields.link_type",
		"WorkflowFieldHint.description", "WorkflowPreviewExample.description",
	} {
		seen[pkg+name] = true
	}
	md := (&flowv1.WorkflowBundle{}).ProtoReflect().Descriptor()
	visited := map[protoreflect.FullName]bool{}
	var fields func(protoreflect.MessageDescriptor)
	fields = func(md protoreflect.MessageDescriptor) {
		if visited[md.FullName()] || md.IsMapEntry() {
			return
		}
		visited[md.FullName()] = true
		for i := range md.Fields().Len() {
			f := md.Fields().Get(i)
			if !seen[f.FullName()] {
				t.Errorf("%s is in no vector", f.FullName())
			}
			if f.Message() != nil && seen[f.FullName()] && used(seen, f.Message()) {
				fields(f.Message())
			}
			// A bundle has no open value, and no number that languages write differently.
			if k := f.Kind(); k != protoreflect.StringKind && k != protoreflect.BoolKind && k != protoreflect.Uint32Kind && k != protoreflect.MessageKind {
				t.Errorf("%s is a %s", f.FullName(), k)
			}
			if f.Message() != nil && !strings.HasPrefix(string(f.Message().FullName()), pkg) {
				t.Errorf("%s is a %s", f.FullName(), f.Message().FullName())
			}
		}
	}
	fields(md)
}

func used(seen map[protoreflect.FullName]bool, md protoreflect.MessageDescriptor) bool {
	for i := range md.Fields().Len() {
		if seen[md.Fields().Get(i).FullName()] {
			return true
		}
	}
	return false
}

// setPath sets the value at path in doc, or removes it if the value is nil.
func setPath(doc any, path []any, value any) any {
	if len(path) == 0 {
		return value
	}
	switch k := path[0].(type) {
	case string:
		m := doc.(map[string]any)
		if x := setPath(m[k], path[1:], value); x == nil {
			delete(m, k)
		} else {
			m[k] = x
		}
	case json.Number:
		i, _ := k.Int64()
		l := doc.([]any)
		l[i] = setPath(l[i], path[1:], value)
	}
	return doc
}

func TestWorkflowBundleRules(t *testing.T) {
	v := loadTemplateImportVectors(t)
	for _, x := range v.InvalidBundles {
		t.Run(x.ID, func(t *testing.T) {
			dec := json.NewDecoder(strings.NewReader(v.Bundles[1].Canonical))
			dec.UseNumber()
			var doc any
			if err := dec.Decode(&doc); err != nil {
				t.Fatal(err)
			}
			var raw strings.Builder
			writeJCS(t, &raw, setPath(doc, x.Path, x.Value))
			if got := bundleProblems(decodeBundle(t, raw.String()), v.ReservedFields); !slices.Contains(got, x.Location) {
				t.Errorf("problems %q, want one at %s", got, x.Location)
			}
		})
	}
}

var (
	bundleKeyRE    = regexp.MustCompile(`^[a-z0-9][a-z0-9_-]{0,62}$`)
	bundleNameRE   = regexp.MustCompile(`^[a-z][a-z0-9_]{0,62}$`)
	flowIDRE       = regexp.MustCompile(`^(ae|apr|bot|ext|flk|hk|ic|ih|ins|polr|prj|prv|rm|stp|th|tpl|tr|trn|voc|wf|wi)_`)
	localGuardRE   = regexp.MustCompile(`\b(actor|instance|milestone_id|milestone_key)\b`)
	bundleNumberRE = regexp.MustCompile(`^-?(0|[1-9][0-9]{0,14})(\.[0-9]{1,6})?$`)
	placeholderRE  = regexp.MustCompile(`^\s*` + placeholderArg + `\s*(\|\s*(trimPrefix|trimSuffix|default|truncate|lower|upper|trim|code)\s*(\(\s*` + placeholderArg + `\s*\)\s*)?)*$`)
	upstreamRE     = regexp.MustCompile(`^upstream\.(pull_request|ci)\.(\*|[a-z0-9_]+)$`)
)

const placeholderArg = `("[^"]*"|'[^']*'|[0-9]+|[A-Za-z_][A-Za-z0-9_-]*(\.[A-Za-z_][A-Za-z0-9_-]*)*)`

var bundleTriggers = []string{
	"item.created", "item.entered_step", "item.left_step", "item.unblocked", "item.stale", "gate.approved", "gate.rejected",
	"instance.idle", "schedule", "upstream.release.ready", "upstream.release.failed", "upstream.issue.opened",
}

// bundleHooks has the allowed hooks with their fields, the required ones first and
// optional ones after "?".
var bundleHooks = map[string]string{
	"chat post_message": "channel_slot text ? mention_field", "nexus submit_job": "job_slot",
	"git-forge require_commits": "", "git-forge publish_branch": "", "git-forge open_pr": "", "git-forge merge_pr": "",
	"git-forge comment_issue": "text", "git-forge close_issue": "",
	"flow close_without_publishing": "", "flow rework_open_pr": "", "flow rework_from_review": "", "flow require_reason": "",
}

var bundleBlocks = map[string]string{
	"facts": "fields", "text": "? text field", "checklist": "field", "progress": "field", "images": "", "files": "", "links": "links", "response": "field",
}

var multilineFields = []string{"description", "prompt", "text", "failure_notice", "question"}

func validPlaceholders(s string) bool {
	for {
		before, rest, open := strings.Cut(s, "{{")
		if strings.Contains(before, "}}") {
			return false
		}
		if !open {
			return true
		}
		in, after, closed := strings.Cut(rest, "}}")
		if !closed || !placeholderRE.MatchString(in) {
			return false
		}
		s = after
	}
}

func hiddenCharacter(s string, multiline bool) bool {
	return strings.ContainsFunc(s, func(r rune) bool {
		if r == '\uFE0F' || multiline && r == '\n' {
			return false
		}
		return unicode.In(r, unicode.Cc, unicode.Cf, unicode.Zl, unicode.Zp, unicode.Other_Default_Ignorable_Code_Point, unicode.Variation_Selector)
	})
}

// bundleProblems checks the rules of workflow_bundle.proto that the vectors cover and
// returns where the problems are. It is no full validator: Flow's also compiles the
// expressions.
func bundleProblems(b *flowv1.WorkflowBundle, reserved []string) []string {
	var out []string
	bad := func(wrong bool, format string, args ...any) {
		if wrong {
			out = append(out, fmt.Sprintf(format, args...))
		}
	}
	var text func(protoreflect.Message, string)
	text = func(m protoreflect.Message, at string) {
		m.Range(func(f protoreflect.FieldDescriptor, v protoreflect.Value) bool {
			path := strings.TrimPrefix(at+"."+string(f.Name()), ".")
			multiline := slices.Contains(multilineFields, string(f.Name()))
			one := func(v protoreflect.Value, path string) {
				if f.Message() != nil {
					text(v.Message(), path)
				} else if f.Kind() == protoreflect.StringKind {
					bad(hiddenCharacter(v.String(), multiline), "%s", path)
				}
			}
			switch {
			case f.IsMap():
				v.Map().Range(func(k protoreflect.MapKey, v protoreflect.Value) bool {
					bad(hiddenCharacter(k.String()+v.String(), true), "%s.%s", path, k)
					return true
				})
			case f.IsList():
				for i := range v.List().Len() {
					one(v.List().Get(i), fmt.Sprintf("%s[%d]", path, i))
				}
			default:
				one(v, path)
			}
			return true
		})
	}
	text(b.ProtoReflect(), "")

	bad(b.SchemaVersion != 1, "schema_version")
	bad(!bundleKeyRE.MatchString(b.Key) || flowIDRE.MatchString(b.Key), "key")
	bad(strings.TrimSpace(b.Name) == "", "name")
	bad(len(b.Steps) == 0 || len(b.Steps) > 64, "steps")

	steps, transitions, kinds, usedSlots := map[string]bool{}, map[string]bool{}, map[string]string{}, map[string]bool{}
	for i, s := range b.Steps {
		bad(!bundleKeyRE.MatchString(s.Key) || steps[s.Key], "steps[%d].key", i)
		steps[s.Key] = true
	}
	for i, s := range b.Slots {
		bad(!bundleNameRE.MatchString(s.Key) || kinds[s.Key] != "", "slots[%d].key", i)
		bad(!slices.Contains([]string{"role", "agent", "channel", "job"}, s.Kind), "slots[%d].kind", i)
		bad(s.Optional && s.Kind == "role", "slots[%d].optional", i)
		kinds[s.Key] = s.Kind
	}
	slot := func(key, kind string, required bool, format string, args ...any) {
		usedSlots[key] = true
		bad(key == "" && required || key != "" && kinds[key] != kind, format, args...)
	}
	writes := func(fields map[string]string, at string) {
		for _, k := range slices.Sorted(maps.Keys(fields)) {
			bad(!bundleNameRE.MatchString(k) || slices.Contains(reserved, k) || !validPlaceholders(fields[k]), "%s.%s", at, k)
		}
	}
	expression := func(s, at string) { bad(len(s) > 1000 || localGuardRE.MatchString(s), "%s", at) }
	message := func(s string, at string) {
		bad(strings.TrimSpace(s) == "" || len([]rune(s)) > 4000 || !validPlaceholders(s), "%s", at)
	}

	for i, s := range b.Steps {
		at := fmt.Sprintf("steps[%d]", i)
		bad(s.Type != "task" && s.Type != "gate", "%s.type", at)
		bad((s.Type == "gate") != (s.Approval != nil), "%s.approval", at)
		if a := s.Approval; a != nil {
			bad(a.Mode != "any" && a.Mode != "unanimous", "%s.approval.mode", at)
			bad(a.RequiredApprovers < 1, "%s.approval.required_approvers", at)
			slot(a.ApproverRoleSlot, "role", false, "%s.approval.approver_role_slot", at)
			bad(a.RejectionStep != "" && !steps[a.RejectionStep], "%s.approval.rejection_step", at)
			bad(a.SubjectKind != "" && a.SubjectKind != "work_item_content", "%s.approval.subject_kind", at)
		}
		if w := s.TimedWake; w != nil {
			bad(!bundleNameRE.MatchString(w.AtField), "%s.timed_wake.at_field", at)
			slot(w.AgentSlot, "agent", false, "%s.timed_wake.agent_slot", at)
			message(w.Prompt, at+".timed_wake.prompt")
		}
	}
	for i, tr := range b.Transitions {
		at := fmt.Sprintf("transitions[%d]", i)
		bad(!bundleKeyRE.MatchString(tr.Key) || transitions[tr.Key], "%s.key", at)
		transitions[tr.Key] = true
		bad(!steps[tr.FromStep], "%s.from_step", at)
		bad(!steps[tr.ToStep], "%s.to_step", at)
		expression(tr.Guard, at+".guard")
		slot(tr.RequiredRoleSlot, "role", false, "%s.required_role_slot", at)
	}
	only := func(m protoreflect.Message, allowed, at string, always ...string) {
		needed, more, _ := strings.Cut(allowed, "?")
		for i := range m.Descriptor().Fields().Len() {
			f := m.Descriptor().Fields().Get(i)
			name := string(f.Name())
			if slices.Contains(always, name) {
				continue
			}
			need := slices.Contains(strings.Fields(needed), name)
			may := need || slices.Contains(strings.Fields(more), name)
			bad(need && !m.Has(f) || !may && m.Has(f), "%s.%s", at, name)
		}
	}
	for i, h := range b.Hooks {
		at := fmt.Sprintf("hooks[%d]", i)
		bad(!transitions[h.Transition], "%s.transition", at)
		allowed, ok := bundleHooks[h.AdapterType+" "+h.Action]
		bad(!ok, "%s.action", at)
		if ok {
			only(h.ProtoReflect(), allowed, at, "transition", "adapter_type", "action")
		}
		slot(h.ChannelSlot, "channel", false, "%s.channel_slot", at)
		slot(h.JobSlot, "job", false, "%s.job_slot", at)
		bad(!validPlaceholders(h.Text), "%s.text", at)
		bad(h.MentionField != "" && !bundleNameRE.MatchString(h.MentionField), "%s.mention_field", at)
	}
	for i, r := range b.StarterRules {
		at := fmt.Sprintf("starter_rules[%d]", i)
		bad(!bundleKeyRE.MatchString(r.Key), "%s.key", at)
		bad(!slices.Contains(bundleTriggers, r.On) && !upstreamRE.MatchString(r.On), "%s.on", at)
		bad((r.On == "schedule") != (r.Schedule != ""), "%s.schedule", at)
		bad((r.On == "item.stale") != (r.After != ""), "%s.after", at)
		expression(r.When, at+".when")
		bad(!validPlaceholders(r.FailureNotice), "%s.failure_notice", at)
		bad(len(r.Actions) == 0 || len(r.Actions) > 10, "%s.actions", at)
		for j, a := range r.Actions {
			at := fmt.Sprintf("%s.actions[%d]", at, j)
			switch k := a.Kind.(type) {
			case nil:
				bad(true, "%s", at)
			case *flowv1.WorkflowBundleRuleAction_CreateItem:
				message(k.CreateItem.Title, at+".create_item.title")
				writes(k.CreateItem.Fields, at+".create_item.fields")
			case *flowv1.WorkflowBundleRuleAction_Transition:
				bad(!transitions[k.Transition.Transition], "%s.transition.transition", at)
			case *flowv1.WorkflowBundleRuleAction_UpdateFields:
				writes(k.UpdateFields.Fields, at+".update_fields.fields")
			case *flowv1.WorkflowBundleRuleAction_Post:
				slot(k.Post.ChannelSlot, "channel", true, "%s.post.channel_slot", at)
				message(k.Post.Text, at+".post.text")
				for n, m := range k.Post.MentionSlots {
					slot(m, "agent", true, "%s.post.mention_slots[%d]", at, n)
				}
			case *flowv1.WorkflowBundleRuleAction_GateCard:
				slot(k.GateCard.ChannelSlot, "channel", true, "%s.gate_card.channel_slot", at)
				bad(!validPlaceholders(k.GateCard.Question), "%s.gate_card.question", at)
				for n, o := range k.GateCard.Options {
					bad(o.Action != "approve" && o.Action != "reject", "%s.gate_card.options[%d].action", at, n)
					bad(o.Transition != "" && (o.Action != "approve" || !transitions[o.Transition]), "%s.gate_card.options[%d].transition", at, n)
				}
			case *flowv1.WorkflowBundleRuleAction_Wake:
				slot(k.Wake.AgentSlot, "agent", true, "%s.wake.agent_slot", at)
				bad(strings.TrimSpace(k.Wake.Prompt) == "" || strings.Contains(k.Wake.Prompt, "{{"), "%s.wake.prompt", at)
			}
		}
	}
	for i, s := range b.Slots {
		bad(!usedSlots[s.Key], "slots[%d]", i)
	}

	hints := map[string]*flowv1.WorkflowFieldHint{}
	if u := b.UiConfig; u != nil {
		views := []string{"kanban", "list"}
		bad(u.DefaultView != "" && !slices.Contains(views, u.DefaultView), "ui_config.default_view")
		for i, s := range u.Views {
			bad(!slices.Contains(views, s), "ui_config.views[%d]", i)
		}
		for i, s := range u.CollapsedSteps {
			bad(!steps[s], "ui_config.collapsed_steps[%d]", i)
		}
		for i, h := range u.FieldHints {
			bad(!bundleNameRE.MatchString(h.Key) || hints[h.Key] != nil, "ui_config.field_hints[%d].key", i)
			bad((h.Type == "enum") != (len(h.Options) > 0), "ui_config.field_hints[%d].options", i)
			hints[h.Key] = h
		}
		for i, c := range u.ContentBlocks {
			at := fmt.Sprintf("ui_config.content_blocks[%d]", i)
			allowed, ok := bundleBlocks[c.Type]
			bad(!ok, "%s.type", at)
			if ok {
				only(c.ProtoReflect(), allowed, at, "type", "label")
			}
			bad(c.Type == "text" && (c.Text == "") == (c.Field == ""), "%s", at)
			bad(len(c.Fields) > 4, "%s.fields", at)
			for j, l := range c.Links {
				p, err := url.Parse(l.Url)
				bad(err != nil || p.Scheme != "https" || p.Host == "" || p.User != nil, "%s.links[%d].url", at, j)
			}
		}
	}
	example := func(e *flowv1.WorkflowPreviewExample, at string) {
		bad(!steps[e.Step], "%s.step", at)
		for j, f := range e.Fields {
			h := hints[f.Key]
			bad(h == nil, "%s.fields[%d].key", at, j)
			if h == nil {
				continue
			}
			ok := false
			switch x := f.Value.(type) {
			case *flowv1.WorkflowPreviewField_Text:
				ok = h.Type == "string" || h.Type == "markdown" || h.Type == "enum" && slices.Contains(h.Options, x.Text)
			case *flowv1.WorkflowPreviewField_TextList:
				ok = h.Type == "string_list"
			case *flowv1.WorkflowPreviewField_Number:
				ok = h.Type == "number" && bundleNumberRE.MatchString(x.Number)
			case *flowv1.WorkflowPreviewField_Boolean:
				ok = h.Type == "boolean"
			}
			bad(!ok, "%s.fields[%d]", at, j)
		}
	}
	screens, examples := map[string]bool{}, 0
	for i, s := range b.PreviewScreens {
		at := fmt.Sprintf("preview_screens[%d]", i)
		bad(strings.TrimSpace(s.Name) == "" || len([]rune(s.Name)) > 120 || screens[s.Name], "%s.name", at)
		screens[s.Name] = true
		bad(!slices.Contains([]string{"list", "board", "item", "form"}, s.Kind), "%s.kind", at)
		bad((s.Kind == "item" || s.Kind == "form") && len(s.Items) != 1, "%s.items", at)
		examples += len(s.Items)
		for j, e := range s.Items {
			example(e, fmt.Sprintf("%s.items[%d]", at, j))
		}
	}
	bad(len(b.PreviewScreens) > 8 || examples > 12, "preview_screens")
	return out
}

// importSummary is what Flow answers about a bundle (TemplateImportSummary).
func importSummary(b *flowv1.WorkflowBundle) *flowv1.TemplateImportSummary {
	s := &flowv1.TemplateImportSummary{
		Name: b.Name, Description: b.Description, Hooks: b.Hooks, StarterRules: b.StarterRules, Slots: b.Slots,
	}
	effects := map[string][]string{}
	effect := func(name, source string) {
		if !slices.Contains(effects[name], source) {
			effects[name] = append(effects[name], source)
		}
	}
	prompt := func(source, kind, slot, text string) {
		s.Prompts = append(s.Prompts, &flowv1.TemplateImportPrompt{Source: source, Kind: kind, Slot: slot, Text: text})
	}
	for _, st := range b.Steps {
		if st.Approval != nil {
			s.Gates = append(s.Gates, &flowv1.TemplateImportGate{Step: st.Key, Name: st.Name, Approval: st.Approval})
		}
		if w := st.TimedWake; w != nil {
			effect("wake_agent", "step:"+st.Key)
			prompt("step:"+st.Key, "timed_wake", w.AgentSlot, w.Prompt)
		}
	}
	for _, tr := range b.Transitions {
		source := "transition:" + tr.Key
		if tr.Guard != "" || tr.RequiredRoleSlot != "" {
			s.GuardedTransitions = append(s.GuardedTransitions, tr)
		}
		for _, h := range b.Hooks {
			if h.Transition != tr.Key {
				continue
			}
			switch h.Action {
			case "post_message":
				prompt(source, "message", h.ChannelSlot, h.Text)
				effect(h.Action, source)
			case "comment_issue":
				prompt(source, "issue_comment", "", h.Text)
				effect(h.Action, source)
			case "submit_job", "publish_branch", "open_pr", "merge_pr", "close_issue":
				effect(h.Action, source)
			}
			if h.MentionField != "" {
				effect("wake_agent", source)
			}
		}
	}
	for _, r := range b.StarterRules {
		source := "rule:" + r.Key
		for _, a := range r.Actions {
			switch k := a.Kind.(type) {
			case *flowv1.WorkflowBundleRuleAction_CreateItem:
				effect("create_item", source)
			case *flowv1.WorkflowBundleRuleAction_RestartWorker:
				effect("restart_worker", source)
			case *flowv1.WorkflowBundleRuleAction_Post:
				effect("post_message", source)
				if len(k.Post.MentionSlots) > 0 {
					effect("wake_agent", source)
				}
				prompt(source, "message", k.Post.ChannelSlot, k.Post.Text)
			case *flowv1.WorkflowBundleRuleAction_GateCard:
				effect("gate_card", source)
				prompt(source, "question", k.GateCard.ChannelSlot, k.GateCard.Question)
			case *flowv1.WorkflowBundleRuleAction_Wake:
				effect("wake_agent", source)
				prompt(source, "wake", k.Wake.AgentSlot, k.Wake.Prompt)
			}
		}
		if r.FailureNotice != "" {
			prompt(source, "failure_notice", "", r.FailureNotice)
		}
	}
	for _, name := range slices.Sorted(maps.Keys(effects)) {
		c := &flowv1.TemplateImportCapability{Effect: name, UsedBy: effects[name]}
		if name == "merge_pr" {
			c.Permission = "forge:merge"
		}
		s.Capabilities = append(s.Capabilities, c)
	}
	return s
}

// previewSummary is what Armory writes about the same bundle.
func previewSummary(b *flowv1.WorkflowBundle) *armoryv1.WorkflowPreviewSummary {
	s := importSummary(b)
	out := &armoryv1.WorkflowPreviewSummary{
		StepCount: uint32(len(b.Steps)), GateCount: uint32(len(s.Gates)), TransitionCount: uint32(len(b.Transitions)),
		HookCount: uint32(len(b.Hooks)), StarterRuleCount: uint32(len(b.StarterRules)), SlotCount: uint32(len(b.Slots)),
	}
	for _, c := range s.Capabilities {
		out.Effects = append(out.Effects, c.Effect)
	}
	return out
}

func TestImportTemplateRequests(t *testing.T) {
	v := loadTemplateImportVectors(t)
	entry := loadWorkflowVectors(t).Entries[0].EntryDigest
	bundle := v.Bundles[1].BundleDigest
	for _, x := range v.Requests {
		t.Run(x.ID, func(t *testing.T) {
			var r flowv1.ImportTemplateRequest
			status, code := 201, ""
			if err := protojson.Unmarshal(x.Body, &r); err != nil { // refuses unknown keys, such as url
				status, code = 422, "invalid_request"
			} else {
				checkBinary(t, &r)
				raw, err := wire.Marshal(&r)
				if err != nil {
					t.Fatal(err)
				}
				if !sameJSON(t, raw, x.Body) {
					t.Errorf("changes:\n got %s\nwant %s", raw, x.Body)
				}
				key := r.GetKeyOverride()
				switch {
				case r.SourceId == "" || r.EntryId == "" || !sha256DigestRE.MatchString(r.ExpectedDigest),
					r.ExpectedBundleDigest != nil && !sha256DigestRE.MatchString(r.GetExpectedBundleDigest()),
					r.KeyOverride != nil && (!bundleKeyRE.MatchString(key) || flowIDRE.MatchString(key)):
					status, code = 422, "invalid_request"
				case r.SourceId != "cat_7f3a":
					status, code = 404, "source_not_approved"
				case r.EntryId != "release-approval":
					status, code = 404, "entry_not_found"
				case r.ExpectedDigest != entry:
					status, code = 409, "entry_digest_mismatch"
				case r.ExpectedBundleDigest != nil && r.GetExpectedBundleDigest() != bundle:
					status, code = 409, "bundle_digest_mismatch"
				case r.DryRun:
					status = 200
				case key == "taken":
					status, code = 409, "key_taken"
				}
			}
			if status != x.Status || code != x.Code {
				t.Errorf("%d %q, want %d %q", status, code, x.Status, x.Code)
			}
		})
	}
}

func TestImportTemplateResponses(t *testing.T) {
	v := loadTemplateImportVectors(t)
	entry := loadWorkflowVectors(t).Entries[0].EntryDigest
	bundles := map[string]bundleVector{}
	for _, b := range v.Bundles {
		bundles[b.ID] = b
	}
	for _, x := range v.Responses {
		t.Run(x.ID, func(t *testing.T) {
			var r flowv1.ImportTemplateResponse
			if err := protojson.Unmarshal(x.Body, &r); err != nil {
				t.Fatal(err)
			}
			checkBinary(t, &r)
			raw, err := wire.Marshal(&r)
			if err != nil {
				t.Fatal(err)
			}
			if !sameJSON(t, raw, x.Body) {
				t.Errorf("changes:\n got %s\nwant %s", raw, x.Body)
			}
			b := bundles[x.Bundle]
			if r.EntryDigest != entry || r.Provenance.EntryDigest != entry || r.BundleDigest != b.BundleDigest || r.Provenance.BundleDigest != b.BundleDigest {
				t.Error("the digests aren't those of the published workflow")
			}
			decoded := decodeBundle(t, b.Canonical)
			if want := importSummary(decoded); !proto.Equal(r.Summary, want) {
				t.Errorf("summary:\n got %v\nwant %v", r.Summary, want)
			}
			dry := strings.HasPrefix(x.ID, "dry-run")
			if dry != (r.Template == nil) || dry != (r.Provenance.ImportedAt == nil) || r.KeyTaken && !dry {
				t.Error("a dry run has no template and no time, and only it says key_taken")
			}
			if r.Template == nil {
				return
			}
			if r.Template.Key != r.TemplateKey {
				t.Errorf("key %q, want %q", r.Template.Key, r.TemplateKey)
			}
			// What needs a slot names it: an empty role would mean anyone.
			for i, s := range decoded.Steps {
				if a := s.Approval; a != nil && r.Template.Steps[i].Approval.ApproverRoleId != "slot:"+a.ApproverRoleSlot {
					t.Errorf("step %s: approver role %q", s.Key, r.Template.Steps[i].Approval.ApproverRoleId)
				}
			}
			for i, tr := range decoded.Transitions {
				if tr.RequiredRoleSlot != "" && r.Template.Transitions[i].RequiredRoleId != "slot:"+tr.RequiredRoleSlot {
					t.Errorf("transition %s: role %q", tr.Key, r.Template.Transitions[i].RequiredRoleId)
				}
			}
			// Preview screens and their items never get into the template.
			for _, s := range decoded.PreviewScreens {
				texts := []string{s.Name}
				for _, e := range s.Items {
					texts = append(texts, e.Title)
				}
				for _, text := range texts {
					if quoted, _ := json.Marshal(text); bytes.Contains(raw, quoted) {
						t.Errorf("the template has %s of the preview", quoted)
					}
				}
			}
		})
	}
}
