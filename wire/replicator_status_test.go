package wire_test

import (
	"encoding/hex"
	"encoding/json"
	"math"
	"os"
	"regexp"
	"slices"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	replicatorv1 "github.com/Work-Fort/Proto/gen/go/workfort/replicator/v1"
	"github.com/Work-Fort/Proto/wire"
)

type printerBody struct {
	ID        string          `json:"id"`
	Body      json.RawMessage `json:"body"`
	Current   bool            `json:"current"`
	BinaryHex string          `json:"binary_hex"`
}

type printerVectors struct {
	Statuses        []printerBody `json:"statuses"`
	InvalidStatuses []printerBody `json:"invalid_statuses"`
	Disconnects     []struct {
		ID     string          `json:"id"`
		Before json.RawMessage `json:"before"`
		Link   json.RawMessage `json:"link"`
		After  json.RawMessage `json:"after"`
	} `json:"disconnects"`
	UnknownValues []struct {
		printerBody
		Field  string `json:"field"`
		Number int32  `json:"number"`
	} `json:"unknown_values"`
	Lists  []printerBody `json:"lists"`
	Access struct {
		Printers []string                       `json:"printers"`
		Grants   map[string]map[string][]string `json:"grants"`
		Lists    []struct {
			Caller   string     `json:"caller"`
			PageSize int32      `json:"page_size"`
			Pages    [][]string `json:"pages"`
		} `json:"lists"`
		Reads []struct {
			Caller    string `json:"caller"`
			PrinterID string `json:"printer_id"`
			Status    int    `json:"status"`
		} `json:"reads"`
	} `json:"access"`
	PageSizes []struct {
		PageSize int32 `json:"page_size"`
		Limit    *int  `json:"limit"`
	} `json:"page_sizes"`
	Fields map[string][]string `json:"fields"`
}

func loadPrinterVectors(t *testing.T) printerVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/replicator_status_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v printerVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"statuses": len(v.Statuses), "invalid_statuses": len(v.InvalidStatuses), "disconnects": len(v.Disconnects),
		"unknown_values": len(v.UnknownValues), "lists": len(v.Lists), "access.lists": len(v.Access.Lists),
		"access.reads": len(v.Access.Reads), "page_sizes": len(v.PageSizes), "fields": len(v.Fields),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

var linkReason = regexp.MustCompile(`^([a-z][a-z0-9_]{0,63})?$`)

// printerStatusProblem names the rule of status.proto that a status breaks, or
// is empty.
func printerStatusProblem(s *replicatorv1.PrinterStatus) string {
	link, up := s.GetLink(), s.GetLink().GetPhase() == replicatorv1.LinkPhase_LINK_PHASE_UP
	offline := s.GetState() == replicatorv1.PrinterState_PRINTER_STATE_OFFLINE
	switch {
	case s.GetPrinterId() == "":
		return "no printer_id"
	case link.GetPhase() == replicatorv1.LinkPhase_LINK_PHASE_UNSPECIFIED, link.GetSince() == nil:
		return "incomplete link"
	case !linkReason.MatchString(link.GetReason()), up && link.GetReason() != "":
		return "link reason"
	case up == offline:
		return "offline exactly when the link isn't up"
	}
	switch s.GetFreshness() {
	case replicatorv1.ObservationFreshness_OBSERVATION_FRESHNESS_FRESH:
		if !printerStatusCurrent(s) {
			return "fresh, but not observed on this connection"
		}
	case replicatorv1.ObservationFreshness_OBSERVATION_FRESHNESS_STALE:
		if s.GetObservedAt() == nil {
			return "stale without an observation"
		}
	case replicatorv1.ObservationFreshness_OBSERVATION_FRESHNESS_UNAVAILABLE:
		if s.GetObservedAt() != nil || s.SubStatus != nil || s.GetBedTemp() != nil || s.GetNozzleTemp() != nil ||
			s.GetChamberTemp() != nil || s.GetProgress() != nil || len(s.GetExceptionCodes()) != 0 ||
			up && s.GetState() != replicatorv1.PrinterState_PRINTER_STATE_UNSPECIFIED {
			return "unavailable with an observation"
		}
	default:
		return "no freshness"
	}
	for _, r := range []*replicatorv1.TemperatureReading{s.GetBedTemp(), s.GetNozzleTemp(), s.GetChamberTemp()} {
		for _, c := range []float64{r.GetCurrentC(), r.GetTargetC()} {
			if math.IsNaN(c) || math.IsInf(c, 0) {
				return "temperature isn't finite"
			}
		}
	}
	p := s.GetProgress()
	if p.GetPercent() > 100 || min(int64(p.GetPercent()), int64(p.GetCurrentLayer()), int64(p.GetTotalLayers()),
		p.GetElapsedSeconds(), p.GetRemainingSeconds()) < 0 {
		return "progress out of range"
	}
	return ""
}

