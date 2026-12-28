package wire_test

import (
	"encoding/json"
	"fmt"
	"net/url"
	"os"
	"slices"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

// telemetryReport is a report with every field. Its week belongs to another ISO
// year than its date: 2027-01-02 is in 2026-W53.
func telemetryReport() *pylonv1.TelemetryReport {
	return &pylonv1.TelemetryReport{
		SchemaVersion:  1,
		ConsentVersion: 1,
		InstallId:      "7b0d1c52-3f64-4a8e-9b1d-2c5e8f7a6d10",
		IsoWeek:        "2026-W53",
		PylonVersion:   "v0.40.0",
		BundleVersion:  proto.String("v1.0.0"),
		ConnectedServices: []pylonv1.CanonicalService{
			pylonv1.CanonicalService_CANONICAL_SERVICE_FLOW,
			pylonv1.CanonicalService_CANONICAL_SERVICE_HIVE,
			pylonv1.CanonicalService_CANONICAL_SERVICE_SHARKFIN,
		},
		ConfiguredAgents:  commonv1.SmallCountBucket_SMALL_COUNT_BUCKET_SIX_TO_TWENTY.Enum(),
		ChatPeopleSending: commonv1.SmallCountBucket_SMALL_COUNT_BUCKET_ONE_TO_FIVE.Enum(),
		ChatAgentsSending: commonv1.SmallCountBucket_SMALL_COUNT_BUCKET_ZERO.Enum(),
		FlowItemsCreated:  commonv1.FlowActivityBucket_FLOW_ACTIVITY_BUCKET_SIX_TO_TWENTY.Enum(),
		FlowItemsWorkedOn: commonv1.FlowActivityBucket_FLOW_ACTIVITY_BUCKET_TWENTY_ONE_TO_HUNDRED.Enum(),
		FlowStepChanges:   commonv1.FlowActivityBucket_FLOW_ACTIVITY_BUCKET_ONE_HUNDRED_ONE_PLUS.Enum(),
	}
}

// telemetryReportPartial is a report of a Fort without a bundle, where no
// service answered.
func telemetryReportPartial() *pylonv1.TelemetryReport {
	r := telemetryReport()
	return &pylonv1.TelemetryReport{
		SchemaVersion: r.SchemaVersion, ConsentVersion: r.ConsentVersion,
		InstallId: r.InstallId, IsoWeek: r.IsoWeek, PylonVersion: r.PylonVersion,
	}
}

// telemetrySamples are the bodies of usage telemetry, its producers and the
// update notices.
func telemetrySamples() map[string]proto.Message {
	end := time.Date(2027, 1, 2, 12, 0, 0, 0, time.UTC)
	start := end.AddDate(0, 0, -7)
	consented := timestamppb.New(time.Date(2026, 12, 20, 9, 30, 0, 0, time.UTC))

	const receiver, receiverRevision = "https://telemetry.example.com", "0b6f4f0e-6a55-4c0e-8f0a-3d1b8a4c7e21"
	const feed, feedRevision = "https://releases.example.com:8443", "c2a9e7d4-1f83-4b6d-9e57-60f2b1d8a3c5"

	example := telemetryReport()
	example.InstallId = ""
	off := &pylonv1.TelemetrySettings{Preview: example, PreviewIsExample: true, AvailableConsentVersion: 1,
		DestinationOrigin: receiver, DestinationRevision: receiverRevision}
	on := &pylonv1.TelemetrySettings{
		Enabled: true, ConsentVersion: 1, ConsentedAt: consented,
		Preview: telemetryReport(), AvailableConsentVersion: 1,
		DestinationOrigin: receiver, DestinationRevision: receiverRevision,
	}
	sent := proto.Clone(on).(*pylonv1.TelemetrySettings)
	sent.LastSentAt = timestamppb.New(end)
	sent.LastSentReport = telemetryReportPartial()

	return map[string]proto.Message{
		"hive/v1/get_hive_usage_snapshot_response.json": &hivev1.GetHiveUsageSnapshotResponse{
			ConfiguredAgents: commonv1.SmallCountBucket_SMALL_COUNT_BUCKET_SIX_TO_TWENTY,
		},
		"sharkfin/v1/get_sharkfin_usage_activity_request.json": &sharkfinv1.GetSharkfinUsageActivityRequest{
			WindowStart: timestamppb.New(start), WindowEnd: timestamppb.New(end),
		},
		"sharkfin/v1/get_sharkfin_usage_activity_response.json": &sharkfinv1.GetSharkfinUsageActivityResponse{
			ChatPeopleSending: commonv1.SmallCountBucket_SMALL_COUNT_BUCKET_ONE_TO_FIVE,
			ChatAgentsSending: commonv1.SmallCountBucket_SMALL_COUNT_BUCKET_ZERO,
		},
		"flow/v1/get_flow_usage_activity_request.json": &flowv1.GetFlowUsageActivityRequest{
			WindowStart: timestamppb.New(start), WindowEnd: timestamppb.New(end),
		},
		"flow/v1/get_flow_usage_activity_response.json": &flowv1.GetFlowUsageActivityResponse{
			FlowItemsCreated:  commonv1.FlowActivityBucket_FLOW_ACTIVITY_BUCKET_SIX_TO_TWENTY,
			FlowItemsWorkedOn: commonv1.FlowActivityBucket_FLOW_ACTIVITY_BUCKET_TWENTY_ONE_TO_HUNDRED,
			FlowStepChanges:   commonv1.FlowActivityBucket_FLOW_ACTIVITY_BUCKET_ONE_HUNDRED_ONE_PLUS,
		},
		"pylon/v1/telemetry_report.json":                     telemetryReport(),
		"pylon/v1/telemetry_report_unavailable.json":         telemetryReportPartial(),
		"pylon/v1/get_telemetry_settings_response_off.json":  &pylonv1.GetTelemetrySettingsResponse{Settings: off},
		"pylon/v1/get_telemetry_settings_response_sent.json": &pylonv1.GetTelemetrySettingsResponse{Settings: sent},
		"pylon/v1/patch_telemetry_settings_request_on.json":  &pylonv1.PatchTelemetrySettingsRequest{Enabled: proto.Bool(true), ConsentVersion: proto.Uint32(1), ExpectedDestinationRevision: proto.String(receiverRevision)},
		"pylon/v1/patch_telemetry_settings_request_off.json": &pylonv1.PatchTelemetrySettingsRequest{Enabled: proto.Bool(false)},
		"pylon/v1/patch_telemetry_settings_response_on.json": &pylonv1.PatchTelemetrySettingsResponse{Settings: on},
		"pylon/v1/get_update_notices_response_off.json":      &pylonv1.GetUpdateNoticesResponse{Settings: &pylonv1.UpdateNoticeSettings{DestinationOrigin: feed, DestinationRevision: feedRevision}},
		"pylon/v1/patch_update_notices_request.json":         &pylonv1.PatchUpdateNoticesRequest{UpdateNoticesEnabled: proto.Bool(true), ExpectedDestinationRevision: proto.String(feedRevision)},
		"pylon/v1/patch_update_notices_request_off.json":     &pylonv1.PatchUpdateNoticesRequest{UpdateNoticesEnabled: proto.Bool(false)},
		"pylon/v1/patch_update_notices_response.json":        &pylonv1.PatchUpdateNoticesResponse{Settings: &pylonv1.UpdateNoticeSettings{UpdateNoticesEnabled: true, DestinationOrigin: feed, DestinationRevision: feedRevision}},
		"pylon/v1/get_update_notices_response_advisory.json": &pylonv1.GetUpdateNoticesResponse{
			Settings: &pylonv1.UpdateNoticeSettings{
				UpdateNoticesEnabled:   true,
				LastCheckedAt:          timestamppb.New(end),
				LatestAvailableVersion: proto.String("v1.0.1"),
				SecurityAdvisoryUrl:    proto.String("https://example.com/advisories/1"),
				DestinationOrigin:      feed,
				DestinationRevision:    feedRevision,
			},
		},
	}
}

// telemetryOptional are the report fields that are left out when unavailable.
var telemetryOptional = []protoreflect.Name{
	"bundle_version", "configured_agents", "chat_people_sending", "chat_agents_sending",
	"flow_items_created", "flow_items_worked_on", "flow_step_changes",
}

func jsonKeys(t *testing.T, m proto.Message) map[string]json.RawMessage {
	t.Helper()
	raw, err := wire.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	keys := map[string]json.RawMessage{}
	if err := json.Unmarshal(raw, &keys); err != nil {
		t.Fatal(err)
	}
	return keys
}

// Leaving out one value removes its key and nothing else, and it stays unset
// after decoding. It never turns into ZERO or UNSPECIFIED.
func TestTelemetryUnavailableIsLeftOut(t *testing.T) {
	fields := telemetryReport().ProtoReflect().Descriptor().Fields()
	var optional []protoreflect.Name
	for i := range fields.Len() {
		if fields.Get(i).HasPresence() {
			optional = append(optional, fields.Get(i).Name())
		}
	}
	if !slices.Equal(optional, telemetryOptional) {
		t.Fatalf("optional fields are %v, want %v", optional, telemetryOptional)
	}
	full := jsonKeys(t, telemetryReport())
	if len(full) != fields.Len() {
		t.Fatalf("the full report writes %d of %d fields", len(full), fields.Len())
	}
	for _, name := range telemetryOptional {
		report := telemetryReport()
		field := fields.ByName(name)
		report.ProtoReflect().Clear(field)
		keys := jsonKeys(t, report)
		if _, ok := keys[string(name)]; ok || len(keys) != len(full)-1 {
			t.Errorf("without %s: got keys %v", name, keys)
		}
		if back := roundTrip(t, report); back.ProtoReflect().Has(field) {
			t.Errorf("%s is set after a round trip", name)
		}
	}
	raw, err := wire.Marshal(telemetryReportPartial())
	if err != nil {
		t.Fatal(err)
	}
	if s := string(raw); strings.Contains(s, "ZERO") || strings.Contains(s, "UNSPECIFIED") || strings.Contains(s, "null") {
		t.Errorf("unavailable values are written: %s", s)
	}
}

// A real zero is written, in reports and in the producers' answers, whose
// missing fields read as unknown.
func TestTelemetryZeroIsWritten(t *testing.T) {
	small, activity := commonv1.SmallCountBucket_SMALL_COUNT_BUCKET_ZERO, commonv1.FlowActivityBucket_FLOW_ACTIVITY_BUCKET_ZERO
	for want, m := range map[string]proto.Message{
		`{"configured_agents":"SMALL_COUNT_BUCKET_ZERO"}`:    &pylonv1.TelemetryReport{ConfiguredAgents: small.Enum()},
		`{"flow_step_changes":"FLOW_ACTIVITY_BUCKET_ZERO"}`:  &pylonv1.TelemetryReport{FlowStepChanges: activity.Enum()},
		`{"configured_agents":"SMALL_COUNT_BUCKET_ZERO" }`:   &hivev1.GetHiveUsageSnapshotResponse{ConfiguredAgents: small},
		`{"chat_people_sending":"SMALL_COUNT_BUCKET_ZERO"}`:  &sharkfinv1.GetSharkfinUsageActivityResponse{ChatPeopleSending: small},
		`{"flow_items_created":"FLOW_ACTIVITY_BUCKET_ZERO"}`: &flowv1.GetFlowUsageActivityResponse{FlowItemsCreated: activity},
	} {
		raw, err := wire.Marshal(m)
		if err != nil {
			t.Fatal(err)
		}
		if string(raw) != strings.ReplaceAll(want, " ", "") {
			t.Errorf("got %s, want %s", raw, want)
		}
		roundTrip(t, m)
	}
	for _, m := range []proto.Message{
		&hivev1.GetHiveUsageSnapshotResponse{}, &sharkfinv1.GetSharkfinUsageActivityResponse{}, &flowv1.GetFlowUsageActivityResponse{},
	} {
		if keys := jsonKeys(t, m); len(keys) != 0 {
			t.Errorf("%T writes unknown ranges: %v", m, keys)
		}
	}
}

// The producers can answer with ranges only, so there is no field that could
// carry an ID, a name or a count.
func TestUsageAnswersAreRangesOnly(t *testing.T) {
	for _, m := range []proto.Message{
		&hivev1.GetHiveUsageSnapshotResponse{}, &sharkfinv1.GetSharkfinUsageActivityResponse{}, &flowv1.GetFlowUsageActivityResponse{},
	} {
		fields := m.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			f := fields.Get(i)
			if f.Kind() != protoreflect.EnumKind || f.IsList() || !strings.HasSuffix(string(f.Enum().Name()), "Bucket") {
				t.Errorf("%s isn't a range", f.FullName())
			}
		}
	}
}

