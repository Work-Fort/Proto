package wire_test

import (
	"cmp"
	"encoding/json"
	"math/big"
	"os"
	"slices"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	"github.com/Work-Fort/Proto/wire"
)

const storageUsageType = "workfort.common.v1.StorageUsage"

type storageCaller struct {
	ReadTotals          bool     `json:"read_totals"`
	SeeReferenceEffects bool     `json:"see_reference_effects"`
	Read                []string `json:"read"`
	Clean               []string `json:"clean"`
}

type storageStore struct {
	Service        string    `json:"service"`
	AsOf           time.Time `json:"as_of"`
	PendingGCBytes int64     `json:"pending_gc_bytes"`
	Buckets        []struct {
		Kind string `json:"kind"`
		ID   string `json:"id"`
		Name string `json:"name"`
	} `json:"buckets"`
	Objects []struct {
		Bytes   int64    `json:"bytes"`
		Buckets []string `json:"buckets"`
	} `json:"objects"`
}

type storageVectors struct {
	Reports []struct {
		ID    string          `json:"id"`
		Valid bool            `json:"valid"`
		Body  json.RawMessage `json:"body"`
	} `json:"reports"`
	Views struct {
		Stores map[string]storageStore `json:"stores"`
		Cases  []struct {
			ID     string          `json:"id"`
			Stores []string        `json:"stores"`
			Caller storageCaller   `json:"caller"`
			Body   json.RawMessage `json:"body"`
		} `json:"cases"`
	} `json:"views"`
	Rollups []struct {
		ID      string `json:"id"`
		Answers []struct {
			Service string           `json:"service"`
			Body    *json.RawMessage `json:"body"`
		} `json:"answers"`
		Sums map[string]storageSum `json:"sums"`
	} `json:"rollups"`
}

func loadStorageVectors(t *testing.T) storageVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/storage_usage.json")
	if err != nil {
		t.Fatal(err)
	}
	var v storageVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Reports) == 0 || len(v.Views.Cases) == 0 || len(v.Rollups) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// validCounts reports whether no count is negative and reclaimable is at most
// live, where both are known.
func validCounts(live, reclaimable *int64, others ...*int64) bool {
	for _, n := range append(others, live, reclaimable) {
		if n != nil && *n < 0 {
			return false
		}
	}
	return live == nil || reclaimable == nil || *reclaimable <= *live
}

// validStorageUsage checks the rules on the fields of storage_usage.proto.
func validStorageUsage(u *commonv1.StorageUsage) bool {
	totals := u.GetFortTotals()
	if u.GetService() == "" || !u.GetAsOf().IsValid() ||
		(totals != nil && u.GetFortTotalsWithheld()) ||
		(!u.GetIncomplete() && u.GetIncompleteReason() != 0) ||
		(!u.GetIncomplete() && !u.GetFortTotalsWithheld() && (totals == nil || totals.LiveBytes == nil)) ||
		!validCounts(u.VisibleLiveBytes, nil) {
		return false
	}
	if totals != nil && !validCounts(totals.LiveBytes, totals.EstimatedReclaimableBytes,
		totals.PendingGcBytes, totals.LockedBackupBytes) {
		return false
	}
	seen := map[[2]string]bool{}
	for _, b := range u.GetBuckets() {
		key := [2]string{b.GetKind(), b.GetId()}
		if b.GetKind() == "" || b.GetId() == "" || seen[key] ||
			(b.LiveBytes == nil && !u.GetIncomplete()) ||
			!validCounts(b.LiveBytes, b.EstimatedReclaimableBytes) {
			return false
		}
		seen[key] = true
	}
	return true
}

// storageView is the answer of a service that owns s to caller c.
func storageView(s storageStore, c storageCaller) *commonv1.StorageUsage {
	u := &commonv1.StorageUsage{Service: s.Service, AsOf: timestamppb.New(s.AsOf), VisibleLiveBytes: proto.Int64(0)}
	var live int64
	for _, o := range s.Objects {
		live += o.Bytes
		if slices.ContainsFunc(o.Buckets, func(id string) bool { return slices.Contains(c.Read, id) }) {
			*u.VisibleLiveBytes += o.Bytes
		}
	}
	if c.ReadTotals {
		u.FortTotals = &commonv1.StorageTotals{LiveBytes: &live, PendingGcBytes: &s.PendingGCBytes}
	} else {
		u.FortTotalsWithheld = true
	}
	for _, b := range s.Buckets {
		if !slices.Contains(c.Read, b.ID) {
			continue
		}
		var used, reclaimable int64
		for _, o := range s.Objects {
			if slices.Contains(o.Buckets, b.ID) {
				used += o.Bytes
				if len(o.Buckets) == 1 {
					reclaimable += o.Bytes
				}
			}
		}
		row := &commonv1.StorageBucket{Kind: b.Kind, Id: b.ID, Name: b.Name, LiveBytes: &used}
		// Only permissions decide: never whether another bucket has a reference.
		if c.SeeReferenceEffects && slices.Contains(c.Clean, b.ID) {
			row.EstimatedReclaimableBytes = &reclaimable
		}
		u.Buckets = append(u.Buckets, row)
	}
	slices.SortFunc(u.Buckets, func(a, b *commonv1.StorageBucket) int {
		return cmp.Or(cmp.Compare(b.GetLiveBytes(), a.GetLiveBytes()), cmp.Compare(a.Kind, b.Kind), cmp.Compare(a.Id, b.Id))
	})
	return u
}

