package events

import (
	"strconv"
	"testing"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestAVenuesPageComesWithItsMeetupsAndBooksAnotherThere(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	loft := room(t, client, "The Forge Loft", 40)
	held := models.Meetup{Title: "Rust night", VenueID: &loft.ID, StartsAt: time.Now().Add(7 * 24 * time.Hour)}
	if err := model.Create(ctx, &held); err != nil {
		t.Fatal(err)
	}
	moderator := tests.As(t, client, models.RoleModerator)
	venue := "/admin/forge/venues/" + strconv.FormatInt(loft.ID, 10)
	meetups := halogentest.NewRelationManager(venue, "meetups")

	// The edit page sends the manager's table with the page, with no tab
	// to ask for it.
	edit := moderator.Get(venue + "/edit").AssertOK()
	halogentest.ReadRelationManager(t, edit, "meetups").AssertCanSeeTableRecords(held.ID).AssertHeaderActionVisible("create")

	// A meetup booked from the venue's edit page takes place there.
	meetups.Store(moderator.WithoutRedirects(), map[string]any{"title": "Postgres night", "kind": "talk", "starts_at": time.Now().Add(14 * 24 * time.Hour).UTC().Format(time.RFC3339)}).AssertFound()
	booked, err := model.Query[models.Meetup]().WhereEq("title", "Postgres night").First(ctx)
	if err != nil || booked.VenueID == nil || *booked.VenueID != loft.ID {
		t.Errorf("the meetup is booked at %v: %v", booked.VenueID, err)
	}
}

func TestAVenuesPageCountsItsMeetupsAndDrawsThemPerMonth(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	loft := room(t, client, "The busy loft", 40)
	for _, title := range []string{"Rust night", "Go night"} {
		if err := model.Create(ctx, &models.Meetup{Title: title, VenueID: &loft.ID, StartsAt: time.Now()}); err != nil {
			t.Fatal(err)
		}
	}
	moderator := tests.As(t, client, models.RoleModerator)
	moderator.Get("/admin/forge/venues/"+strconv.FormatInt(loft.ID, 10)).AssertOK().AssertProp("record.meetups_count", float64(2)).
		AssertProp("record.meetups_trend_starts_at", []any{0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 2.})
}
