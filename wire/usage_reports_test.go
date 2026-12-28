package wire_test

import (
	"cmp"
	"maps"
	"slices"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/known/timestamppb"

	allotv1 "github.com/Work-Fort/Proto/gen/go/workfort/allot/v1"
)

// usageRecords is what the hub of a vector ingested and who may read it.
type usageRecords struct {
	Callers map[string]usageAccess `json:"callers"`
	// Feeds says for each feed of a turn whose tokens and costs count:
	// "scanner" (the responses) or "webhook" (the turns).
	Feeds     map[string]string `json:"feeds"`
	Responses []usageRecord     `json:"responses"`
	Turns     []usageRecord     `json:"turns"`
}

// usageAccess is what a caller may read. All false or empty: no reports.
type usageAccess struct {
	All    bool     `json:"all"`
	Teams  []string `json:"teams"`
	Agents []string `json:"agents"`
}

// usageRecord is a model response or a finished turn.
type usageRecord struct {
	// Only responses.
	ID string    `json:"id"`
	At time.Time `json:"at"`
	// Only turns. Source is the authenticated sender, EventID the webhook-id.
	Feed        string            `json:"feed"`
	Source      string            `json:"source"`
	EventID     string            `json:"event_id"`
	FinishedAt  time.Time         `json:"finished_at"`
	Status      string            `json:"status"`
	Provider    string            `json:"provider"`
	Account     string            `json:"account"`
	Model       string            `json:"model"`
	TurnID      string            `json:"turn_id"`
	Attribution map[string]string `json:"attribution"`
	Tokens      map[string]int64  `json:"tokens"`
	Cost        *struct {
		Micros   int64  `json:"micros"`
		Currency string `json:"currency"`
	} `json:"cost"`
}

func canonicalProvider(p string) string {
	if p == "anthropic" {
		return "claude"
	}
	return p
}

// values returns the record's value of every dimension that is text.
func (r usageRecord) values() map[string]string {
	v := maps.Clone(r.Attribution)
	if v == nil {
		v = map[string]string{}
	}
	v["provider"], v["account"], v["model"] = canonicalProvider(r.Provider), r.Account, r.Model
	return v
}

func (a usageAccess) reads(r usageRecord) bool {
	return a.All || slices.Contains(a.Teams, r.Attribution["flow_team_id"]) || slices.Contains(a.Agents, r.Attribution["agent_id"])
}

// selectUsage returns the records that the caller may read and that match, once each.
func selectUsage(records []usageRecord, access usageAccess, req *allotv1.UsageReportRequest, at func(usageRecord) time.Time, id func(usageRecord) string) []usageRecord {
	var out []usageRecord
	seen := map[string]bool{}
	for _, r := range records {
		if !access.reads(r) || at(r).Before(req.Start.AsTime()) || !at(r).Before(req.End.AsTime()) || seen[id(r)] {
			continue
		}
		seen[id(r)] = true
		match, values := true, r.values()
		req.ProtoReflect().Range(func(f protoreflect.FieldDescriptor, v protoreflect.Value) bool {
			if f.Kind() == protoreflect.StringKind && f.Name() != "page_token" {
				want := v.String()
				if f.Name() == "provider" {
					want = canonicalProvider(want)
				}
				match = match && values[string(f.Name())] == want
			}
			return true
		})
		if match {
			out = append(out, r)
		}
	}
	return out
}

