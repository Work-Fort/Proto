package wire_test

import (
	"cmp"
	"encoding/json"
	"os"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
	"github.com/Work-Fort/Proto/wire"
)

type advisoryVectors struct {
	Feeds     []catalogEntryBody
	NewerFeed json.RawMessage `json:"newer_feed"`
	Matches   []struct {
		ID, Feed     string
		Installation struct {
			EntryDigest    string   `json:"entry_digest"`
			ContentDigests []string `json:"content_digests"`
		}
		Result []string // null: unknown
	}
	Bodies []catalogEntryBody
}

func loadAdvisoryVectors(t *testing.T) advisoryVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/armory_advisories_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v advisoryVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Feeds) == 0 || len(v.Matches) == 0 || len(v.Bodies) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

func sortedUnique(s []string) bool {
	return slices.IsSorted(s) && uniqueStrings(s)
}

func validAdvisory(a *armoryv1.SecurityAdvisory) bool {
	digests := slices.Concat(a.GetAffectedEntryDigests(), a.GetAffectedContentDigests())
	fixed := a.FixedVersion != nil
	return codeRE.MatchString(a.GetAdvisoryId()) && a.GetAdvisoryVersion() > 0 && a.GetStatus() != 0 &&
		a.GetEntryKind() != 0 && a.GetEntryId() != "" && len(digests) > 0 &&
		!slices.ContainsFunc(digests, func(d string) bool { return !sha256DigestRE.MatchString(d) }) &&
		sortedUnique(a.GetAffectedEntryDigests()) && sortedUnique(a.GetAffectedContentDigests()) &&
		a.GetSeverity() != 0 && a.GetSummary() != "" && len([]rune(a.GetSummary())) <= 500 &&
		!scanTime(a.GetPublishedAt()).IsZero() && !scanTime(a.GetUpdatedAt()).Before(scanTime(a.GetPublishedAt())) &&
		(!fixed || a.GetFixedVersion() != "") &&
		(fixed || a.GetStatus() != armoryv1.AdvisoryStatus_ADVISORY_STATUS_RESOLVED)
}

func TestArmoryAdvisoryFeeds(t *testing.T) {
	statuses, kinds := map[armoryv1.AdvisoryStatus]bool{}, map[armoryv1.CatalogEntryKind]bool{}
	for _, c := range loadAdvisoryVectors(t).Feeds {
		var feed armoryv1.AdvisoryFeed
		if err := protojson.Unmarshal(c.Body, &feed); err != nil { // refuses unknown keys
			t.Fatalf("%s: %v", c.ID, err)
		}
		checkBinary(t, &feed)
		if out := writeCatalogJSON(t, &feed); !sameJSON(t, out, c.Body) {
			t.Errorf("%s:\n got %s\nwant %s", c.ID, out, c.Body)
		}
		if feed.GetSchemaVersion() != 1 || scanTime(feed.GetGeneratedAt()).IsZero() {
			t.Errorf("%s: wrong version or time", c.ID)
		}
		order := func(a, b *armoryv1.SecurityAdvisory) int {
			return cmp.Or(cmp.Compare(a.GetEntryKind(), b.GetEntryKind()), cmp.Compare(a.GetEntryId(), b.GetEntryId()),
				cmp.Compare(a.GetAdvisoryId(), b.GetAdvisoryId()))
		}
		for i, a := range feed.GetAdvisories() {
			if !validAdvisory(a) {
				t.Errorf("%s: %s is not valid", c.ID, a.GetAdvisoryId())
			}
			if i > 0 && order(feed.Advisories[i-1], a) >= 0 {
				t.Errorf("%s: %s is twice or out of order", c.ID, a.GetAdvisoryId())
			}
			statuses[a.GetStatus()], kinds[a.GetEntryKind()] = true, true
		}
	}
	if len(statuses) != 4 || len(kinds) != 3 {
		t.Errorf("only statuses %v and kinds %v", statuses, kinds)
	}
}

// matchAdvisories is what a Fort does locally. nil: the installation is unknown.
func matchAdvisories(feed *armoryv1.AdvisoryFeed, entryDigest string, content []string) []string {
	if entryDigest == "" && len(content) == 0 {
		return nil
	}
	ids := []string{}
	for _, a := range feed.GetAdvisories() {
		if a.GetStatus() != armoryv1.AdvisoryStatus_ADVISORY_STATUS_WITHDRAWN &&
			(slices.Contains(a.GetAffectedEntryDigests(), entryDigest) ||
				slices.ContainsFunc(content, func(d string) bool { return slices.Contains(a.GetAffectedContentDigests(), d) })) {
			ids = append(ids, a.GetAdvisoryId())
		}
	}
	return ids
}

