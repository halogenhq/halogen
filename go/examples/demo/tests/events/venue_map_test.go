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

// The Rust edition's Forge keeps the file beside its sources, and this one loads it from its build.
func componentSchema(t *testing.T, name string) []byte {
	t.Helper()
	schema, err := os.ReadFile("../../../../../rust/examples/demo/resources/js/halogen/" + name + ".schema.json")
	if err != nil {
		t.Fatal(err)
	}

	return schema
}

func TestAnOrganiserPinsAVenueOnTheMapThatItsViewPageShows(t *testing.T) {
	client := tests.New(t)
	organiser := tests.As(t, client, models.RoleModerator)
	create := organiser.Get("/admin/forge/venues/create").AssertOK()
	picker := halogentest.ReadFormPage(t, create).Field("location")
	if picker["component"] != "MapPicker" || picker["custom"] != "field" || picker["label"] != "Location" {
		t.Errorf("the location's field is %v", picker)
	}
	halogentest.AssertCustomProps(t, "MapPicker", componentSchema(t, "map-picker"), create.Prop[any]("resource"))

	organiser.WithoutRedirects().PostJSON("/admin/forge/venues", venue("Hue Hall", "Huế", map[string]any{
		"location": map[string]float64{"lat": 16.4637, "lng": 107.5909},
	})).AssertFound()
	hall := venueNamed(t, client, "Hue Hall")
	if hall.Location == nil || hall.Location.V != (models.Location{Lat: 16.4637, Lng: 107.5909}) {
		t.Fatalf("the venue's pin is %v", hall.Location)
	}

	list := organiser.Get("/admin/forge/venues").AssertOK()
	halogentest.AssertCustomProps(t, "LocationColumn", componentSchema(t, "location"), list.Prop[any]("resource"))

	view := organiser.Get("/admin/forge/venues/"+itoa(hall.ID)).AssertOK().
		AssertProp("record.location", map[string]any{"lat": 16.4637, "lng": 107.5909})
	halogentest.AssertCustomProps(t, "LocationEntry", componentSchema(t, "location"), view.Prop[any]("resource"))

	organiser.WithHeader("Accept", "application/json").
		PatchJSON("/admin/forge/venues/"+itoa(hall.ID), venue("Hue Hall", "Huế", map[string]any{"location": "Huế"})).
		AssertUnprocessable().
		AssertInvalid("location")
}

func TestAVenuesPinNeedsBothCoordinates(t *testing.T) {
	client := tests.New(t)
	organiser := tests.As(t, client, models.RoleModerator).WithHeader("Accept", "application/json")
	loft := venueNamed(t, client, "The Forge Loft")
	points := map[string]struct {
		point   any
		invalid string
	}{
		"no longitude":     {map[string]any{"lat": 21.0245}, "location.lng"},
		"a null latitude":  {map[string]any{"lat": nil, "lng": 105.8532}, "location.lat"},
		"a word":           {map[string]any{"lat": "north", "lng": 105.8532}, "location.lat"},
		"a list of values": {[]float64{21.0245, 105.8532}, "location"},
	}
	for name, test := range points {
		t.Run(name, func(t *testing.T) {
			organiser.PatchJSON("/admin/forge/venues/"+itoa(loft.ID), venue(loft.Name, loft.City, map[string]any{"location": test.point})).
				AssertUnprocessable().
				AssertInvalid(test.invalid)
		})
	}
	if pin := venueNamed(t, client, loft.Name).Location; pin == nil || pin.V != loft.Location.V {
		t.Errorf("the venue's pin is %v", pin)
	}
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
	if next.Venue != nil && (shown.Venue == nil || *shown.Venue != next.Venue.Name || shown.Location == nil || *shown.Location != next.Venue.Location.V) {
		t.Errorf("the next meetup is at %v, %v", shown.Venue, shown.Location)
	}
	// The moderator keeps the panel's zone, Hanoi's.
	hanoi, err := i18n.LoadZone("Asia/Ho_Chi_Minh")
	if err != nil {
		t.Fatal(err)
	}
	month := next.StartsAt.In(hanoi).Format("2006-01")
	if shown.CalendarURL == nil || !strings.HasSuffix(*shown.CalendarURL, "/admin/forge/calendar?month="+month) {
		t.Errorf("the next meetup leads to %v", shown.CalendarURL)
	}
}
