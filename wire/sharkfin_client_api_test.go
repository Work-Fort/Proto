package wire_test

import (
	"encoding/json"
	"reflect"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

// sharkfinClientSamples are bodies and frames of Sharkfin's channel, message
// and card endpoints and its WebSocket.
func sharkfinClientSamples() map[string]proto.Message {
	object := func(v map[string]any) *structpb.Struct {
		s, err := structpb.NewStruct(v)
		if err != nil {
			panic(err)
		}
		return s
	}
	messages, err := structpb.NewList([]any{map[string]any{
		"version":       "1.0",
		"createSurface": map[string]any{"surfaceId": "main", "components": []any{map[string]any{"id": "root", "component": "Text", "text": "Ready"}}},
	}})
	if err != nil {
		panic(err)
	}
	card := &sharkfinv1.A2UICard{SurfaceId: "main", Revision: 2, Messages: messages}
	const uuid = "0b7e1a52-2c1d-4c39-9d0e-3f5f2f6c1a10"
	const sentAt = "2026-12-20T15:21:58Z"
	at := timestamppb.New(firedAt)
	picture := &sharkfinv1.Attachment{
		Id: "att_1", Filename: "plan.png", ContentType: "image/png", SizeBytes: 2048, Width: proto.Int32(640), Height: proto.Int32(480),
		Inline: true, Url: "/media/att_1?sig=example", UrlExpiresAt: "2026-12-20T16:21:58Z",
	}
	return map[string]proto.Message{
		"sharkfin/v1/list_channels_response.json": &sharkfinv1.ListChannelsResponse{Channels: []*sharkfinv1.ChannelRecord{
			{
				Id: 7, Uuid: uuid, Name: "design-web", DisplayName: "web", ParentId: proto.Int64(3), ParentUuid: "5d0c4b1e-7a86-4f0b-8a55-0d8f6f2f7c11", ParentName: "design",
				Public: true, Member: true, NotifyLevel: "mentions", Starred: true, Aliases: []string{"web-design"},
				Team: &sharkfinv1.ChannelTeam{Id: "team_1", Slug: "design", Name: "Design"},
			},
			{Id: 9, Uuid: "c1b6a7f0-91f1-4c55-b1c9-6b1a5b0e2d42", Name: "old-plans", Archived: true, ArchivedAt: sentAt, ArchivedBy: "alice"},
		}},
		"sharkfin/v1/update_channel_request.json":       &sharkfinv1.UpdateChannelRequest{Public: proto.Bool(false)},
		"sharkfin/v1/update_channel_request_clear.json": &sharkfinv1.UpdateChannelRequest{Parent: proto.String("")},
		"sharkfin/v1/set_channel_notify_request.json":   &sharkfinv1.SetChannelNotifyRequest{Level: "all", NotifyCritical: proto.Bool(false), Duration: "2h"},
		"sharkfin/v1/update_webhook_request.json":       &sharkfinv1.UpdateWebhookRequest{Format: "proto"},
		"sharkfin/v1/list_messages_response.json": &sharkfinv1.ListMessagesResponse{Channel: "design", Messages: []*sharkfinv1.ChannelMessage{
			{
				Id: 4821, Seq: 12, From: "alice", FromType: "user", Body: "Which one, @bob?", Metadata: proto.String(`{"sender_metadata":{"team":"design"}}`),
				Reactions:       []*sharkfinv1.ReactionGroup{{Emoji: "👍", Count: 2, Users: []string{"bob", "carol"}}},
				PromptResponses: []*sharkfinv1.QuestionAnswer{{MessageId: 4821, Responder: "bob", Choices: []string{"A"}, ReplyMessageId: proto.Int64(4830), ReplySeq: proto.Int64(14), RespondedAt: at}},
				Attachments:     []*sharkfinv1.Attachment{picture}, SentAt: sentAt, Mentions: []string{"bob"},
			},
			{Id: 4822, Seq: 13, From: "helper", FromType: "agent", Body: "Two left", SentAt: sentAt, ThreadId: proto.Int64(4821),
				ChecklistState: []*sharkfinv1.ChecklistItemState{{ItemId: "A", Checked: true, CheckedBy: "bob", CheckedAt: at}, {ItemId: "B", CheckedBy: "carol", CheckedAt: at}}},
		}},
		"sharkfin/v1/act_on_card_request.json": &sharkfinv1.ActOnCardRequest{
			Revision: 2, ClickId: "c-1", Action: object(map[string]any{"name": "approve", "sourceComponentId": "ok", "context": map[string]any{"count": 3}}),
			DataModel: structpb.NewStructValue(object(map[string]any{"note": "fine"})), ConfirmedText: proto.String("Approve"),
		},
		"sharkfin/v1/stale_card_error.json": &sharkfinv1.StaleCardError{Error: "the card has changed", LatestRevision: 2, Card: card},
		"sharkfin/v1/card_revision.json": &sharkfinv1.CardRevision{
			MessageId: 4821, Seq: 12, Channel: "design", Revision: 2, LatestRevision: 3, Card: card, CreatedAt: at, Attachments: []*sharkfinv1.Attachment{picture},
		},
		"sharkfin/v1/new_message.json": &sharkfinv1.NewMessage{
			Id: 4823, Seq: 14, Channel: "design", ChannelUuid: uuid, ChannelType: "channel", From: "alice", FromType: "user", Body: "@bob done",
			SentAt: sentAt, Mentions: []string{"bob"}, Notify: "active",
		},
		"sharkfin/v1/socket_frame_request.json": &sharkfinv1.SocketFrame{Type: "channel_star", D: object(map[string]any{"channel": "design", "starred": false}), Ref: "5"},
		"sharkfin/v1/socket_frame_error.json":   &sharkfinv1.SocketFrame{Type: "error", D: object(map[string]any{"message": "channel not found"}), Ref: "5", Ok: proto.Bool(false)},
	}
}

// Every field of the bodies as Sharkfin's handlers read and write them
// (pkg/daemon at 0b0f1d0). Each case sets every field of its type; the ones that
// a body never has are named in without.
func TestSharkfinClientBodies(t *testing.T) {
	const (
		at      = `"2026-12-20T15:21:58Z"`
		target  = `"message_id":4821,"channel":"c","seq":12`
		asset   = `{"id":"cm_1","kind":"CUSTOM_MEDIA_KIND_EMOJI","name":"e","alt_text":"t","media_url":"u","still_url":"s","animated":true,"width":1,"height":2,"retired":true,"redacted":true}`
		custom  = `"custom_emoji_id":"cm_1","custom_emoji":` + asset
		spans   = `"custom_emoji_spans":[{"start":1,"end":5,"asset_id":"cm_1","fallback_name":"e"}]`
		images  = spans + `,"custom_emojis":[` + asset + `],"sticker":` + asset
		group   = `{"emoji":"e","count":2,"users":["a","b"],` + custom + `}`
		team    = `{"id":"team_1","slug":"s","name":"n"}`
		file    = `"id":"att_1","filename":"f","content_type":"image/png","size_bytes":9,"width":1,"height":2,"duration_ms":3,"inline":true,"url":"u","url_expires_at":` + at
		steps   = `"steps":[{"label":"l","state":"done"}]`
		header  = `"header":{"title":"t","subtitle":"s","icon":"i","action_label":"l","action_url":"/a"}`
		outcome = `{"verb":"v","detail":"d",` + steps + `}`
		answer  = `{"message_id":4821,"responder":"r","choices":["A"],"other_text":"o","reply_message_id":5,"reply_seq":6,"responded_at":` + at + `,"withdrawn":true,"reason":"x","note":"n","outcome":` + outcome + `,"id":9}`
		item    = `{"item_id":"A","checked":true,"checked_by":"b","checked_at":` + at + `}`
		card    = `{"messages":[{"version":"1.0"}],"revision":2,"surfaceId":"main"}`
		parent  = `"parent_id":3,"parent_uuid":"pu","parent_name":"pn"`
		msg     = `"id":1,"seq":2,"channel":"c","from":"f","from_type":"user","body":"b","metadata":"{}","thread_id":3,"attachments":[{` + file + `}],"sent_at":` + at + `,"mentions":["m"],"mentions_explicit":true,` + images
		links   = `"link_previews":[{"url":"https://example.com/","site_name":"s","title":"t","description":"d","theme_color":"#1a2b3c","card_type":"large","image_url":"/i","image_width":2,"image_height":1,"image_alt":"a","icon_url":"/c"}],"link_previews_pending":true,"link_previews_removed":true`
		notice  = `"service_card":{"layout":"full","tone":"info","icon":"info","title":"t","subtitle":"s","context_label":"c","actor":{"username":"u","display_name":"d","verb":"v"},"summary":"m","detail":"d","markdown":"k","notice":{"tone":"info","icon":"info","text":"t"},"items":[{"tone":"info","icon":"info","label":"l","action_label":"a","url":"/u"}],"action":{"label":"l","url":"/u"},"ref_label":"r"}`
		state   = `"reactions":[` + group + `],"prompt_responses":[` + answer + `],"checklist_state":[` + item + `]`
		event   = `"channel":"c","channel_uuid":"u","channel_type":"channel","message_id":4821,"seq":12`
		record  = `{"id":1,"uuid":"u","name":"n","display_name":"d",` + parent + `,"public":true,"member":true,"notify_level":"all","notify_critical":true,"archived":true,"archived_at":` + at + `,"archived_by":"a","starred":true,"aliases":["o"],"team":` + team + `,"default":true}`
	)
	for _, c := range []struct {
		body    string
		msg     proto.Message
		without string
	}{
		// channel_api.proto and channel.proto
		{record, &sharkfinv1.ChannelRecord{}, ""},
		{`{"include_archived":true}`, &sharkfinv1.ListChannelsRequest{}, ""},
		{`{"channels":[` + record + `]}`, &sharkfinv1.ListChannelsResponse{}, ""},
		{`{"name":"","display_name":"","public":false,"team":"","default":false,"parent":""}`, &sharkfinv1.UpdateChannelRequest{}, ""},
		{`{"channel":"c","name":"n","display_name":""}`, &sharkfinv1.RenameChannelRequest{}, ""},
		{`{"id":1,"uuid":"u","old_name":"o","new_name":"n","public":true,"sub_channels":[{"id":2,"uuid":"u","old_name":"o","new_name":"n"}]}`, &sharkfinv1.RenameChannelResponse{}, ""},
		{`{"id":1,"uuid":"u","name":"n","display_name":"d"}`, &sharkfinv1.SetChannelDisplayNameResponse{}, ""},
		{`{"channel":"c","public":false}`, &sharkfinv1.SetChannelVisibilityRequest{}, ""},
		{`{"id":1,"uuid":"u","name":"n","public":true}`, &sharkfinv1.SetChannelVisibilityResponse{}, ""},
		{`{"id":1,"uuid":"u","name":"n","team":` + team + `}`, &sharkfinv1.SetChannelTeamResponse{}, ""},
		{`{"id":1,"uuid":"u","name":"n","default":false}`, &sharkfinv1.SetChannelDefaultResponse{}, ""},
		{`{"channel":"c","parent":""}`, &sharkfinv1.MoveChannelRequest{}, ""},
		{`{"id":1,"uuid":"u","name":"n","display_name":"d","public":true,` + parent + `}`, &sharkfinv1.MoveChannelResponse{}, ""},
		{`{"channel":"c"}`, &sharkfinv1.ArchiveChannelRequest{}, ""},
		{`{"id":1,"uuid":"u","name":"n","public":true,"archived":true,"archived_at":` + at + `,"archived_by":"a"}`, &sharkfinv1.ArchiveChannelResponse{}, ""},
		{`{"channel":"c","username":"u"}`, &sharkfinv1.InviteToChannelRequest{}, ""},
		{`{"channel":"c"}`, &sharkfinv1.JoinChannelRequest{}, ""},
		{`{"channel":"c","level":"all","notify_critical":false,"duration":"2h","expires_at":` + at + `,"permanent":true}`, &sharkfinv1.SetChannelNotifyRequest{}, ""},
		{`{"channel":"c","notify_level":"all","notify_critical":true,"expires_at":` + at + `}`, &sharkfinv1.SetChannelNotifyResponse{}, ""},
		{`{"channel":"c","starred":false}`, &sharkfinv1.SetChannelStarRequest{}, ""},
		{`{"channel":"c","uuid":"u","type":"dm","starred":true}`, &sharkfinv1.ChannelStar{}, ""},
		{`{"alias":"a"}`, &sharkfinv1.AddChannelAliasRequest{}, ""},
		{`{"alias":"a","channel_id":1,"channel_uuid":"u","channel_name":"n","created_at":` + at + `}`, &sharkfinv1.ChannelAlias{}, ""},
		{`{"id":1,"uuid":"u","name":"n","public":false,"team":` + team + `,"default":false,"display_name":"d",` + parent + `}`, &sharkfinv1.ChannelUpdated{}, ""},

		// message_api.proto and rest_api.proto
		{`{` + msg + `,"channel_type":"channel",` + state + `,` + links + `,` + notice + `}`, &sharkfinv1.ChannelMessage{}, ""},
		{`{"channel":"c","before":0,"after":0,"before_seq":0,"after_seq":0,"limit":5,"thread_id":0}`, &sharkfinv1.ListMessagesRequest{}, ""},
		{`{"channel":"c","messages":[{` + msg + `}]}`, &sharkfinv1.ListMessagesResponse{}, ""},
		{`{` + target + `,"channel_uuid":"u","reactions":[` + group + `]}`, &sharkfinv1.ListReactionsResponse{}, ""},
		{`{` + target + `,"channel_uuid":"u","emoji":"e","added":true,"changed":true,"reactions":[` + group + `],` + custom + `}`, &sharkfinv1.AddReactionResponse{}, ""},
		{`{"channel":"c","message_id":0}`, &sharkfinv1.MarkReadRequest{}, ""},
		{`{"channel":"c","channel_uuid":"u","latest_message_id":9,"cursors":[{"username":"u","display_name":"d","type":"user","last_read_message_id":8,"updated_at":` + at + `}]}`, &sharkfinv1.ListReadCursorsResponse{}, ""},
		{`{` + target + `,"choices":["A"],"other_text":"","sender_metadata":{"a":"b"},"note":"n"}`, &sharkfinv1.AnswerQuestionRequest{}, ""},
		{`{` + target + `,"channel_uuid":"u","summary":"s","response":` + answer + `,"note_message_id":7,"note_seq":8}`, &sharkfinv1.AnswerQuestionResponse{}, ""},
		{`{` + target + `,"item_id":"A","checked":false,"sender_metadata":{"a":"b"}}`, &sharkfinv1.ToggleChecklistItemRequest{}, ""},
		{`{` + target + `,"channel_uuid":"u","item_id":"A","checked":true,"changed":true,"done":1,"total":2,"completed":true,"checklist_state":[` + item + `],"reply_id":7,"reply_seq":8,"response":` + answer + `}`, &sharkfinv1.ToggleChecklistItemResponse{}, ""},
		{`{` + file + `,"status":"attached","channel":"c","channel_uuid":"u"}`, &sharkfinv1.AttachmentDetails{}, "removal"},
		{`{"channel":"c","question":"q","options":[{"id":"A","label":"l","image":"i","media":"m","allow_note":true,"requires_note":true}],"multi":true,"checklist":true,"other":true,"for":["f"],"attachment_ids":["a"],"media":"m","other_label":"o","sender_metadata":{"a":"b"},"reply_to":["r"],` + header + `,` + steps + `}`, &sharkfinv1.AskQuestionRequest{}, ""},
		{`{"summary":"s","withdrawn":true,"resolved_by":"r","silent":false,"choices":["A"],"source":"flow","outcome":` + outcome + `,"note":"n"}`, &sharkfinv1.ResolveQuestionRequest{}, ""},
		{`{"outcome":` + outcome + `,"response_id":9}`, &sharkfinv1.UpdatePromptOutcomeRequest{}, ""},
		{`{` + target + `,"channel_uuid":"u","response":` + answer + `}`, &sharkfinv1.UpdatePromptOutcomeResponse{}, ""},
		{`{"id":1,"seq":2,"channel":"c","unreadable_mentions":["m"],` + images + `}`, &sharkfinv1.SendMessageResponse{}, "sent_at body metadata attachments unresolved_mentions"},
		{`{"format":"legacy"}`, &sharkfinv1.UpdateWebhookRequest{}, ""},
		{`{"id":"w","url":"u","format":"proto","active":true}`, &sharkfinv1.MessageWebhook{}, ""},

		// card_api.proto
		{`{` + target + `,"revision":2,"click_id":"k","action":{"name":"n"},"dataModel":{"a":1.5},"confirmed_text":"","sender_metadata":{"a":"b"}}`, &sharkfinv1.ActOnCardRequest{}, ""},
		{`{"action_id":1,` + target + `,"revision":2,"reply_id":7,"reply_seq":8,"repeat":true}`, &sharkfinv1.ActOnCardResponse{}, ""},
		{`{"error":"e","latest_revision":2,"closed":true,"card":` + card + `}`, &sharkfinv1.StaleCardError{}, ""},
		{`{"error":"e","text":"t"}`, &sharkfinv1.CardConfirmationRequired{}, ""},
		{`{"error":"e","errors":[{"code":"c","surfaceId":"s","path":"/0","message":"m"}]}`, &sharkfinv1.InvalidCardError{}, ""},
		{`{` + target + `,"a2ui":[{"version":"1.0"}],"expected_revision":2}`, &sharkfinv1.UpdateCardRequest{}, ""},
		{`{` + target + `,"a2ui":"[]","expected_revision":2}`, &sharkfinv1.UpdateCardRequest{}, ""},
		{`{` + target + `,"revision":2,"closed":true,"updated_at":` + at + `,"renderer_function_response":{"version":"1.0"}}`, &sharkfinv1.UpdateCardResponse{}, ""},
		{`{` + target + `,"revision":2,"latest_revision":3,"closed":true,"card":` + card + `,"created_at":` + at + `,"attachments":[{` + file + `}]}`, &sharkfinv1.CardRevision{}, ""},
		{`{"id":1,` + target + `,"revision":2,"actor":"a","name":"n","source_component_id":"s","reply_id":7,"reply_seq":8,"text":"fixed","created_at":` + at + `,"payload":{"context":{},"dataModel":null}}`, &sharkfinv1.StoredCardAction{}, ""},
		{`{` + target + `,"revision":2,"code":"c","component_id":"i","path":"/p"}`, &sharkfinv1.ReportCardErrorRequest{}, ""},
		{`{}`, &sharkfinv1.ReportCardErrorResponse{}, ""},
		{`{` + target + `,"revision":2,"latest_revision":3,"errors":[{"version":"1.0","error":{"code":"c"}}]}`, &sharkfinv1.ListCardErrorsResponse{}, ""},

		// socket.proto: frames, requests and replies
		{`{"type":"reply","d":{"a":"b"},"ref":"1","ok":false}`, &sharkfinv1.SocketFrame{}, ""},
		{`{"message":"m","custom_media":{"code":"CUSTOM_MEDIA_ERROR_CODE_NOT_FOUND","message":"m"}}`, &sharkfinv1.SocketError{}, ""},
		{`{"version":"v"}`, &sharkfinv1.SocketVersion{}, ""},
		{`{"permissions":["p"],"teams":[` + team + `]}`, &sharkfinv1.ClientCapabilities{}, ""},
		{`{"state":"idle","work_item":"w"}`, &sharkfinv1.SetPresenceStateRequest{}, ""},
		{`{"users":[{"username":"u","online":true,"type":"agent","state":"idle","work_item":"w","last_seen":` + at + `,"metadata":{"a":"b"},"autocomplete_hidden":true,"avatar_ref":"v","status":{"text":"t","emoji":"e","expires_at":` + at + `},"display_name":"d"}]}`, &sharkfinv1.ListChatUsersResponse{}, ""},
		{`{"channel":"c","body":"b","thread_id":0,"metadata":"{}","attachment_ids":["a"],"reply_to":["r"],"a2ui":[{"version":"1.0"}],"for":["f"],` + spans + `,"sticker_id":"cm_2"}`, &sharkfinv1.SocketSendMessageRequest{}, ""},
		{`{"before_id":0,"limit":5,"mentions_only":true}`, &sharkfinv1.ListFeedRequest{}, ""},
		{`{"messages":[{` + msg + `,` + state + `}],"has_more":true}`, &sharkfinv1.ListFeedResponse{}, ""},
		{`{"channel":"c","mentions_only":true,"thread_id":0}`, &sharkfinv1.ListUnreadMessagesRequest{}, ""},
		{`{"messages":[{` + msg + `,` + state + `}]}`, &sharkfinv1.ListUnreadMessagesResponse{}, ""},
		{`{"counts":[{"channel":"c","type":"dm","unread_count":2,"mention_count":1}]}`, &sharkfinv1.ListUnreadCountsResponse{}, ""},
		{`{"dms":[{"channel":"c","participant":"p","starred":true,"notify_level":"all","notify_critical":true}]}`, &sharkfinv1.ListDirectMessagesResponse{}, ""},
		{`{"username":"u"}`, &sharkfinv1.OpenDirectMessageRequest{}, ""},
		{`{"channel":"c","participant":"p","created":true}`, &sharkfinv1.OpenDirectMessageResponse{}, ""},
		{`{"channel":"c"}`, &sharkfinv1.ListReadCursorsRequest{}, ""},
		{`{"key":"k","value":"v"}`, &sharkfinv1.SetServerSettingRequest{}, ""},
		{`{"settings":{"k":""}}`, &sharkfinv1.GetServerSettingsResponse{}, ""},
		{`{"slug":"s"}`, &sharkfinv1.MentionGroupRequest{}, ""},
		{`{"id":1,"slug":"s"}`, &sharkfinv1.CreateMentionGroupResponse{}, ""},
		{`{"id":1,"slug":"s","mode":"broadcast","created_by":"c","members":["m"],"created_at":` + at + `}`, &sharkfinv1.MentionGroup{}, ""},
		{`{"groups":[{"id":1,"slug":"s"}]}`, &sharkfinv1.ListMentionGroupsResponse{}, ""},
		{`{"slug":"s","username":"u"}`, &sharkfinv1.MentionGroupMemberRequest{}, ""},
		{`{"handle":"h"}`, &sharkfinv1.ChangeHandleHolderRequest{}, ""},
		{`{"slug":"s","holder":"h","previous_holder":"p","changed":true}`, &sharkfinv1.HandleHolderChange{}, ""},
		{`{"all":true}`, &sharkfinv1.ListHandlesRequest{}, ""},
		{`{"handles":[{"slug":"s","mode":"exclusive","holder":"h","holder_online":true,"members":["m"],"created_by":"c"}]}`, &sharkfinv1.ListHandlesResponse{}, ""},
		{`{` + target + `,"emoji":"e","custom_emoji_id":"cm_1"}`, &sharkfinv1.ReactToMessageRequest{}, ""},
		{`{` + target + `}`, &sharkfinv1.ListReactionsRequest{}, ""},

		// socket.proto: events
		{`{` + msg + `,"channel_uuid":"u","channel_type":"dm","notify":"none",` + links + `,` + notice + `}`, &sharkfinv1.NewMessage{}, ""},
		{`{` + target + `,` + links + `}`, &sharkfinv1.MessageLinkPreviewsUpdated{}, ""},
		{`{"username":"u","status":"online","state":"idle","work_item":"w","type":"agent"}`, &sharkfinv1.PresenceChanged{}, ""},
		{`{"username":"u","metadata":{"a":"b"}}`, &sharkfinv1.UserUpdated{}, ""},
		{`{"id":1,"uuid":"u","old_name":"o","new_name":"n","aliases":["o"]}`, &sharkfinv1.ChannelRenamed{}, ""},
		{`{"id":1,"uuid":"u","name":"n","aliases":["o"]}`, &sharkfinv1.ChannelAliasesChanged{}, ""},
		{`{"id":1,"uuid":"u","name":"n","archived":false,"archived_by":"a","archived_at":` + at + `}`, &sharkfinv1.ChannelArchived{}, ""},
		{`{"channel":"c","channel_uuid":"u","username":"n","type":"user","last_read_message_id":8,"updated_at":` + at + `}`, &sharkfinv1.ReadCursorMoved{}, ""},
		{`{` + event + `,"emoji":"e","username":"n","reactions":[` + group + `],` + custom + `}`, &sharkfinv1.ReactionChanged{}, ""},
		{`{` + event + `,"response":` + answer + `,"source":"flow"}`, &sharkfinv1.QuestionClosed{}, ""},
		{`{` + event + `,"response":` + answer + `}`, &sharkfinv1.PromptOutcomeUpdated{}, ""},
		{`{` + event + `,"item_id":"A","checked":true,"by":"b","done":1,"total":2,"completed":true,"checklist_state":[` + item + `]}`, &sharkfinv1.ChecklistUpdated{}, ""},
		{`{"channel":"c","channel_type":"dm","from":"f","message_id":4821}`, &sharkfinv1.PresenceMessageNotice{}, ""},
	} {
		checkFullBody(t, c.body, c.msg, c.without)
	}
}

// checkFullBody checks that msg has a field for every key of body, that body sets
// every field of msg but those named in without, and that msg writes body again.
func checkFullBody(t *testing.T, body string, msg proto.Message, without string) {
	t.Helper()
	desc := msg.ProtoReflect().Descriptor()
	t.Run(string(desc.Name()), func(t *testing.T) {
		if err := protojson.Unmarshal([]byte(body), msg); err != nil {
			t.Fatalf("a key without a field: %v", err)
		}
		var missing []string
		for i := 0; i < desc.Fields().Len(); i++ {
			if f := desc.Fields().Get(i); !msg.ProtoReflect().Has(f) {
				missing = append(missing, string(f.Name()))
			}
		}
		if got := strings.Join(missing, " "); got != without {
			t.Errorf("fields without a value: got %q, want %q", got, without)
		}
		raw, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		if got, want := numbersAsText(t, raw), numbersAsText(t, []byte(body)); !reflect.DeepEqual(got, want) {
			t.Errorf("written again:\n got %v\nwant %v", got, want)
		}
	})
}

// numbersAsText decodes JSON with every number as a string: Sharkfin writes IDs
// as numbers, the wire helpers write them as strings.
func numbersAsText(t *testing.T, raw []byte) any {
	t.Helper()
	dec := json.NewDecoder(strings.NewReader(string(raw)))
	dec.UseNumber()
	var v any
	if err := dec.Decode(&v); err != nil {
		t.Fatal(err)
	}
	var walk func(any) any
	walk = func(v any) any {
		switch v := v.(type) {
		case json.Number:
			return v.String()
		case []any:
			for i := range v {
				v[i] = walk(v[i])
			}
		case map[string]any:
			for k := range v {
				v[k] = walk(v[k])
			}
		}
		return v
	}
	return walk(v)
}

// Sharkfin sends null for a user without metadata, and leaves `d` out of a
// reply without data.
func TestSharkfinFramesWithoutData(t *testing.T) {
	decodeReencode(t, `{"username":"u","metadata":null}`, &sharkfinv1.UserUpdated{}, `{"username":"u"}`)
	decodeReencode(t, `{"type":"reply","ref":"1","ok":true}`, &sharkfinv1.SocketFrame{}, `{"type":"reply","ref":"1","ok":true}`)
	decodeReencode(t, `{"id":"4821","seq":12}`, &sharkfinv1.ChannelMessage{}, `{"id":"4821","seq":"12"}`)
}

func TestSharkfinClientSampleRoundTrip(t *testing.T) {
	for name, want := range sharkfinClientSamples() {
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
