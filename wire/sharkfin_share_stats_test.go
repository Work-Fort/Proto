package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

// sharkfinShareStatsSamples are bodies of Sharkfin's file sharing and message
// statistics endpoints.
func sharkfinShareStatsSamples() map[string]proto.Message {
	const (
		created = "2026-12-24T14:00:00Z"
		expires = "2026-12-25T14:00:00Z"
		url     = "https://chat.example.com/s/example-token"
	)
	hourly := make([]int64, 24)
	hourly[8], hourly[13] = 3, 2
	return map[string]proto.Message{
		"sharkfin/v1/get_attachment_share_response.json": &sharkfinv1.GetAttachmentShareResponse{
			Active: true, Token: "example-token", Url: url, ExpiresAt: expires, CreatedAt: created, CanShare: true,
		},
		"sharkfin/v1/create_attachment_share_request.json": &sharkfinv1.CreateAttachmentShareRequest{TtlSeconds: 86400, Replace: true},
		"sharkfin/v1/attachment_share_link.json": &sharkfinv1.AttachmentShareLink{
			Token: "example-token", Url: url, ExpiresAt: expires, CreatedAt: created,
		},
		"sharkfin/v1/attachment_share_exists_error.json": &sharkfinv1.AttachmentShareExistsError{
			Error: "attachment already has an active public link", Active: true, Token: "example-token", Url: url, ExpiresAt: expires, CreatedAt: created,
		},
		"sharkfin/v1/get_message_stats_response.json": &sharkfinv1.GetMessageStatsResponse{
			Days: 7, TimeZone: "America/Edmonton",
			Totals: &sharkfinv1.MessageStatsTotals{
				Today:   &sharkfinv1.MessageStatsTotal{Count: 3, Previous: 1},
				Week:    &sharkfinv1.MessageStatsTotal{Count: 5},
				AllTime: &sharkfinv1.MessageStatsTotal{Count: 12, Previous: 7},
			},
			Daily: []*sharkfinv1.MessageStatsDay{
				{Date: "2026-12-18", Total: 7},
				{Date: "2026-12-19", Total: 7},
				{Date: "2026-12-20", Total: 7},
				{Date: "2026-12-21", Total: 7},
				{Date: "2026-12-22", Count: 1, Total: 8},
				{Date: "2026-12-23", Count: 1, Total: 9},
				{Date: "2026-12-24", Count: 3, Total: 12},
			},
			Hourly:   hourly,
			Channels: []*sharkfinv1.MessageStatsChannel{{Uuid: "0b7e1a52-2c1d-4c39-9d0e-3f5f2f6c1a10", Name: "design", Count: 4}},
			Senders:  &sharkfinv1.MessageStatsSenders{People: 2, Agents: 3},
		},
	}
}

// Every field of the bodies as Sharkfin's handlers read and write them
// (pkg/daemon/media_share.go and message_stats.go at d08d81d).
func TestSharkfinShareStatsBodies(t *testing.T) {
	const (
		link  = `"token":"t","url":"https://chat.example.com/s/t","expires_at":"2026-12-25T14:00:00Z","created_at":"2026-12-24T14:00:00Z"`
		total = `{"count":2,"previous":1}`
	)
	for _, c := range []struct {
		body string
		msg  proto.Message
	}{
		// attachment_share.proto
		{`{"active":true,` + link + `,"can_share":true}`, &sharkfinv1.GetAttachmentShareResponse{}},
		{`{"ttl_seconds":7776000,"replace":true}`, &sharkfinv1.CreateAttachmentShareRequest{}},
		{`{` + link + `}`, &sharkfinv1.AttachmentShareLink{}},
		{`{"error":"e","active":true,` + link + `}`, &sharkfinv1.AttachmentShareExistsError{}},

		// message_stats.proto
		{`{"days":7,"time_zone":"UTC","totals":{"today":` + total + `,"week":` + total + `,"all_time":` + total + `},` +
			`"daily":[{"date":"2026-12-24","count":2,"total":9}],"hourly":[0,2],"channels":[{"uuid":"u","name":"n","count":2}],` +
			`"senders":{"people":1,"agents":2,"services":3}}`, &sharkfinv1.GetMessageStatsResponse{}},
	} {
		checkFullBody(t, c.body, c.msg, "")
	}
}

// Bodies that Sharkfin writes otherwise than the wire helpers.
func TestSharkfinShareStatsTodaysBodies(t *testing.T) {
	// No link, and the caller may not make one.
	decodeReencode(t, `{"active":false,"can_share":false}`, &sharkfinv1.GetAttachmentShareResponse{}, `{}`)
	// No messages: the hours stay.
	decodeReencode(t, `{"days":7,"time_zone":"UTC","totals":{"today":{"count":0,"previous":0}},"daily":[{"date":"2026-12-24","count":0,"total":0}],`+
		`"hourly":[0,0],"channels":[],"senders":{"people":0,"agents":0,"services":0}}`, &sharkfinv1.GetMessageStatsResponse{},
		`{"days":7,"time_zone":"UTC","totals":{"today":{}},"daily":[{"date":"2026-12-24"}],"hourly":["0","0"],"senders":{}}`)
}

func TestSharkfinShareStatsSampleRoundTrip(t *testing.T) {
	for name, want := range sharkfinShareStatsSamples() {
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

// Sharkfin decodes ttl_seconds as a JSON number, so it must not become a string.
func TestCreateAttachmentShareRequestWritesNumber(t *testing.T) {
	raw, err := wire.Marshal(&sharkfinv1.CreateAttachmentShareRequest{TtlSeconds: 300})
	if err != nil || string(raw) != `{"ttl_seconds":300}` {
		t.Errorf("got %s, err %v", raw, err)
	}
}