// What the settings show is byte for byte what is sent.
func TestTelemetryPreviewIsTheReport(t *testing.T) {
	for _, report := range []*pylonv1.TelemetryReport{telemetryReport(), telemetryReportPartial()} {
		sent, err := wire.Marshal(report)
		if err != nil {
			t.Fatal(err)
		}
		keys := jsonKeys(t, &pylonv1.TelemetrySettings{Preview: report, LastSentReport: report})
		for _, name := range []string{"preview", "last_sent_report"} {
			if string(keys[name]) != string(sent) {
				t.Errorf("%s: got %s, want %s", name, keys[name], sent)
			}
		}
	}
}

func TestTelemetryOffByDefault(t *testing.T) {
	var settings pylonv1.TelemetrySettings
	var notices pylonv1.UpdateNoticeSettings
	for _, m := range []proto.Message{&settings, &notices} {
		if err := wire.Unmarshal([]byte(`{}`), m); err != nil {
			t.Fatal(err)
		}
	}
	if settings.Enabled || notices.UpdateNoticesEnabled {
		t.Error("a missing switch must mean off")
	}
	off := telemetrySamples()["pylon/v1/get_telemetry_settings_response_off.json"].(*pylonv1.GetTelemetrySettingsResponse).Settings
	keys := jsonKeys(t, off)
	for _, name := range []string{"enabled", "consent_version", "consented_at", "last_sent_at", "last_sent_report"} {
		if _, ok := keys[name]; ok {
			t.Errorf("settings that are off have %s", name)
		}
	}
	if _, ok := jsonKeys(t, off.Preview)["install_id"]; ok || !off.PreviewIsExample {
		t.Error("the preview while off must be an example without install_id")
	}
}