// usageMetrics sums records by the rules of UsageMetrics.
func usageMetrics(feeds map[string]string, responses, turns []usageRecord) *allotv1.UsageMetrics {
	// The authoritative records for tokens and for costs.
	measured, priced := slices.Clone(responses), slices.Clone(responses)
	for _, r := range turns {
		if feeds[r.Feed] != "webhook" {
			continue
		}
		failed := r.Status == "error" && len(r.Tokens) == 0
		if !failed {
			measured = append(measured, r)
		}
		if !failed || r.Cost != nil {
			priced = append(priced, r)
		}
	}
	m := &allotv1.UsageMetrics{}
	set := func(name string, n int64) {
		m.ProtoReflect().Set(m.ProtoReflect().Descriptor().Fields().ByName(protoreflect.Name(name)), protoreflect.ValueOfInt64(n))
	}
	if len(responses) > 0 {
		set("response_count", int64(len(responses)))
	}
	if len(measured) > 0 {
		for _, name := range []string{"input", "cached_input", "cache_write_5m", "cache_write_1h", "output", "reasoning", "total"} {
			sum, complete := int64(0), true
			for _, r := range measured {
				n, ok := r.Tokens[name]
				sum, complete = sum+n, complete && ok
			}
			if complete {
				set(name, sum)
			}
		}
	}
	if len(priced) > 0 {
		costs, complete := map[string]int64{}, true
		for _, r := range priced {
			if r.Cost == nil {
				complete = false
				break
			}
			costs[r.Cost.Currency] += r.Cost.Micros
		}
		if complete {
			for _, c := range slices.Sorted(maps.Keys(costs)) {
				m.Costs = append(m.Costs, &allotv1.UsageCost{Micros: proto.Int64(costs[c]), Currency: c})
			}
		}
	}
	if len(turns) > 0 {
		failed := int64(0)
		for _, r := range turns {
			if r.Status == "error" {
				failed++
			}
		}
		set("turn_count", int64(len(turns)))
		set("error_turn_count", failed)
	}
	return m
}

// usageKey returns the key of the row that a record belongs to.
func usageKey(by allotv1.UsageGroupBy, r usageRecord, at time.Time) *allotv1.UsageReportKey {
	k := &allotv1.UsageReportKey{}
	name := strings.ToLower(strings.TrimPrefix(by.String(), "USAGE_GROUP_BY_"))
	switch values := r.values(); {
	case name == "hour":
		k.Value = &allotv1.UsageReportKey_HourStart{HourStart: timestamppb.New(at.Truncate(time.Hour))}
	case name == "day":
		k.Value = &allotv1.UsageReportKey_DayStart{DayStart: timestamppb.New(at.Truncate(24 * time.Hour))}
	case values[name] == "" || name == "account" && values["provider"] == "":
		k.Value = &allotv1.UsageReportKey_Unattributed{Unattributed: true}
	case name == "account":
		k.Value = &allotv1.UsageReportKey_Account{Account: &allotv1.UsageAccountKey{Provider: values["provider"], Account: values["account"]}}
	default:
		k.ProtoReflect().Set(k.ProtoReflect().Descriptor().Fields().ByName(protoreflect.Name(name)), protoreflect.ValueOfString(values[name]))
	}
	return k
}

// usageReport computes a report without pages, and its rows by key.
func usageReport(t *testing.T, records *usageRecords, access usageAccess, req *allotv1.UsageReportRequest) (map[string]*allotv1.UsageReportRow, *allotv1.UsageMetrics) {
	t.Helper()
	used := func(r usageRecord) time.Time { return r.At }
	finished := func(r usageRecord) time.Time { return r.FinishedAt }
	responses := selectUsage(records.Responses, access, req, used, func(r usageRecord) string {
		return canonicalProvider(r.Provider) + "\x00" + r.Account + "\x00" + r.ID
	})
	for _, r := range records.Turns {
		if a := records.Feeds[r.Feed]; a != "scanner" && a != "webhook" {
			t.Fatalf("turn %s: feed %q has authority %q", r.EventID, r.Feed, a)
		}
		if r.Source == "" || r.EventID == "" || r.Status == "" {
			t.Fatalf("turn %+v: source, event_id and status are required", r)
		}
	}
	turns := selectUsage(records.Turns, access, req, finished, func(r usageRecord) string {
		return r.Source + "\x00" + r.EventID
	})
	keys := map[string]*allotv1.UsageReportKey{}
	groups := map[string]*[2][]usageRecord{}
	for i, set := range [][]usageRecord{responses, turns} {
		for _, r := range set {
			key := usageKey(req.GroupBy, r, []func(usageRecord) time.Time{used, finished}[i](r))
			id := keyText(t, key)
			if groups[id] == nil {
				keys[id], groups[id] = key, &[2][]usageRecord{}
			}
			groups[id][i] = append(groups[id][i], r)
		}
	}
	rows := map[string]*allotv1.UsageReportRow{}
	for id, g := range groups {
		rows[id] = &allotv1.UsageReportRow{Key: keys[id], Metrics: usageMetrics(records.Feeds, g[0], g[1])}
	}
	return rows, usageMetrics(records.Feeds, responses, turns)
}

