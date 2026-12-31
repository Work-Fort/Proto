package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

// Every body of Pylon's catalog sources, with its exact JSON. The TypeScript
// cases in ts/src/catalog_source.test.ts are the same.
func TestCatalogSourceRoundTrip(t *testing.T) {
	const at = `"2026-12-17T08:30:00Z"`
	ts := timestamppb.New(firedAt)
	source := &pylonv1.CatalogSource{
		Id: "cat_1", Name: "Armory", Url: "https://apps.example.com/catalog.json", CreatedAt: ts, UpdatedAt: ts,
	}
	const sourceJSON = `{"id":"cat_1","name":"Armory","url":"https://apps.example.com/catalog.json","created_at":` + at + `,"updated_at":` + at + `}`
	for _, c := range []struct {
		name string
		msg  proto.Message
		want string
	}{
		{"source", source, sourceJSON},
		{"list", &pylonv1.ListCatalogSourcesResponse{CatalogSources: []*pylonv1.CatalogSource{
			source, {Id: "cat_2", Name: "Lab", Url: "http://10.0.0.5:8080/catalog.json", CreatedAt: ts, UpdatedAt: ts},
		}}, `{"catalog_sources":[` + sourceJSON + `,{"id":"cat_2","name":"Lab","url":"http://10.0.0.5:8080/catalog.json","created_at":` + at + `,"updated_at":` + at + `}]}`},
		{"empty list", &pylonv1.ListCatalogSourcesResponse{}, `{}`},
		{"create", &pylonv1.CreateCatalogSourceRequest{Name: "Lab", Url: "http://127.0.0.1:8080/catalog.json"},
			`{"name":"Lab","url":"http://127.0.0.1:8080/catalog.json"}`},
		{"patch both", &pylonv1.PatchCatalogSourceRequest{Name: proto.String("Lab"), Url: proto.String("https://lab.example.com/catalog.json")},
			`{"name":"Lab","url":"https://lab.example.com/catalog.json"}`},
		{"patch name", &pylonv1.PatchCatalogSourceRequest{Name: proto.String("Lab")}, `{"name":"Lab"}`},
		{"patch url", &pylonv1.PatchCatalogSourceRequest{Url: proto.String("https://lab.example.com/catalog.json")},
			`{"url":"https://lab.example.com/catalog.json"}`},
		{"patch nothing", &pylonv1.PatchCatalogSourceRequest{}, `{}`},
		{"patch present but empty", &pylonv1.PatchCatalogSourceRequest{Name: proto.String("")}, `{"name":""}`},
	} {
		t.Run(c.name, func(t *testing.T) {
			raw, err := wire.Marshal(c.msg)
			if err != nil {
				t.Fatal(err)
			}
			if string(raw) != c.want {
				t.Errorf("got %s\nwant %s", raw, c.want)
			}
			got := c.msg.ProtoReflect().New().Interface()
			if err := wire.Unmarshal([]byte(c.want), got); err != nil || !proto.Equal(got, c.msg) {
				t.Errorf("err %v, got %v, want %v", err, got, c.msg)
			}
		})
	}
}

func TestPatchCatalogSourceKeepsAbsentApartFromEmpty(t *testing.T) {
	var patch pylonv1.PatchCatalogSourceRequest
	if err := wire.Unmarshal([]byte(`{"name":""}`), &patch); err != nil {
		t.Fatal(err)
	}
	if patch.Name == nil || *patch.Name != "" || patch.Url != nil {
		t.Errorf("name %v, url %v: want an empty name and no url", patch.Name, patch.Url)
	}
}

// A Fort that approves no catalog is an empty list, however it is written.
func TestListCatalogSourcesReadsEmptyList(t *testing.T) {
	decodeReencode(t, `{"catalog_sources":[]}`, &pylonv1.ListCatalogSourcesResponse{}, `{}`)
}