// Neither switch can be set through the other's request.
func TestTelemetryAndUpdateNoticesAreSeparate(t *testing.T) {
	names := func(m proto.Message) (out []string) {
		fields := m.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			out = append(out, string(fields.Get(i).Name()))
		}
		return out
	}
	if got := names(&pylonv1.PatchUpdateNoticesRequest{}); !slices.Equal(got, []string{"update_notices_enabled", "expected_destination_revision"}) {
		t.Errorf("update notices request: %v", got)
	}
	if got := names(&pylonv1.PatchTelemetrySettingsRequest{}); !slices.Equal(got, []string{"enabled", "consent_version", "expected_destination_revision"}) {
		t.Errorf("telemetry request: %v", got)
	}
}

// A patch must tell a switch that it doesn't name from one that it turns off.
func TestTelemetryPatchPresence(t *testing.T) {
	for body, want := range map[string]proto.Message{
		`{}`:                               &pylonv1.PatchTelemetrySettingsRequest{},
		`{"enabled":false}`:                &pylonv1.PatchTelemetrySettingsRequest{Enabled: proto.Bool(false)},
		`{ }`:                              &pylonv1.PatchUpdateNoticesRequest{},
		`{"update_notices_enabled":false}`: &pylonv1.PatchUpdateNoticesRequest{UpdateNoticesEnabled: proto.Bool(false)},
		// An empty revision is written, so it can't pass for a missing one.
		`{"expected_destination_revision":""}`:  &pylonv1.PatchTelemetrySettingsRequest{ExpectedDestinationRevision: proto.String("")},
		`{"expected_destination_revision":"" }`: &pylonv1.PatchUpdateNoticesRequest{ExpectedDestinationRevision: proto.String("")},
	} {
		got := want.ProtoReflect().New().Interface()
		if err := wire.Unmarshal([]byte(body), got); err != nil || !proto.Equal(got, want) {
			t.Errorf("%s: err %v, got %v, want %v", body, err, got, want)
		}
		if raw, err := wire.Marshal(want); err != nil || string(raw) != strings.ReplaceAll(body, " ", "") {
			t.Errorf("got %s (err %v), want %s", raw, err, body)
		}
	}
}