// printerStatusCurrent is how a reader decides whether it may take a status as
// current. Values that it doesn't know never are.
func printerStatusCurrent(s *replicatorv1.PrinterStatus) bool {
	return s.GetLink().GetPhase() == replicatorv1.LinkPhase_LINK_PHASE_UP &&
		s.GetFreshness() == replicatorv1.ObservationFreshness_OBSERVATION_FRESHNESS_FRESH &&
		s.GetObservedAt() != nil && s.GetLink().GetSince() != nil &&
		!s.GetObservedAt().AsTime().Before(s.GetLink().GetSince().AsTime())
}

func TestReplicatorStatuses(t *testing.T) {
	v := loadPrinterVectors(t)
	for _, c := range v.Statuses {
		t.Run(c.ID, func(t *testing.T) {
			res := decodeStrict(t, "workfort.replicator.v1.PrinterStatusResponse", c.Body).(*replicatorv1.PrinterStatusResponse)
			checkPrinterBinary(t, res, &replicatorv1.PrinterStatusResponse{}, c.BinaryHex)
			if p := printerStatusProblem(res.GetStatus()); p != "" {
				t.Error(p)
			}
			if got := printerStatusCurrent(res.GetStatus()); got != c.Current {
				t.Errorf("current %v, want %v", got, c.Current)
			}
		})
	}
	for _, c := range v.InvalidStatuses {
		t.Run("never "+c.ID, func(t *testing.T) {
			s := &replicatorv1.PrinterStatus{}
			if err := protojson.Unmarshal(c.Body, s); err != nil {
				t.Fatal(err)
			}
			if printerStatusProblem(s) == "" {
				t.Error("accepted")
			}
		})
	}
	for _, c := range v.Lists {
		t.Run(c.ID, func(t *testing.T) {
			res := decodeStrict(t, "workfort.replicator.v1.ListPrintersResponse", c.Body)
			checkPrinterBinary(t, res, &replicatorv1.ListPrintersResponse{}, c.BinaryHex)
		})
	}
}

func checkPrinterBinary(t *testing.T, m, back proto.Message, want string) {
	t.Helper()
	bin, err := proto.MarshalOptions{Deterministic: true}.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	if got := hex.EncodeToString(bin); got != want {
		t.Errorf("binary %s, want %s", got, want)
	}
	if err := proto.Unmarshal(bin, back); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(m, back) {
		t.Errorf("read back as %v, want %v", back, m)
	}
}

func TestReplicatorStatusAbsentIsNotZero(t *testing.T) {
	statuses := map[string]*replicatorv1.PrinterStatus{}
	for _, c := range loadPrinterVectors(t).Statuses {
		res := &replicatorv1.PrinterStatusResponse{}
		if err := wire.Unmarshal(c.Body, res); err != nil {
			t.Fatal(err)
		}
		statuses[c.ID] = res.GetStatus()
	}
	zero := statuses["fresh, zeros are values"]
	if zero.SubStatus == nil || zero.GetBedTemp().CurrentC == nil || zero.GetBedTemp().TargetC == nil ||
		zero.GetProgress().Percent == nil || zero.GetProgress().CurrentLayer == nil || zero.GetProgress().ElapsedSeconds == nil {
		t.Errorf("a zero was lost: %v", zero)
	}
	if zero.GetProgress().TotalLayers != nil || zero.GetProgress().RemainingSeconds != nil {
		t.Errorf("an absent number became a value: %v", zero)
	}
	bare := statuses["fresh, without temperatures and progress"]
	if bare.SubStatus != nil || bare.GetBedTemp() != nil || bare.GetNozzleTemp() != nil || bare.GetChamberTemp() != nil || bare.GetProgress() != nil {
		t.Errorf("an absent value became present: %v", bare)
	}
	empty := statuses["fresh, empty temperature and progress"]
	if empty.GetNozzleTemp() == nil || empty.GetNozzleTemp().CurrentC != nil || empty.GetProgress() == nil || empty.GetProgress().Percent != nil {
		t.Errorf("an empty message changed: %v", empty)
	}
}

