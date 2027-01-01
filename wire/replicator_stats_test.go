package wire_test

import (
	"cmp"
	"encoding/json"
	"math"
	"os"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"
	"unicode/utf8"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	replicatorv1 "github.com/Work-Fort/Proto/gen/go/workfort/replicator/v1"
	"github.com/Work-Fort/Proto/wire"
)

type printerControlBody struct {
	printerBody
	MayControl bool `json:"may_control"`
}

type printerStatsVectors struct {
	Summaries []struct {
		printerBody
		PrintTimeTotalS *string `json:"print_time_total_s"`
	} `json:"summaries"`
	StatsRequests []printerBody `json:"stats_requests"`
	Stats         []struct {
		printerBody
		// Number of people, or nil when top_users is absent.
		TopUsers *int `json:"top_users"`
		// Share from 0 to 1, or nil when it is not known.
		Efficiency *float64 `json:"efficiency"`
		// Grams that remain per spool, nil when not known.
		Remaining []*float64 `json:"remaining_g"`
	} `json:"stats"`
	InvalidStats        []printerBody        `json:"invalid_stats"`
	DoneRequests        []printerBody        `json:"done_requests"`
	InvalidDoneRequests []printerBody        `json:"invalid_done_requests"`
	DoneResponses       []printerBody        `json:"done_responses"`
	Statuses            []printerControlBody `json:"statuses"`
	LinkUpdates         []printerControlBody `json:"link_updates"`
	UnknownAvailability []struct {
		printerBody
		Number int32 `json:"number"`
	} `json:"unknown_availability"`
	Fields map[string][]string `json:"fields"`
}

func loadPrinterStatsVectors(t *testing.T) printerStatsVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/replicator_stats_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v printerStatsVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"summaries": len(v.Summaries), "stats_requests": len(v.StatsRequests), "stats": len(v.Stats),
		"invalid_stats": len(v.InvalidStats), "done_requests": len(v.DoneRequests),
		"invalid_done_requests": len(v.InvalidDoneRequests), "done_responses": len(v.DoneResponses),
		"statuses": len(v.Statuses), "link_updates": len(v.LinkUpdates),
		"unknown_availability": len(v.UnknownAvailability), "fields": len(v.Fields),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

// printerStatsProblem names the rule of stats.proto that an answer breaks, or is empty.
func printerStatsProblem(s *replicatorv1.PrinterStatsResponse) string {
	if s.GetPrinterId() == "" {
		return "no printer_id"
	}
	if min(s.GetPrintTimeTotalS(), s.GetPrintTime_30DS(), s.GetPrintsTotal(), s.GetPrintsFinished(), s.GetPrintsStoppedOrFailed()) < 0 {
		return "negative number"
	}
	if s.PrintsTotal != nil && s.GetPrintsFinished()+s.GetPrintsStoppedOrFailed() > s.GetPrintsTotal() {
		return "more ended prints than prints"
	}
	e := s.GetFilamentEfficiency()
	grams := []float64{s.GetFilamentTotalG(), e.GetPartG(), e.GetSupportsG(), e.GetFailedG(), e.GetPurgeG()}
	for i, p := range s.GetSpools() {
		grams = append(grams, p.GetCapacityG(), p.GetUsedG())
		if p.GetUnitId() < 0 || p.GetSlotNumber() < 1 {
			return "slot"
		}
		if i > 0 {
			last := s.GetSpools()[i-1]
			if cmp.Or(cmp.Compare(last.GetUnitId(), p.GetUnitId()), cmp.Compare(last.GetSlotNumber(), p.GetSlotNumber())) >= 0 {
				return "order of slots"
			}
		}
	}
	for _, g := range grams {
		if math.IsNaN(g) || math.IsInf(g, 0) || g < 0 {
			return "filament out of range"
		}
	}
	if len(s.GetDailyPrintTime()) > 30 {
		return "more than 30 days"
	}
	before := ""
	for _, d := range s.GetDailyPrintTime() {
		if _, err := time.Parse(time.DateOnly, d.GetDate()); err != nil || d.GetDate() <= before || d.GetDurationS() < 0 {
			return "day"
		}
		before = d.GetDate()
	}
	users := s.GetTopUsers().GetEntries()
	if len(users) > 5 {
		return "more than 5 people"
	}
	for i, u := range users {
		if u.GetDisplayName() == "" || strings.Contains(u.GetDisplayName(), "@") || min(u.GetDurationS(), u.GetPrintCount()) < 0 ||
			i > 0 && u.GetDurationS() > users[i-1].GetDurationS() {
			return "person"
		}
	}
	for _, m := range s.GetMaintenance() {
		if m.GetTaskId() == "" || m.GetLabel() == "" || m.GetDueInHours() < 0 {
			return "maintenance"
		}
	}
	return ""
}