// The sample's iso_week is the ISO week of the time it was sent.
func TestTelemetryIsoWeek(t *testing.T) {
	s := telemetrySamples()["pylon/v1/get_telemetry_settings_response_sent.json"].(*pylonv1.GetTelemetrySettingsResponse).Settings
	year, week := s.LastSentAt.AsTime().ISOWeek()
	if want := fmt.Sprintf("%04d-W%02d", year, week); s.LastSentReport.IsoWeek != want {
		t.Errorf("got %s, want %s", s.LastSentReport.IsoWeek, want)
	}
}

// consentOutcome applies the rules of PatchTelemetrySettingsRequest to what is
// stored, and returns the outcome and the stored consent version afterwards.
func consentOutcome(s *pylonv1.TelemetrySettings, r *pylonv1.PatchTelemetrySettingsRequest) (string, uint32) {
	version := r.GetConsentVersion()
	switch {
	case r.Enabled == nil && r.ConsentVersion == nil && r.ExpectedDestinationRevision == nil:
		return "unchanged", s.ConsentVersion
	case !r.GetEnabled():
		if r.Enabled == nil || r.ConsentVersion != nil || r.ExpectedDestinationRevision != nil {
			return "refused", s.ConsentVersion
		}
		if !s.Enabled {
			return "unchanged", s.ConsentVersion
		}
		return "off", 0
	case version == 0 || r.GetExpectedDestinationRevision() == "":
		return "refused", s.ConsentVersion
	case version != s.AvailableConsentVersion && (!s.Enabled || version != s.ConsentVersion):
		return "refused", s.ConsentVersion
	case r.GetExpectedDestinationRevision() != s.DestinationRevision:
		return "conflict", s.ConsentVersion
	case s.Enabled && version == s.ConsentVersion:
		return "unchanged", s.ConsentVersion
	case s.Enabled:
		return "renewed", version
	}
	return "on", version
}