func TestReplicatorDisconnects(t *testing.T) {
	const status = "workfort.replicator.v1.PrinterStatus"
	for _, c := range loadPrinterVectors(t).Disconnects {
		t.Run(c.ID, func(t *testing.T) {
			got := decodeStrict(t, status, c.Before).(*replicatorv1.PrinterStatus)
			got.Link = decodeStrict(t, "workfort.replicator.v1.LinkState", c.Link).(*replicatorv1.LinkState)
			got.State = replicatorv1.PrinterState_PRINTER_STATE_OFFLINE
			got.Freshness = replicatorv1.ObservationFreshness_OBSERVATION_FRESHNESS_UNAVAILABLE
			if got.GetObservedAt() != nil {
				got.Freshness = replicatorv1.ObservationFreshness_OBSERVATION_FRESHNESS_STALE
			}
			want := decodeStrict(t, status, c.After).(*replicatorv1.PrinterStatus)
			if !proto.Equal(got, want) {
				t.Errorf("got %v, want %v", got, want)
			}
			if p := printerStatusProblem(want); p != "" {
				t.Error(p)
			}
			if want.GetLink().GetPhase() != replicatorv1.LinkPhase_LINK_PHASE_DOWN || printerStatusCurrent(want) {
				t.Error("a disconnected printer looks current")
			}
		})
	}
}

func TestReplicatorUnknownValues(t *testing.T) {
	for _, c := range loadPrinterVectors(t).UnknownValues {
		t.Run(c.ID, func(t *testing.T) {
			s := &replicatorv1.PrinterStatus{}
			if err := wire.Unmarshal(c.Body, s); err != nil {
				t.Fatal(err)
			}
			if c.Field != "" {
				got := map[string]int32{
					"state": int32(s.GetState()), "driver": int32(s.GetDriver()),
					"freshness": int32(s.GetFreshness()), "link.phase": int32(s.GetLink().GetPhase()),
				}[c.Field]
				if got != c.Number {
					t.Errorf("%s is %d, want %d", c.Field, got, c.Number)
				}
			}
			if got := printerStatusCurrent(s); got != c.Current {
				t.Errorf("current %v, want %v", got, c.Current)
			}
			if s.GetProgress().GetPercent() != 42 {
				t.Error("the rest of the status was lost")
			}
		})
	}
}

func printerPageLimit(size int32) (int, bool) {
	if size == 0 {
		size = 50
	}
	return int(size), size > 0 && size <= 200
}

func TestReplicatorAccess(t *testing.T) {
	v := loadPrinterVectors(t)
	for _, c := range v.PageSizes {
		limit, ok := printerPageLimit(c.PageSize)
		if ok != (c.Limit != nil) || ok && limit != *c.Limit {
			t.Errorf("page_size %d: %d, %v", c.PageSize, limit, ok)
		}
	}
	readable := func(caller string) []string {
		grants, ok := v.Access.Grants[caller]
		if !ok {
			t.Fatalf("unknown caller %q", caller)
		}
		var ids []string
		for _, id := range v.Access.Printers {
			if slices.Contains(grants["status"], id) {
				ids = append(ids, id)
			}
		}
		slices.Sort(ids)
		return ids
	}
	for _, c := range v.Access.Lists {
		limit, _ := printerPageLimit(c.PageSize)
		pages := slices.Collect(slices.Chunk(readable(c.Caller), limit))
		if len(pages) == 0 {
			pages = [][]string{{}}
		}
		if !slices.EqualFunc(pages, c.Pages, slices.Equal[[]string]) {
			t.Errorf("%s: pages %v, want %v", c.Caller, pages, c.Pages)
		}
	}
	for _, c := range v.Access.Reads {
		want := 404
		if slices.Contains(readable(c.Caller), c.PrinterID) {
			want = 200
		}
		if c.Status != want {
			t.Errorf("%s, %s: %d, want %d", c.Caller, c.PrinterID, c.Status, want)
		}
	}
}

// The file has only the fields in the vectors: no control, camera, artifact,
// address, serial number or claim about the bed gets in unnoticed.
func TestReplicatorStatusFields(t *testing.T) {
	file := replicatorv1.File_workfort_replicator_v1_status_proto
	want := loadPrinterVectors(t).Fields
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
}
