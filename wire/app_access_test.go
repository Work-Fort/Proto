package wire_test

import (
	"net/url"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
)

// appAccessSamples are the bodies for opening an app through a Pylon route
// with access mode ticket: by route, or by project and app.
func appAccessSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"pylon/v1/create_app_launch_request_route.json": &pylonv1.CreateAppLaunchRequest{RouteId: "rte_7f3a"},
		"pylon/v1/create_app_launch_request_app.json": &pylonv1.CreateAppLaunchRequest{
			ProjectId: bundleProject, AppId: bundleApp, Digest: webBundleDigest,
		},
		"pylon/v1/create_app_launch_response.json": &pylonv1.CreateAppLaunchResponse{
			LaunchUrl:       "https://k7q2m9.apps.example/#" + sampleTicket,
			AppDomain:       "apps.example",
			TicketExpiresAt: timestamppb.New(firedAt.Add(time.Minute)),
		},
		"pylon/v1/redeem_app_ticket_request.json": &pylonv1.RedeemAppTicketRequest{Ticket: sampleTicket},
		"pylon/v1/redeem_app_ticket_response.json": &pylonv1.RedeemAppTicketResponse{
			EntryPoint: "index.html",
			Title:      "Antler Dash: Größe \"XL\"",
			Controls: []*pylonv1.AppControl{
				{Input: "Arrow keys", Action: "Move"},
				{Input: "Space", Action: "Jump"},
			},
		},
		"pylon/v1/redeem_app_ticket_response_service.json": &pylonv1.RedeemAppTicketResponse{Title: "Team wiki"},
		"pylon/v1/app_access_error_ticket_invalid.json": &pylonv1.AppAccessError{
			Code: "ticket_invalid", Message: "This link no longer works. Open the app again.",
		},
		"pylon/v1/app_access_error_people_only.json": &pylonv1.AppAccessError{
			Code: "people_only", Message: "Only a signed-in person can open an app.",
		},
	}
}

func TestAppAccessRoundTrip(t *testing.T) {
	// A user named in the body is dropped: the type has nowhere to keep it.
	var req pylonv1.CreateAppLaunchRequest
	decodeReencode(t, `{"routeId":"r","user_id":"sub-2"}`, &req, `{"route_id":"r"}`)

	resp := appAccessSamples()["pylon/v1/create_app_launch_response.json"].(*pylonv1.CreateAppLaunchResponse)
	u, err := url.Parse(resp.GetLaunchUrl())
	if err != nil {
		t.Fatal(err)
	}
	label, domain, _ := strings.Cut(u.Hostname(), ".")
	if u.Scheme != "https" || label == "" || domain != resp.GetAppDomain() {
		t.Errorf("launch URL %s isn't an https address under %s", u, resp.GetAppDomain())
	}
	if u.Fragment != sampleTicket || u.RawQuery != "" || strings.Contains(u.Path, sampleTicket) {
		t.Errorf("the ticket must be in the fragment only: %s", u)
	}

	var noControls pylonv1.RedeemAppTicketResponse
	decodeReencode(t, `{"entry_point":"index.html","title":"T","controls":[]}`, &noControls,
		`{"entry_point":"index.html","title":"T"}`)
}