// Consent is always to a positive version: 0 never matches the stored version
// of telemetry that is off.
func TestTelemetryConsent(t *testing.T) {
	raw, err := os.ReadFile("../contract-tests/telemetry_consent.json")
	if err != nil {
		t.Fatal(err)
	}
	var doc struct {
		Requests []struct {
			ID             string          `json:"id"`
			Before         json.RawMessage `json:"before"`
			Body           json.RawMessage `json:"body"`
			Outcome        string          `json:"outcome"`
			ConsentVersion uint32          `json:"consent_version"`
		} `json:"requests"`
	}
	if err := json.Unmarshal(raw, &doc); err != nil {
		t.Fatal(err)
	}
	zeroRefused := 0
	for _, v := range doc.Requests {
		t.Run(v.ID, func(t *testing.T) {
			before := decodeStrict(t, "workfort.pylon.v1.TelemetrySettings", v.Before).(*pylonv1.TelemetrySettings)
			req := decodeStrict(t, "workfort.pylon.v1.PatchTelemetrySettingsRequest", v.Body).(*pylonv1.PatchTelemetrySettingsRequest)
			outcome, version := consentOutcome(before, req)
			if outcome != v.Outcome || version != v.ConsentVersion {
				t.Errorf("got %s with version %d, want %s with version %d", outcome, version, v.Outcome, v.ConsentVersion)
			}
			if (v.Outcome == "refused" || v.Outcome == "conflict") && v.ConsentVersion != before.ConsentVersion {
				t.Error("a refused or stale request changes the stored version")
			}
			if req.GetEnabled() && req.ConsentVersion != nil && *req.ConsentVersion == 0 && v.Outcome == "refused" {
				zeroRefused++
			}
		})
	}
	if zeroRefused != 2 {
		t.Errorf("%d vectors refuse version 0, want one while off and one while on", zeroRefused)
	}
}

