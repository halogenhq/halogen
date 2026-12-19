package events

import (
	"net/http"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// address is a venue in Hanoi, as the form holds it.
func address() map[string]any {
	return map[string]any{"address": "12 Hang Bai, Hoan Kiem", "city": "Hanoi", "country_code": "VN"}
}

func TestLocateOnMapPinsTheAddressThatOpenStreetMapFinds(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	// The postcode and the city read as one control on the envelope.
	moderator.Get("/admin/forge/venues/create").AssertOK().
		AssertProp("resource.form.components.2.children.1.component", "FusedGroup").
		AssertProp("resource.form.components.2.children.3.component", "Actions").
		AssertProp("resource.form.components.2.children.3.actions.0.name", "locate-on-map").
		AssertProp("formActions.locate-on-map", map[string]any{})

	geocoder := httpclienttest.New(client).Respond("nominatim.openstreetmap.org/*", httpclienttest.JSON([]map[string]string{
		{"lat": "21.0245", "lon": "105.8532", "display_name": "12 Hàng Bài, Hoàn Kiếm, Hà Nội"},
	}))
	halogentest.ResourceAt("/admin/forge/venues").FormAction("locate-on-map", address()).Send(t, moderator).
		AssertSet("location", map[string]any{"lat": 21.0245, "lng": 105.8532})
	geocoder.AssertSent(func(req *httpclienttest.Request) bool {
		return req.Method == http.MethodGet &&
			strings.HasPrefix(req.URL, admin.Nominatim) &&
			strings.Contains(req.URL, "street=12+Hang+Bai%2C+Hoan+Kiem") &&
			strings.Contains(req.URL, "city=Hanoi") &&
			strings.Contains(req.URL, "countrycodes=vn") &&
			strings.Contains(req.URL, "format=jsonv2") &&
			strings.Contains(req.URL, "limit=1") &&
			strings.HasPrefix(req.Header.Get("User-Agent"), "The Forge (")
	})
}

func TestLocateOnMapLeavesThePinWhenOpenStreetMapFindsNothing(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	pinned := room(t, client, "The pinned loft", 40)
	if err := model.Update(client.Context(), &pinned, db.Values{"location": db.NewJSON(models.Location{Lat: 21.0, Lng: 105.8})}); err != nil {
		t.Fatal(err)
	}
	venues := halogentest.ResourceAt("/admin/forge/venues")

	geocoder := httpclienttest.New(client).Respond("nominatim.openstreetmap.org/*", httpclienttest.JSON([]any{}))
	venues.FormAction("locate-on-map", address()).Record(pinned.ID).Send(t, moderator).
		AssertNotSet("location").
		AssertNotification(schema.StatusWarning, "OpenStreetMap không biết địa chỉ này. Hãy tự đặt ghim trên bản đồ.")

	// No street, so nothing to search for.
	venues.FormAction("locate-on-map", map[string]any{"city": "Hanoi"}).Send(t, moderator).Response.AssertUnprocessable()
	geocoder.AssertSentCount(1)

	venues.FormAction("locate-on-map", address()).Send(t, tests.As(t, client, models.RoleViewer)).Response.AssertForbidden()
	geocoder.AssertSentCount(1)
}

// workshop is Schedule a meetup's input of a workshop called title.
func workshop(title, startsAt, endsAt string) map[string]any {
	return map[string]any{"title": title, "kind": "workshop", "starts_at": startsAt, "ends_at": endsAt}
}

func TestScheduleAMeetupPlansANightAtTheVenueInTwoSteps(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.As(t, client, models.RoleModerator)
	rooftop := room(t, client, "The rooftop", 60)
	at := "/admin/forge/venues/" + itoa(rooftop.ID)

	page := moderator.Get(at).AssertOK().
		AssertProp("headerActions.0.name", "schedule-meetup").
		AssertProp("headerActions.0.schema.0.component", "Wizard").
		AssertProp("headerActions.0.schema.0.children.0.label", "Sự kiện").
		AssertProp("headerActions.0.schema.0.children.0.key", "event").
		AssertProp("headerActions.0.schema.0.children.1.label", "Thời gian").
		AssertProp("headerActions.0.schema.0.children.1.key", "time")
	halogentest.AssertHeaderActionVisible(t, page, "edit")

	// The night ends after it starts.
	refused := halogentest.CallAction(moderator, at, "schedule-meetup", workshop("Async Go workshop", "2027-03-04T12:00:00Z", "2027-03-04T11:00:00Z"))
	if got := errorNames(t, refused); !slices.Equal(got, []string{"ends_at"}) {
		t.Errorf("a night that ends before it starts fails %v", got)
	}
	if count, err := model.Query[models.Meetup]().WhereEq("title", "Async Go workshop").Count(ctx); err != nil || count != 0 {
		t.Fatalf("a refused run booked %d meetups: %v", count, err)
	}

	scheduled := halogentest.CallAction(moderator.WithoutRedirects(), at, "schedule-meetup", workshop("Async Go workshop", "2027-03-04T11:00:00Z", "2027-03-04T13:00:00Z"))
	meetup := saved(t, ctx, "Async Go workshop")
	scheduled.AssertRedirect(meetupURL(meetup) + "/edit")
	if meetup.VenueID == nil || *meetup.VenueID != rooftop.ID || meetup.Kind != models.MeetupKindWorkshop || meetup.Capacity == nil || *meetup.Capacity != 60 {
		t.Errorf("the meetup is a %s at %v for %v", meetup.Kind, meetup.VenueID, meetup.Capacity)
	}
	if want := time.Date(2027, 3, 4, 11, 0, 0, 0, time.UTC); !meetup.StartsAt.Equal(want) {
		t.Errorf("the meetup starts at %s", meetup.StartsAt)
	}
	halogentest.AssertNotified(t, moderator.Get(meetupURL(meetup)+"/edit").AssertOK(), schema.StatusSuccess, "Đã lên lịch buổi gặp mặt.")
}

func TestTheCommunityTeamCancelsAMeetupFromItsVenueInASlideOver(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.As(t, client, models.RoleModerator)
	loft := room(t, client, "The flooded loft", 40)
	coming := models.Meetup{Title: "Rust night", VenueID: &loft.ID, StartsAt: time.Now().Add(7 * 24 * time.Hour)}
	held := models.Meetup{Title: "Last month's", VenueID: &loft.ID, StartsAt: time.Now().Add(-7 * 24 * time.Hour)}
	for _, meetup := range []*models.Meetup{&coming, &held} {
		if err := model.Create(ctx, meetup); err != nil {
			t.Fatal(err)
		}
	}
	meetups := halogentest.NewRelationManager("/admin/forge/venues/"+itoa(loft.ID), "meetups")

	// The row's Cancel meetup opens a slide-over, on the meetups that
	// haven't started.
	table := halogentest.ReadRelationManager(t, meetups.Page(moderator).AssertOK(), "meetups").
		AssertRecordActionVisible(coming.ID, "cancel-meetup").
		AssertRecordActionHidden(held.ID, "cancel-meetup")
	if actions := table.Table.Resource.Table.RecordActions; len(actions) < 2 || actions[1].Action == nil ||
		actions[1].Action.Name != "cancel-meetup" || actions[1].Action.Label != "Hủy buổi gặp mặt" ||
		actions[1].Action.SlideOver == nil || !*actions[1].Action.SlideOver {
		t.Errorf("the rows' actions are %+v", actions)
	}

	reason := map[string]any{"reason": "The loft floods."}
	meetups.CallAction(moderator, coming.ID, "cancel-meetup", map[string]any{"reason": ""}).AssertUnprocessable()
	// Only the community team organises meetups, and it doesn't cancel one
	// that has happened.
	meetups.CallAction(tests.As(t, client, models.RoleAuthor), coming.ID, "cancel-meetup", reason).AssertForbidden()
	meetups.CallAction(moderator, held.ID, "cancel-meetup", reason).AssertForbidden()
	if past := client.Find[models.Meetup](held.ID); past.CancelledAt != nil {
		t.Errorf("the meetup that has happened was cancelled at %s", past.CancelledAt)
	}

	meetups.CallAction(moderator.WithoutRedirects(), coming.ID, "cancel-meetup", reason).AssertFound()
	halogentest.AssertNotified(t, meetups.Page(moderator).AssertOK(), schema.StatusSuccess, "Đã hủy buổi gặp mặt.")
	cancelled := client.Find[models.Meetup](coming.ID)
	if cancelled.CancelledAt == nil || cancelled.CancellationReason == nil || *cancelled.CancellationReason != "The loft floods." {
		t.Errorf("the meetup is cancelled at %v for %v", cancelled.CancelledAt, cancelled.CancellationReason)
	}
}