func TestArmoryAdvisoryMatches(t *testing.T) {
	v := loadAdvisoryVectors(t)
	feeds := map[string]json.RawMessage{"newer": v.NewerFeed}
	for _, f := range v.Feeds {
		feeds[f.ID] = f.Body
	}
	for _, c := range v.Matches {
		var feed armoryv1.AdvisoryFeed
		if err := wire.Unmarshal(feeds[c.Feed], &feed); err != nil {
			t.Fatalf("%s: %v", c.ID, err)
		}
		got := matchAdvisories(&feed, c.Installation.EntryDigest, c.Installation.ContentDigests)
		if (got == nil) != (c.Result == nil) || !slices.Equal(got, c.Result) {
			t.Errorf("%s: got %v, want %v", c.ID, got, c.Result)
		}
	}
}

// A value that a newer Armory adds must not cost a reader the whole feed.
func TestArmoryAdvisoryUnknownValues(t *testing.T) {
	raw := loadAdvisoryVectors(t).NewerFeed
	var feed armoryv1.AdvisoryFeed
	if err := protojson.Unmarshal(raw, &feed); err == nil {
		t.Error("the feed has nothing unknown")
	}
	feed.Reset()
	if err := wire.Unmarshal(raw, &feed); err != nil {
		t.Fatal(err)
	}
	if len(feed.Advisories) != 2 {
		t.Fatalf("%d advisories", len(feed.Advisories))
	}
	if a := feed.Advisories[0]; a.GetStatus() != 0 || a.GetEntryKind() != 0 || a.GetSeverity() != 0 || len(a.GetAffectedEntryDigests()) == 0 {
		t.Errorf("read as %v", a)
	}
}

func TestArmoryAccountBodies(t *testing.T) {
	for _, c := range loadAdvisoryVectors(t).Bodies {
		mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(c.Type))
		if err != nil {
			t.Fatal(err)
		}
		msg := mt.New().Interface()
		if err := protojson.Unmarshal(c.Body, msg); err != nil { // refuses unknown keys
			t.Fatalf("%s: %v", c.ID, err)
		}
		checkBinary(t, msg)
		for name, marshal := range map[string]func(proto.Message) ([]byte, error){"wire": wire.Marshal, "protojson": protojson.Marshal} {
			out, err := marshal(msg)
			if err != nil {
				t.Fatal(err)
			}
			if !sameJSON(t, out, c.Body) {
				t.Errorf("%s with %s:\n got %s\nwant %s", c.ID, name, out, c.Body)
			}
		}
	}
}

// reachable calls f for every field of d and of the messages in it.
func reachable(d protoreflect.MessageDescriptor, seen map[protoreflect.FullName]bool, f func(protoreflect.FieldDescriptor)) {
	if seen[d.FullName()] {
		return
	}
	seen[d.FullName()] = true
	for i := range d.Fields().Len() {
		fd := d.Fields().Get(i)
		f(fd)
		if fd.Message() != nil {
			reachable(fd.Message(), seen, f)
		}
	}
}

// No message of Armory can carry an email address, and no public one an account.
func TestArmoryKeepsAccountsPrivate(t *testing.T) {
	files := 0
	protoregistry.GlobalFiles.RangeFilesByPackage("workfort.armory.v1", func(fd protoreflect.FileDescriptor) bool {
		files++
		for i := range fd.Messages().Len() {
			reachable(fd.Messages().Get(i), map[protoreflect.FullName]bool{}, func(f protoreflect.FieldDescriptor) {
				if strings.Contains(string(f.Name()), "email") && f.FullName() != "workfort.armory.v1.UserProfile.email_verified" {
					t.Errorf("%s", f.FullName())
				}
			})
		}
		return true
	})
	if files == 0 {
		t.Fatal("no files")
	}
	for _, m := range []proto.Message{
		&armoryv1.Catalog{}, &armoryv1.AdvisoryFeed{}, &armoryv1.ListAppsResponse{}, &armoryv1.GetAppResponse{},
		&armoryv1.ListCatalogWorkflowsResponse{}, &armoryv1.GetCatalogWorkflowResponse{}, &armoryv1.ListCategoriesResponse{},
	} {
		d := m.ProtoReflect().Descriptor()
		reachable(d, map[protoreflect.FullName]bool{}, func(f protoreflect.FieldDescriptor) {
			for _, private := range []string{"issuer", "subject", "account", "email", "watch", "github"} {
				if strings.Contains(string(f.Name()), private) {
					t.Errorf("%s is in the public %s", f.FullName(), d.Name())
				}
			}
		})
	}
	// A watchlist is always the caller's: no request can name a user.
	for _, m := range []proto.Message{&armoryv1.WatchEntryRequest{}, &armoryv1.UnwatchEntryRequest{}} {
		if n := m.ProtoReflect().Descriptor().Fields().Len(); n != 2 {
			t.Errorf("%T has %d fields", m, n)
		}
	}
}