// filamentEfficiency is the share of the filament that became parts, or nil when it is not
// known.
func filamentEfficiency(e *replicatorv1.FilamentEfficiency) *float64 {
	sum := e.GetPartG() + e.GetSupportsG() + e.GetFailedG() + e.GetPurgeG()
	if sum == 0 {
		return nil
	}
	return proto.Float64(e.GetPartG() / sum)
}

// remainingGrams is what is left on a spool, or nil when it is not known.
func remainingGrams(p *replicatorv1.PrinterSpool) *float64 {
	if p.GetCapacityG() == 0 {
		return nil
	}
	return proto.Float64(max(0, p.GetCapacityG()-p.GetUsedG()))
}

func TestReplicatorPrinterStats(t *testing.T) {
	v := loadPrinterStatsVectors(t)
	for _, c := range v.StatsRequests {
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, "workfort.replicator.v1.GetPrinterStatsRequest", c.Body)
			checkPrinterBinary(t, m, &replicatorv1.GetPrinterStatsRequest{}, c.BinaryHex)
		})
	}
	for _, c := range v.Stats {
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, "workfort.replicator.v1.PrinterStatsResponse", c.Body)
			back := &replicatorv1.PrinterStatsResponse{}
			checkPrinterBinary(t, m, back, c.BinaryHex)
			if p := printerStatsProblem(back); p != "" {
				t.Error(p)
			}
			// Absent and present without entries stay apart.
			if (back.TopUsers != nil) != (c.TopUsers != nil) || c.TopUsers != nil && len(back.GetTopUsers().GetEntries()) != *c.TopUsers {
				t.Errorf("top_users %v", back.TopUsers)
			}
			if got := filamentEfficiency(back.GetFilamentEfficiency()); !reflect.DeepEqual(got, c.Efficiency) {
				t.Errorf("efficiency of %v is not as in the vector", back.GetFilamentEfficiency())
			}
			var remaining []*float64
			for _, p := range back.GetSpools() {
				remaining = append(remaining, remainingGrams(p))
			}
			if !reflect.DeepEqual(remaining, c.Remaining) {
				t.Errorf("remaining grams of %v are not as in the vector", back.GetSpools())
			}
		})
	}
	for _, c := range v.InvalidStats {
		t.Run("never "+c.ID, func(t *testing.T) {
			s := &replicatorv1.PrinterStatsResponse{}
			if err := protojson.Unmarshal(c.Body, s); err != nil {
				t.Fatal(err)
			}
			if printerStatsProblem(s) == "" {
				t.Error("accepted")
			}
		})
	}
}

func TestReplicatorPrinterStatsAbsentIsNotZero(t *testing.T) {
	v := loadPrinterStatsVectors(t)
	for _, c := range v.Summaries {
		t.Run(c.ID, func(t *testing.T) {
			back := &replicatorv1.PrinterSummary{}
			checkPrinterBinary(t, decodeStrict(t, "workfort.replicator.v1.PrinterSummary", c.Body), back, c.BinaryHex)
			if back.GetDriver() != replicatorv1.PrinterDriver_PRINTER_DRIVER_BAMBU_LAN {
				t.Errorf("driver %v", back.GetDriver())
			}
			if (back.PrintTimeTotalS != nil) != (c.PrintTimeTotalS != nil) ||
				c.PrintTimeTotalS != nil && strconv.FormatInt(back.GetPrintTimeTotalS(), 10) != *c.PrintTimeTotalS {
				t.Errorf("print_time_total_s %v", back.PrintTimeTotalS)
			}
		})
	}
	stats := map[string]*replicatorv1.PrinterStatsResponse{}
	for _, c := range v.Stats {
		s := &replicatorv1.PrinterStatsResponse{}
		if err := wire.Unmarshal(c.Body, s); err != nil {
			t.Fatal(err)
		}
		stats[c.ID] = s
	}
	zero, none := stats["zeros are values"], stats["nothing known"]
	for _, name := range []protoreflect.Name{
		"print_time_total_s", "print_time_30d_s", "prints_total", "prints_finished", "prints_stopped_or_failed", "filament_total_g",
	} {
		f := zero.ProtoReflect().Descriptor().Fields().ByName(name)
		if !zero.ProtoReflect().Has(f) || none.ProtoReflect().Has(f) {
			t.Errorf("%s: zero and absent are the same", name)
		}
	}
	if m := zero.GetMaintenance(); len(m) != 1 || m[0].DueInHours == nil {
		t.Errorf("due_in_hours 0 was lost: %v", m)
	}
	// Data without grams isn't the same as no data.
	if zero.FilamentEfficiency == nil || none.FilamentEfficiency != nil {
		t.Error("filament_efficiency: zero and absent are the same")
	}
}