// noticesOutcome applies the rules of PatchUpdateNoticesRequest to what is
// stored, and returns the outcome and the stored switch afterwards.
func noticesOutcome(s *pylonv1.UpdateNoticeSettings, r *pylonv1.PatchUpdateNoticesRequest) (string, bool) {
	on := s.UpdateNoticesEnabled
	switch {
	case r.UpdateNoticesEnabled == nil && r.ExpectedDestinationRevision == nil:
		return "unchanged", on
	case !r.GetUpdateNoticesEnabled():
		if r.UpdateNoticesEnabled == nil || r.ExpectedDestinationRevision != nil {
			return "refused", on
		}
		if !on {
			return "unchanged", false
		}
		return "off", false
	case r.GetExpectedDestinationRevision() == "":
		return "refused", on
	case r.GetExpectedDestinationRevision() != s.DestinationRevision:
		return "conflict", on
	case on:
		return "unchanged", true
	}
	return "on", true
}

func TestUpdateNoticesDestination(t *testing.T) {
	raw, err := os.ReadFile("../contract-tests/update_notices_destination.json")
	if err != nil {
		t.Fatal(err)
	}
	var doc struct {
		Requests []struct {
			ID      string          `json:"id"`
			Before  json.RawMessage `json:"before"`
			Body    json.RawMessage `json:"body"`
			Outcome string          `json:"outcome"`
			Enabled bool            `json:"enabled"`
		} `json:"requests"`
	}
	if err := json.Unmarshal(raw, &doc); err != nil {
		t.Fatal(err)
	}
	if len(doc.Requests) == 0 {
		t.Fatal("no vectors")
	}
	for _, v := range doc.Requests {
		t.Run(v.ID, func(t *testing.T) {
			before := decodeStrict(t, "workfort.pylon.v1.UpdateNoticeSettings", v.Before).(*pylonv1.UpdateNoticeSettings)
			req := decodeStrict(t, "workfort.pylon.v1.PatchUpdateNoticesRequest", v.Body).(*pylonv1.PatchUpdateNoticesRequest)
			outcome, enabled := noticesOutcome(before, req)
			if outcome != v.Outcome || enabled != v.Enabled {
				t.Errorf("got %s with enabled %t, want %s with enabled %t", outcome, enabled, v.Outcome, v.Enabled)
			}
			if (v.Outcome == "refused" || v.Outcome == "conflict") && v.Enabled != before.UpdateNoticesEnabled {
				t.Error("a refused or stale request changes the switch")
			}
		})
	}
}

// The settings show where data goes; the report that is sent never does. The
// origins in the samples are origins only.
func TestTelemetryDestinationIsOnlyInSettings(t *testing.T) {
	names := []protoreflect.Name{"destination_origin", "destination_revision", "expected_destination_revision"}
	report := (&pylonv1.TelemetryReport{}).ProtoReflect().Descriptor()
	for _, name := range names {
		if report.Fields().ByName(name) != nil {
			t.Errorf("TelemetryReport has %s", name)
		}
	}
	revisions := map[string]string{}
	for file, m := range telemetrySamples() {
		var origin, revision string
		switch m := m.(type) {
		case interface {
			GetSettings() *pylonv1.TelemetrySettings
		}:
			s := m.GetSettings()
			origin, revision = s.DestinationOrigin, s.DestinationRevision
			for _, r := range []*pylonv1.TelemetryReport{s.Preview, s.LastSentReport} {
				raw, err := wire.Marshal(r)
				if err != nil {
					t.Fatal(err)
				}
				if strings.Contains(string(raw), "destination") || strings.Contains(string(raw), origin) || strings.Contains(string(raw), revision) {
					t.Errorf("%s: a report names its destination: %s", file, raw)
				}
			}
		case interface {
			GetSettings() *pylonv1.UpdateNoticeSettings
		}:
			origin, revision = m.GetSettings().DestinationOrigin, m.GetSettings().DestinationRevision
		default:
			continue
		}
		u, err := url.Parse(origin)
		if err != nil || u.Scheme != "https" || u.Host == "" || u.Port() == "443" || origin != "https://"+strings.ToLower(u.Host) {
			t.Errorf("%s: %q isn't an https origin (err %v)", file, origin, err)
		}
		if revision == "" {
			t.Errorf("%s: no destination_revision", file)
		}
		revisions[origin] = revision
	}
	if len(revisions) != 2 {
		t.Errorf("got destinations %v, want one for telemetry and one for update notices", revisions)
	}
}
