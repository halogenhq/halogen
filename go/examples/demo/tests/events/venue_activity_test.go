package events

import (
	"net/url"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin/widgets"
	"demo/models"
	"demo/tests"
)

func hall(t *testing.T, client *laraveltest.Client, name string) models.Venue {
	t.Helper()
	place := models.Venue{Name: name, Address: "1 Trang Tien", City: "Hanoi", CountryCode: "VN", Capacity: 80}
	if err := model.Create(client.Context(), &place); err != nil {
		t.Fatal(err)
	}

	return place
}

func hosts(t *testing.T, client *laraveltest.Client, venue models.Venue, startsAt time.Time, reserved int32) {
	t.Helper()
	meetup := models.Meetup{
		Title: "At " + venue.Name, VenueID: &venue.ID, StartsAt: startsAt, Capacity: new(int32(80)), ReservedSeats: reserved,
		Hashtags: db.NewJSON([]string{}), Languages: db.NewJSON([]string{}), Audiences: db.NewJSON([]models.Audience{}),
		Slides: db.NewJSON([]string{}), Speakers: db.NewJSON([]models.Speaker{}),
	}
	if err := model.Create(client.Context(), &meetup); err != nil {
		t.Fatal(err)
	}
}

func TestTheFooterWidgetCountsTheMeetupsHeldAndTheSeatsReserved(t *testing.T) {
	client := tests.New(t)
	now := date.Now(client.Context()).UTC()
	viewer := tests.As(t, client, models.RoleViewer)
	loft, elsewhere := hall(t, client, "Han River Loft"), hall(t, client, "Han River Studio")
	hosts(t, client, loft, now.AddDate(0, 0, -7), 10)
	hosts(t, client, loft, now.AddDate(0, 0, -7), 5)
	hosts(t, client, loft, now.AddDate(0, 0, 7), 20)
	hosts(t, client, elsewhere, now.AddDate(0, 0, -7), 8)

	show := viewer.Get("/admin/forge/venues/"+itoa(loft.ID)).AssertOK().
		AssertProp("footerWidgets.0.name", "venue-activity").
		AssertPropMissing("widget:venue-activity")
	// The venue's activity is about the venue, under its View page alone.
	viewer.Get("/admin/forge/venues").AssertOK().AssertProp("footerWidgets", []any{})
	tests.As(t, client, models.RoleModerator).Get("/admin/forge/venues/"+itoa(loft.ID)+"/edit").AssertOK().AssertProp("footerWidgets", []any{})
	stats := halogentest.StatsOverviewData[widgets.VenueActivity](t, show).Stats
	if len(stats) != 2 || stats[0].Label != "Meetups held" || string(stats[0].Value) != "2" || stats[1].Label != "Seats reserved" || string(stats[1].Value) != "15" {
		t.Errorf("the venue's activity is %+v", stats)
	}
	if bar := stats[1].Progress; bar == nil || string(bar.MaxValue) != "160" {
		t.Errorf("the seats reserved fill %+v, not the 160 seats of the meetups held", bar)
	}
	last := stats[0].DescriptionValues["last"]
	if stats[0].Description == nil || *stats[0].Description != "The last one :last" || last.Format != (schema.ValueFormat{Type: schema.ValueFormatTypeMoment, Format: schema.DateFormatSince}) {
		t.Errorf("the meetups held say %v, with %+v", stats[0].Description, last)
	}
}

func TestAVenueThatHasHeldNoMeetupOffersToPlanOne(t *testing.T) {
	client := tests.New(t)
	studio := hall(t, client, "Han River Studio")
	hosts(t, client, studio, date.Now(client.Context()).UTC().AddDate(0, 0, 7), 8)
	show := "/admin/forge/venues/" + itoa(studio.ID)

	empty := halogentest.StatsOverviewData[widgets.VenueActivity](t, tests.As(t, client, models.RoleModerator).Get(show).AssertOK())
	if len(empty.Stats) != 0 || empty.EmptyState == nil {
		t.Fatalf("the venue's activity is %+v", empty)
	}
	state := *empty.EmptyState
	if state.Heading != "Chưa có buổi gặp mặt nào" || state.Icon != schema.IconCalendarDays || state.Action == nil || state.Action.Label != "Lên kế hoạch buổi gặp mặt" {
		t.Fatalf("the empty state is %+v", state)
	}
	if create, err := url.Parse(state.Action.URL); err != nil || !create.IsAbs() || create.Path != "/admin/forge/meetups/create" {
		t.Errorf("the empty state plans a meetup at %s", state.Action.URL)
	}
	// Only the community team plans meetups.
	viewer := tests.As(t, client, models.RoleViewer)
	if state := halogentest.StatsOverviewData[widgets.VenueActivity](t, viewer.Get(show).AssertOK()).EmptyState; state == nil || state.Action != nil {
		t.Errorf("the viewer's empty state is %+v", state)
	}
}
