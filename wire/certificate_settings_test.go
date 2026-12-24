package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

// certificateSettingsSamples are Pylon host suffix grant, internal suffix and
// certificate settings bodies. The projects and names are the ones the route
// samples use.
func certificateSettingsSamples() map[string]proto.Message {
	wiki := &pylonv1.HostSuffixGrant{
		ProjectId: "prj_wiki", Suffix: "wiki.example.com", Sources: []string{"internal", "public"},
	}
	defaults := &pylonv1.CertificateSettings{PublicNamesPerWeek: 5, Revision: 1}
	stored := &pylonv1.CertificateSettings{
		PublicEnabled:        true,
		PublicNamesPerWeek:   5,
		PublicDirectoryUrl:   "https://acme.example.com/directory",
		InternalDirectoryUrl: "https://ca.hosted.example/acme/directory",
		InternalEabKeyId:     "eab_example",
		PublicDnsProvider:    "route53",
		PublicDnsZoneId:      "ZEXAMPLE",
		CheckHttpNames:       true,
		Revision:             2,
		UpdatedAt:            timestamppb.New(firedAt),
	}

	return map[string]proto.Message{
		"pylon/v1/grant_host_suffix_request.json": &pylonv1.GrantHostSuffixRequest{
			ProjectId: wiki.ProjectId, Suffix: wiki.Suffix, Sources: wiki.Sources,
		},
		"pylon/v1/grant_host_suffix_response.json": &pylonv1.GrantHostSuffixResponse{Grant: wiki},
		"pylon/v1/list_host_suffix_grants_response.json": &pylonv1.ListHostSuffixGrantsResponse{
			Grants: []*pylonv1.HostSuffixGrant{
				{ProjectId: "prj_data", Suffix: "data.hosted.example", Sources: []string{"internal"}},
				wiki,
			},
			NextPageToken: "p2",
		},
		"pylon/v1/revoke_host_suffix_request.json": &pylonv1.RevokeHostSuffixRequest{
			ProjectId: wiki.ProjectId, Suffix: wiki.Suffix,
		},
		"pylon/v1/add_internal_suffix_request.json": &pylonv1.AddInternalSuffixRequest{Suffix: "hosted.example"},
		"pylon/v1/add_internal_suffix_response.json": &pylonv1.AddInternalSuffixResponse{
			Suffix: &pylonv1.InternalSuffix{Suffix: "hosted.example"},
		},
		"pylon/v1/list_internal_suffixes_response.json": &pylonv1.ListInternalSuffixesResponse{
			Suffixes:      []*pylonv1.InternalSuffix{{Suffix: "hosted.example"}, {Suffix: "lab.example"}},
			NextPageToken: "p2",
		},
		"pylon/v1/remove_internal_suffix_request.json":             &pylonv1.RemoveInternalSuffixRequest{Suffix: "lab.example"},
		"pylon/v1/get_certificate_settings_response.json":          &pylonv1.GetCertificateSettingsResponse{Settings: stored},
		"pylon/v1/get_certificate_settings_response_defaults.json": &pylonv1.GetCertificateSettingsResponse{Settings: defaults},
		"pylon/v1/update_certificate_settings_request.json": &pylonv1.UpdateCertificateSettingsRequest{
			BaseRevision:         1,
			PublicEnabled:        proto.Bool(true),
			PublicDirectoryUrl:   proto.String(stored.PublicDirectoryUrl),
			InternalDirectoryUrl: proto.String(stored.InternalDirectoryUrl),
			InternalEabKeyId:     proto.String(stored.InternalEabKeyId),
			PublicDnsProvider:    proto.String(stored.PublicDnsProvider),
			PublicDnsZoneId:      proto.String(stored.PublicDnsZoneId),
			CheckHttpNames:       proto.Bool(true),
		},
		"pylon/v1/update_certificate_settings_request_clear.json": &pylonv1.UpdateCertificateSettingsRequest{
			BaseRevision:         2,
			PublicEnabled:        proto.Bool(false),
			PublicNamesPerWeek:   proto.Uint32(0),
			PublicDirectoryUrl:   proto.String(""),
			InternalDirectoryUrl: proto.String(""),
			InternalEabKeyId:     proto.String(""),
			PublicDnsProvider:    proto.String(""),
			PublicDnsZoneId:      proto.String(""),
			CheckHttpNames:       proto.Bool(false),
		},
		"pylon/v1/update_certificate_settings_response.json": &pylonv1.UpdateCertificateSettingsResponse{Settings: stored},
		"pylon/v1/route_error_invalid_source.json": &pylonv1.RouteError{
			Code: "invalid_route", Message: "A certificate source is internal or public.", Field: "sources[1]",
		},
		"pylon/v1/route_error_missing_dns_zone.json": &pylonv1.RouteError{
			Code: "invalid_route", Message: "A public DNS provider needs a zone ID.", Field: "public_dns_zone_id",
		},
		"pylon/v1/route_error_stale_settings.json": &pylonv1.RouteError{
			Code: "stale_revision", Message: "The certificate settings changed; they are at revision 2 now.",
		},
	}
}

func TestCertificateSettingsRoundTrip(t *testing.T) {
	samples := certificateSettingsSamples()
	// Bodies without fields have no sample file.
	samples["get request"] = &pylonv1.GetCertificateSettingsRequest{}
	samples["revoke response"] = &pylonv1.RevokeHostSuffixResponse{}
	samples["remove response"] = &pylonv1.RemoveInternalSuffixResponse{}
	samples["list grants"] = &pylonv1.ListHostSuffixGrantsRequest{ProjectId: "prj_wiki", Limit: 50, PageToken: "p2"}
	samples["list suffixes"] = &pylonv1.ListInternalSuffixesRequest{Limit: 50, PageToken: "p2"}
	for name, want := range samples {
		raw, err := wire.Marshal(want)
		if err != nil {
			t.Fatal(err)
		}
		got := want.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, got); err != nil || !proto.Equal(got, want) {
			t.Errorf("%s: err %v, got %v", name, err, got)
		}
	}
}

// An update must tell a setting it doesn't name from one it turns off or
// empties.
func TestUpdateCertificateSettingsPresence(t *testing.T) {
	for body, want := range map[string]*pylonv1.UpdateCertificateSettingsRequest{
		`{}`:                            {},
		`{"public_enabled":false}`:      {PublicEnabled: proto.Bool(false)},
		`{"public_names_per_week":0}`:   {PublicNamesPerWeek: proto.Uint32(0)},
		`{"public_directory_url":""}`:   {PublicDirectoryUrl: proto.String("")},
		`{"internal_directory_url":""}`: {InternalDirectoryUrl: proto.String("")},
		`{"internal_eab_key_id":""}`:    {InternalEabKeyId: proto.String("")},
		`{"public_dns_provider":""}`:    {PublicDnsProvider: proto.String("")},
		`{"public_dns_zone_id":""}`:     {PublicDnsZoneId: proto.String("")},
		`{"check_http_names":false}`:    {CheckHttpNames: proto.Bool(false)},
	} {
		got := &pylonv1.UpdateCertificateSettingsRequest{}
		if err := wire.Unmarshal([]byte(body), got); err != nil || !proto.Equal(got, want) {
			t.Errorf("%s: err %v, got %v, want %v", body, err, got, want)
		}
	}
}
