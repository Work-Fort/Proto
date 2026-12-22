package wire_test

import (
	"net/url"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
)

const sampleTicket = "example-ticket"

// bundleGame is the legacy game ID of the Pylon and Nexus samples, which still
// use game_id; the Combine samples use bundleApp.
const bundleGame = "game_antler_dash"

// gameLaunchSamples are the bodies for starting a game from Arcade, and the
// team directory that says which team owns the game's project.
func gameLaunchSamples() map[string]proto.Message {
	handle := "moose"
	count := int32(2)
	return map[string]proto.Message{
		"pylon/v1/create_game_launch_request.json": &pylonv1.CreateGameLaunchRequest{
			ProjectId: bundleProject, GameId: bundleGame, BundleDigest: webBundleDigest, SlotId: "slot_1",
		},
		"pylon/v1/create_game_launch_response.json": &pylonv1.CreateGameLaunchResponse{
			LaunchUrl:       "https://k7q2m9.games.example/#" + sampleTicket,
			GameDomain:      "games.example",
			TicketExpiresAt: timestamppb.New(firedAt.Add(time.Minute)),
		},
		"pylon/v1/redeem_game_ticket_request.json": &pylonv1.RedeemGameTicketRequest{Ticket: sampleTicket},
		"pylon/v1/redeem_game_ticket_response.json": &pylonv1.RedeemGameTicketResponse{
			EntryPoint: "index.html",
			Title:      "Antler Dash: Größe \"XL\"",
			Controls: []*pylonv1.GameControl{
				{Input: "Arrow keys", Action: "Move"},
				{Input: "Space", Action: "Jump"},
			},
		},
		"pylon/v1/game_launch_error_ticket_invalid.json": &pylonv1.GameLaunchError{
			Code: "ticket_invalid", Message: "This link no longer works. Start the game again from Arcade.",
		},
		"hive/v1/team_directory.json": &hivev1.TeamDirectory{
			Etag: "ep1-43-0011223344556677",
			Teams: []*hivev1.DirectoryTeam{
				{Id: "team_1", Slug: "moose", DisplayName: "Martian Moose", SharkfinHandle: &handle,
					Members: []*hivev1.DirectoryTeamMember{
						{Kind: "user", Principal: "sub-1", Username: "kaz"},
					},
					Projects: []*hivev1.DirectoryProject{
						{Id: bundleProject, Name: "Antler Dash"},
						{Id: "prj_demo", Name: "Demo"},
					}},
				{Id: "team_2", Slug: "no-projects", DisplayName: "No projects"},
			},
			TeamCount: &count,
		},
	}
}

func TestGameLaunchRoundTrip(t *testing.T) {
	// A player named in the body is dropped: the type has nowhere to keep it.
	var req pylonv1.CreateGameLaunchRequest
	decodeReencode(t, `{"projectId":"p","game_id":"g","bundle_digest":"d","slot_id":"s","player_id":"sub-2"}`, &req,
		`{"project_id":"p","game_id":"g","bundle_digest":"d","slot_id":"s"}`)

	resp := gameLaunchSamples()["pylon/v1/create_game_launch_response.json"].(*pylonv1.CreateGameLaunchResponse)
	u, err := url.Parse(resp.GetLaunchUrl())
	if err != nil {
		t.Fatal(err)
	}
	label, domain, _ := strings.Cut(u.Hostname(), ".")
	if u.Scheme != "https" || label == "" || domain != resp.GetGameDomain() {
		t.Errorf("launch URL %s isn't an https address under %s", u, resp.GetGameDomain())
	}
	if u.Fragment != sampleTicket || u.RawQuery != "" || strings.Contains(u.Path, sampleTicket) {
		t.Errorf("the ticket must be in the fragment only: %s", u)
	}

	var noControls pylonv1.RedeemGameTicketResponse
	decodeReencode(t, `{"entry_point":"index.html","title":"T","controls":[]}`, &noControls,
		`{"entry_point":"index.html","title":"T"}`)
}

func TestHiveTeamDirectoryProjects(t *testing.T) {
	var dir hivev1.TeamDirectory
	decodeReencode(t, `{"etag":"e","teams":[`+
		`{"id":"t1","slug":"a","display_name":"A","members":[],"projects":[{"id":"prj_1","name":"One"}]},`+
		`{"id":"t2","slug":"b","display_name":"B","members":[],"projects":[]}]}`, &dir,
		`{"etag":"e","teams":[`+
			`{"id":"t1","slug":"a","display_name":"A","projects":[{"id":"prj_1","name":"One"}]},`+
			`{"id":"t2","slug":"b","display_name":"B"}]}`)
	if n := (&hivev1.DirectoryTeam{}).ProtoReflect().Descriptor().Fields().ByName("projects").Number(); n != 6 {
		t.Errorf("DirectoryTeam.projects = %d, want 6", n)
	}
}