func TestStorageUsageReports(t *testing.T) {
	for _, v := range loadStorageVectors(t).Reports {
		t.Run(v.ID, func(t *testing.T) {
			u := decodeStrict(t, storageUsageType, v.Body).(*commonv1.StorageUsage)
			checkBinary(t, u)
			if got := validStorageUsage(u); got != v.Valid {
				t.Errorf("valid %v, want %v", got, v.Valid)
			}
		})
	}
}

func TestStorageUsageViews(t *testing.T) {
	views := loadStorageVectors(t).Views
	for _, v := range views.Cases {
		t.Run(v.ID, func(t *testing.T) {
			want := decodeStrict(t, storageUsageType, v.Body).(*commonv1.StorageUsage)
			if !validStorageUsage(want) {
				t.Error("invalid body")
			}
			if len(v.Stores) == 0 {
				t.Fatal("no stores")
			}
			for _, name := range v.Stores {
				store, ok := views.Stores[name]
				if !ok {
					t.Fatalf("no store %q", name)
				}
				if got := storageView(store, v.Caller); !proto.Equal(got, want) {
					t.Errorf("store %s: got %v\nwant %v", name, got, want)
				}
			}
		})
	}
}

// storageMetrics are the counts of StorageTotals, each with a sum of its own.
var storageMetrics = map[string]func(*commonv1.StorageTotals) *int64{
	"live_bytes":                  func(s *commonv1.StorageTotals) *int64 { return s.LiveBytes },
	"estimated_reclaimable_bytes": func(s *commonv1.StorageTotals) *int64 { return s.EstimatedReclaimableBytes },
	"pending_gc_bytes":            func(s *commonv1.StorageTotals) *int64 { return s.PendingGcBytes },
	"locked_backup_bytes":         func(s *commonv1.StorageTotals) *int64 { return s.LockedBackupBytes },
}

func TestStorageUsageRollups(t *testing.T) {
	for _, v := range loadStorageVectors(t).Rollups {
		t.Run(v.ID, func(t *testing.T) {
			if len(v.Sums) != len(storageMetrics) {
				t.Errorf("%d sums, want %d", len(v.Sums), len(storageMetrics))
			}
			for metric, count := range storageMetrics {
				var sum *big.Int // the sum of valid counts can be above int64
				incomplete := []string{}
				for _, a := range v.Answers {
					u := &commonv1.StorageUsage{}
					if a.Body != nil {
						u = decodeStrict(t, storageUsageType, *a.Body).(*commonv1.StorageUsage)
					}
					var n *int64
					if validStorageUsage(u) && u.GetService() == a.Service && u.GetFortTotals() != nil {
						n = count(u.GetFortTotals())
					}
					if n != nil {
						if sum == nil {
							sum = new(big.Int)
						}
						sum.Add(sum, big.NewInt(*n))
					}
					if n == nil || u.GetIncomplete() {
						incomplete = append(incomplete, a.Service)
					}
				}
				want := v.Sums[metric]
				if (sum == nil) != (want.Bytes == nil) || (sum != nil && sum.String() != *want.Bytes) {
					t.Errorf("%s: sum %v, want %v", metric, sum, want)
				}
				if !slices.Equal(incomplete, want.IncompleteServices) {
					t.Errorf("%s: incomplete %v, want %v", metric, incomplete, want.IncompleteServices)
				}
			}
		})
	}
}

// storageSum is the Fort's sum of one count.
type storageSum struct {
	Bytes              *string  `json:"bytes"`
	IncompleteServices []string `json:"incomplete_services"`
}

func (s storageSum) String() string {
	if s.Bytes == nil {
		return "unknown"
	}
	return *s.Bytes
}

// A reason from a newer service must not make its report unreadable.
func TestStorageUsageUnknownReason(t *testing.T) {
	var u commonv1.StorageUsage
	err := wire.Unmarshal([]byte(`{"service":"nexus","as_of":"2026-12-29T04:00:00Z","incomplete":true,"incomplete_reason":"STORAGE_INCOMPLETE_REASON_FUTURE"}`), &u)
	if err != nil {
		t.Fatal(err)
	}
	if !u.GetIncomplete() || u.GetIncompleteReason() != 0 || !validStorageUsage(&u) {
		t.Errorf("got %v", &u)
	}
}
