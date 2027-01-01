package events

import (
	"os"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"

	"demo/admin/widgets"
	"demo/models"
	"demo/tests"
)

// The Rust Forge keeps the file beside its sources, and this one loads it from its build.
func componentSchema(t *testing.T, name string) []byte {
	t.Helper()

	return read(t, "../../../../../examples/forge/schemas/"+name+".schema.json")
}

func mapSchema(t *testing.T, name string) []byte {
	t.Helper()

	return read(t, "../../../../../plugins/maps/ui/resources/js/halogen/"+name+".schema.json")
}

func read(t *testing.T, path string) []byte {
	t.Helper()
	schema, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}

	return schema
}

func TestAnOrganiserPinsAVenueOnTheMapThatItsViewPageShows(t *testing.T) {
	client := tests.New(t)
	organiser := tests.As(t, client, models.RoleModerator)
	create := organiser.Get("/admin/forge/venues/create").AssertOK()
	halogentest.AssertCustomProps(t, "MapsPicker", mapSchema(t, "maps-picker"), create.Prop[any]("resource"))

	organiser.WithoutRedirects().PostJSON("/admin/forge/venues", venue("Hue Hall", "Huế", map[string]any{
		"latitude": 16.4637, "longitude": 107.5909,
	})).AssertFound()
	hall := venueNamed(t, client, "Hue Hall")
	if hall.Latitude == nil || *hall.Latitude != 16.4637 || hall.Longitude == nil || *hall.Longitude != 107.5909 {
		t.Fatalf("the venue's pin is %v, %v", hall.Latitude, hall.Longitude)
	}

	view := organiser.Get("/admin/forge/venues/"+itoa(hall.ID)).AssertOK().
		AssertProp("record.place", map[string]any{"lat": 16.4637, "lng": 107.5909})
	halogentest.AssertCustomProps(t, "MapsEntry", mapSchema(t, "maps-entry"), view.Prop[any]("resource"))

	organiser.WithHeader("Accept", "application/json").
		WithHeader("If-Match", "*").PatchJSON("/admin/forge/venues/"+itoa(hall.ID), venue("Hue Hall", "Huế", map[string]any{"latitude": 16.4637, "longitude": nil})).
		AssertUnprocessable().
		AssertInvalid("longitude")
}

func TestTheDashboardLeadsToTheNextMeetupOnItsVenuesMap(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	next, err := model.Query[models.Meetup]().WhereGe("starts_at", date.Now(ctx).UTC()).OrderBy("starts_at").With("venue").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	page := tests.As(t, client, models.RoleModerator).Get("/admin/forge").AssertOK()
	shown := halogentest.CustomWidgetData[widgets.NextMeetup, widgets.NextMeetupData](t, page, componentSchema(t, "next-meetup"))
	if shown.Title == nil || *shown.Title != next.Title || shown.StartsAt == nil || *shown.StartsAt != next.StartsAt.Format(time.RFC3339) {
		t.Errorf("the dashboard shows %+v as the next meetup, not %s", shown, next.Title)
	}
	if next.Venue != nil && (shown.Venue == nil || *shown.Venue != next.Venue.Name || shown.Location == nil || *shown.Location != (widgets.Place{Lat: *next.Venue.Latitude, Lng: *next.Venue.Longitude})) {
		t.Errorf("the next meetup is at %v, %v", shown.Venue, shown.Location)
	}
	// The moderator keeps the panel's zone, Hanoi's.
	hanoi, err := i18n.LoadZone("Asia/Ho_Chi_Minh")
	if err != nil {
		t.Fatal(err)
	}
	day := next.StartsAt.In(hanoi).Format("2006-01-02")
	if shown.CalendarURL == nil || !strings.HasSuffix(*shown.CalendarURL, "/admin/forge/meetups?layout=calendar&date="+day) {
		t.Errorf("the next meetup leads to %v", shown.CalendarURL)
	}
}