func TestReplicatorMaintenanceDone(t *testing.T) {
	v := loadPrinterStatsVectors(t)
	const maxNote = 500
	for _, c := range v.DoneRequests {
		t.Run(c.ID, func(t *testing.T) {
			back := &replicatorv1.MarkMaintenanceDoneRequest{}
			checkPrinterBinary(t, decodeStrict(t, "workfort.replicator.v1.MarkMaintenanceDoneRequest", c.Body), back, c.BinaryHex)
			if utf8.RuneCountInString(back.GetNote()) > maxNote {
				t.Error("note too long")
			}
		})
	}
	for _, c := range v.InvalidDoneRequests {
		t.Run("never "+c.ID, func(t *testing.T) {
			req := &replicatorv1.MarkMaintenanceDoneRequest{}
			if err := protojson.Unmarshal(c.Body, req); err == nil && utf8.RuneCountInString(req.GetNote()) <= maxNote {
				t.Error("accepted")
			}
		})
	}
	for _, c := range v.DoneResponses {
		t.Run(c.ID, func(t *testing.T) {
			back := &replicatorv1.MarkMaintenanceDoneResponse{}
			checkPrinterBinary(t, decodeStrict(t, "workfort.replicator.v1.MarkMaintenanceDoneResponse", c.Body), back, c.BinaryHex)
			if back.GetItem().GetTaskId() == "" || back.GetItem().GetLastDoneAt() == nil {
				t.Errorf("incomplete: %v", back)
			}
		})
	}
}

// mayControl is how a client decides whether to offer control. Only AVAILABLE allows it.
func mayControl(a replicatorv1.PrinterControlAvailability) bool {
	return a == replicatorv1.PrinterControlAvailability_PRINTER_CONTROL_AVAILABILITY_AVAILABLE
}

func TestReplicatorControlAvailability(t *testing.T) {
	v := loadPrinterStatsVectors(t)
	inStatus, inUpdate := map[protoreflect.FullName]bool{}, map[protoreflect.FullName]bool{}
	for _, c := range v.Statuses {
		t.Run("status, "+c.ID, func(t *testing.T) {
			back := &replicatorv1.PrinterStatus{}
			checkPrinterBinary(t, decodeStrict(t, "workfort.replicator.v1.PrinterStatus", c.Body), back, c.BinaryHex)
			// Also says that link.reason is empty: the link is up.
			if p := printerStatusProblem(back); p != "" {
				t.Error(p)
			}
			if got := mayControl(back.GetControlAvailability()); got != c.MayControl {
				t.Errorf("may control %v, want %v", got, c.MayControl)
			}
			collectSet(back.ProtoReflect(), inStatus)
		})
	}
	for _, c := range v.LinkUpdates {
		t.Run("link update, "+c.ID, func(t *testing.T) {
			back := &replicatorv1.BridgeClientFrame{}
			checkPrinterBinary(t, decodeStrict(t, "workfort.replicator.v1.BridgeClientFrame", c.Body), back, c.BinaryHex)
			u := back.GetLinkUpdate()
			if u.GetLink().GetReason() != "" {
				t.Error("a link that is up has a reason")
			}
			if got := u.GetAllowControl() && mayControl(u.GetControlAvailability()); got != c.MayControl {
				t.Errorf("may control %v, want %v", got, c.MayControl)
			}
			collectSet(back.ProtoReflect(), inUpdate)
		})
	}
	values := replicatorv1.PrinterControlAvailability(0).Descriptor().Values()
	for i := 1; i < values.Len(); i++ {
		if name := values.Get(i).FullName(); !inStatus[name] || !inUpdate[name] {
			t.Errorf("no case for %s", name)
		}
	}
	for _, c := range v.UnknownAvailability {
		t.Run("unknown "+c.ID, func(t *testing.T) {
			s := &replicatorv1.PrinterStatus{}
			if err := wire.Unmarshal(c.Body, s); err != nil {
				t.Fatal(err)
			}
			if int32(s.GetControlAvailability()) != c.Number || mayControl(s.GetControlAvailability()) {
				t.Errorf("availability %d, want %d", s.GetControlAvailability(), c.Number)
			}
		})
	}
}

// The file has only the fields in the vectors: no user ID, email address, key ID or hash
// gets in unnoticed.
func TestReplicatorStatsFields(t *testing.T) {
	file := replicatorv1.File_workfort_replicator_v1_stats_proto
	want := loadPrinterStatsVectors(t).Fields
	if file.Services().Len() != 0 || file.Messages().Len() != len(want) {
		t.Errorf("%d services and %d messages, want 0 and %d", file.Services().Len(), file.Messages().Len(), len(want))
	}
	for name, fields := range want {
		m := file.Messages().ByName(protoreflect.Name(name))
		if m == nil {
			t.Errorf("no message %s", name)
			continue
		}
		var got []string
		for i := range m.Fields().Len() {
			got = append(got, string(m.Fields().Get(i).Name()))
		}
		if !slices.Equal(got, fields) {
			t.Errorf("%s has %v, want %v", name, got, fields)
		}
	}
	if proto.Size(&replicatorv1.PrinterStatsResponse{TopUsers: &replicatorv1.PrinterTopUsers{}}) == 0 {
		t.Error("empty top_users is lost in binary")
	}
}