func keyText(t *testing.T, k *allotv1.UsageReportKey) string {
	t.Helper()
	b, err := proto.MarshalOptions{Deterministic: true}.Marshal(k)
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

// usageRequestValid checks the rules for which usage_report.proto names a 400.
func usageRequestValid(r *allotv1.UsageReportRequest) bool {
	return r.Start != nil && r.End != nil && r.Start.AsTime().Before(r.End.AsTime()) &&
		r.GroupBy != allotv1.UsageGroupBy_USAGE_GROUP_BY_UNSPECIFIED &&
		(r.Account == "" || r.Provider != "") && r.PageSize >= 0
}

// TestUsageReportVectors checks every answer against the vector's records.
func TestUsageReportVectors(t *testing.T) {
	seen := map[string]bool{}
	grouped := map[allotv1.UsageGroupBy]bool{}
	for _, v := range loadContractVectors(t, "usage_reports.json") {
		if seen[v.ID] {
			t.Errorf("%s is there twice", v.ID)
		}
		seen[v.ID] = true
		t.Run(v.ID, func(t *testing.T) {
			if v.Title == "" || len(v.Services) == 0 || len(v.Steps) == 0 || v.Records == nil {
				t.Fatal("title, services, steps and records are required")
			}
			paged := map[string]*allotv1.UsageReportRow{}
			token := ""
			for i, s := range v.Steps {
				access, known := v.Records.Callers[s.Caller]
				if s.Kind != "call" || !known || s.Route != "GET /v1/reports/usage" || s.Expect == nil {
					t.Fatalf("step %d: not a call by a known caller", i)
				}
				req := decodeStrict(t, s.RequestType, s.Request).(*allotv1.UsageReportRequest)
				grouped[req.GroupBy] = true
				status := 200
				if !access.All && len(access.Teams)+len(access.Agents) == 0 {
					status = 403
				} else if !usageRequestValid(req) {
					status = 400
				}
				if s.Expect.HTTPStatus != status {
					t.Errorf("step %d: status %d, want %d", i, s.Expect.HTTPStatus, status)
				}
				msg := decodeStrict(t, s.Expect.ResponseType, s.Expect.Response)
				if status != 200 {
					if e, is := msg.(*allotv1.QuotaError); !is || e.Ok || e.Error == "" {
						t.Errorf("step %d: refusal is %v", i, msg)
					}
					continue
				}
				res := msg.(*allotv1.UsageReportResponse)
				checkUsageTimes(t, i, string(s.Request))
				checkUsageTimes(t, i, string(s.Expect.Response))
				if res.GeneratedAt == nil || res.Totals == nil {
					t.Errorf("step %d: generated_at and totals are required", i)
				}
				if known := res.LastSuccessfulIngestAt != nil; known == (res.Freshness == allotv1.UsageFreshness_USAGE_FRESHNESS_UNKNOWN) || res.Freshness == allotv1.UsageFreshness_USAGE_FRESHNESS_UNSPECIFIED {
					t.Errorf("step %d: %s with last ingest %v", i, res.Freshness, res.LastSuccessfulIngestAt)
				}

				want, totals := usageReport(t, v.Records, access, req)
				if !proto.Equal(res.Totals, totals) {
					t.Errorf("step %d: totals\n got %v\nwant %v", i, res.Totals, totals)
				}
				if req.PageToken != token {
					t.Errorf("step %d: page_token %q, want %q", i, req.PageToken, token)
				}
				if req.PageToken == "" {
					paged = map[string]*allotv1.UsageReportRow{}
				}
				if req.PageSize > 0 && len(res.Rows) > int(req.PageSize) {
					t.Errorf("step %d: %d rows", i, len(res.Rows))
				}
				for j, row := range res.Rows {
					id := keyText(t, row.Key)
					if !proto.Equal(row, want[id]) {
						t.Errorf("step %d: row %d\n got %v\nwant %v", i, j, row, want[id])
					}
					if paged[id] != nil {
						t.Errorf("step %d: %v is there twice", i, row.Key)
					}
					paged[id] = row
				}
				if !slices.IsSortedFunc(res.Rows, func(a, b *allotv1.UsageReportRow) int {
					return cmp.Or(a.Key.GetHourStart().AsTime().Compare(b.Key.GetHourStart().AsTime()), a.Key.GetDayStart().AsTime().Compare(b.Key.GetDayStart().AsTime()))
				}) {
					t.Errorf("step %d: buckets are not oldest first", i)
				}
				token = res.NextPageToken
				if (token == "") != (len(paged) == len(want)) {
					t.Errorf("step %d: %d of %d rows, next_page_token %q", i, len(paged), len(want), token)
				}
			}
			if token != "" {
				t.Error("the last page is missing")
			}
		})
	}
	// The cases that the review of the contract asked for (wi_7739c3aa). Removing
	// one needs that review again.
	for _, id := range []string{
		"native-paired", "limit-first", "error-with-scanner", "account-collision", "moved-board", "two-teams",
		"missing-and-zero", "mixed-coverage", "currencies", "replay", "pages", "freshness", "invalid",
		"webhook-only", "scanner-overlap", "unmeasured-turn", "turn-events",
	} {
		if !seen[id] {
			t.Errorf("vector %s is missing", id)
		}
	}
	for n, name := range allotv1.UsageGroupBy_name {
		if by := allotv1.UsageGroupBy(n); !grouped[by] {
			t.Errorf("no vector has %s", name)
		}
	}
}

// checkUsageTimes checks that every time in a body is RFC 3339 in UTC with "Z".
func checkUsageTimes(t *testing.T, i int, body string) {
	t.Helper()
	for _, s := range strings.Split(body, `"`) {
		if at, err := time.Parse(time.RFC3339Nano, s); err == nil && (at.Location() != time.UTC || !strings.HasSuffix(s, "Z")) {
			t.Errorf("step %d: %s is not written in UTC with Z", i, s)
		}
	}
}

// TestUsageReportNativeFixture pins the paired fixture by value.
func TestUsageReportNativeFixture(t *testing.T) {
	v := loadContractVectors(t, "usage_reports.json")[0]
	res := decodeStrict(t, v.Steps[0].Expect.ResponseType, v.Steps[0].Expect.Response).(*allotv1.UsageReportResponse)
	want := &allotv1.UsageMetrics{
		Input: proto.Int64(900), CachedInput: proto.Int64(1800), Output: proto.Int64(350), Total: proto.Int64(3050),
		ResponseCount: proto.Int64(2), TurnCount: proto.Int64(1), ErrorTurnCount: proto.Int64(0),
	}
	if v.ID != "native-paired" || !proto.Equal(res.Totals, want) || !proto.Equal(res.Rows[0].Metrics, want) {
		t.Errorf("%s: got %v", v.ID, res)
	}
}

// TestUsageReportShape checks that every number has presence, that each
// dimension has a key, and that every text dimension has a filter.
func TestUsageReportShape(t *testing.T) {
	file := allotv1.File_workfort_allot_v1_usage_report_proto
	for _, name := range []protoreflect.Name{"UsageMetrics", "UsageCost"} {
		fields := file.Messages().ByName(name).Fields()
		for i := range fields.Len() {
			if f := fields.Get(i); f.Kind() == protoreflect.Int64Kind && !f.HasPresence() {
				t.Errorf("%s cannot tell 0 from unknown", f.FullName())
			}
		}
	}
	keys := file.Messages().ByName("UsageReportKey").Fields()
	filters := file.Messages().ByName("UsageReportRequest").Fields()
	dims := file.Enums().ByName("UsageGroupBy").Values()
	if keys.Len() != dims.Len() { // unattributed instead of UNSPECIFIED
		t.Errorf("%d keys for %d dimensions", keys.Len(), dims.Len()-1)
	}
	for i := 1; i < dims.Len(); i++ {
		name := protoreflect.Name(strings.ToLower(strings.TrimPrefix(string(dims.Get(i).Name()), "USAGE_GROUP_BY_")))
		if name == "hour" || name == "day" {
			if keys.ByName(name+"_start") == nil {
				t.Errorf("no key for %s", name)
			}
			continue
		}
		if keys.ByName(name) == nil || filters.ByName(name) == nil {
			t.Errorf("no key or filter for %s", name)
		}
	}
}
