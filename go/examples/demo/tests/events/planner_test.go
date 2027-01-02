package events

import (
	"context"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The magazine plans its meetups by the month, which the HTTP case
// lists/planner covers. The day, its hours and its shade are this fixture's.

type rota struct{}

func (rota) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.PlannerWidget[models.Meetup], error) {
	return widgets.NewPlannerWidget[models.Meetup]().View(schema.PlannerViewMonth), nil
}

// The first venue is cleaned for the first two hours that the planner shows.
func cleaning(_ context.Context, venues []int64, from, _ time.Time) ([]table.Unavailable[int64, time.Time], error) {
	return []table.Unavailable[int64, time.Time]{{Row: venues[0], Start: from, End: from.Add(2 * time.Hour)}}, nil
}

func withBookings(_ testing.TB, options *laravel.Options) {
	bookings := panels.NewResource[models.Meetup]().
		Slug("bookings").
		Policy(Policy[models.Meetup]{ViewAny: policies.ViewAnyMeetups, Create: policies.CreateMeetup, Update: policies.UpdateMeetup, Delete: policies.DeleteMeetup}).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewDateTimePicker(&m.StartsAt).Required(), form.NewDateTimePicker(&m.EndsAt), form.NewSelect(&m.VenueID).Relationship(&m.Venue, &m.Venue.Name))
		}).
		Table(func(m *models.Meetup) *table.Table {
			return table.New(table.NewTextColumn(&m.Title)).
				Board(table.NewBoard(&m.VenueID).Relationship(&m.Venue, &m.Venue.Name).
					CanMoveFunc(func(_ context.Context, user *models.User, _ *models.Meetup, _, to *int64) error {
						if to == nil && user.Role != models.RoleAdmin {
							return auth.Deny("Only an admin takes a booking off its venue.")
						}
						return nil
					})).
				Planner(table.NewPlanner(&m.StartsAt).End(&m.EndsAt).Relationship(&m.Venue, &m.Venue.Name).
					OptionsLimit(2).Hours("08:00", "18:00").UnavailableFunc(cleaning))
		})
	rooms := panels.NewResource[models.Venue]().
		Slug("rooms").
		Policy(Policy[models.Venue]{ViewAny: policies.ViewAnyVenues, View: policies.ViewVenue, Create: policies.CreateVenue, Update: policies.UpdateVenue, Delete: policies.DeleteVenue}).
		Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) })
	options.Packages = append(options.Packages, halogen.NewPanel("desk", policies.ViewPanel).Renderer(react.New()).
		Timezone("UTC").
		Resources(bookings, rooms).
		Dashboards(panels.NewDashboard[struct{}]("").Widgets(widgets.New(rota{}))))
}

func bookedVenues(t *testing.T, ctx context.Context) [3]models.Venue {
	t.Helper()
	venues := [3]models.Venue{{Name: "Attic"}, {Name: "Barn"}, {Name: "Cellar"}}
	for i := range venues {
		venues[i].Address, venues[i].City, venues[i].CountryCode, venues[i].Capacity = "1 Tran Phu", "Hanoi", "VN", 40
		if err := model.Create(ctx, &venues[i]); err != nil {
			t.Fatal(err)
		}
	}

	return venues
}

func bookMeetup(t *testing.T, ctx context.Context, title string, venue *int64, startsAt time.Time) models.Meetup {
	t.Helper()
	endsAt := startsAt.Add(2 * time.Hour)
	meetup := models.Meetup{Title: title, VenueID: venue, StartsAt: startsAt, EndsAt: &endsAt}
	if err := model.Create(ctx, &meetup); err != nil {
		t.Fatal(err)
	}

	return meetup
}

func TestADayShowsTheRecordsOfItsRowsAndWhenARowIsntFree(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withBookings))
	ctx := client.Context()
	venues := bookedVenues(t, ctx)
	attic, barn, cellar := venues[0].ID, venues[1].ID, venues[2].ID
	morning := time.Date(2027, time.January, 4, 9, 0, 0, 0, time.UTC)
	bookMeetup(t, ctx, "In the attic", &attic, morning)
	bookMeetup(t, ctx, "Nowhere yet", nil, morning.Add(time.Hour))
	bookMeetup(t, ctx, "Past the rows", &cellar, morning.Add(2*time.Hour))
	bookMeetup(t, ctx, "The next day", &barn, morning.AddDate(0, 0, 1))

	tests.As(t, client, models.RoleModerator).Get("/desk/bookings?layout=planner&date=2027-01-04").AssertOK().
		AssertProp("resource.table.planner.hours", map[string]any{"from": "08:00", "until": "18:00"}).
		AssertProp("query.planner", "day").
		AssertProp("plannerRows", []any{
			map[string]any{"value": nil},
			map[string]any{"value": itoa(attic), "label": "Attic", "unavailable": []any{map[string]any{"start": "2027-01-04T00:00:00Z", "end": "2027-01-04T02:00:00Z"}}},
			map[string]any{"value": itoa(barn), "label": "Barn"},
		}).
		AssertPropCount("records.data", 2)
}

func TestAMoveWritesTheStartTheEndAndTheRowAtOnce(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withBookings))
	ctx := client.Context()
	venues := bookedVenues(t, ctx)
	barn := venues[1].ID
	booked := bookMeetup(t, ctx, "In the attic", &venues[0].ID, time.Date(2027, time.January, 4, 9, 0, 0, 0, time.UTC))
	moderator := tests.As(t, client, models.RoleModerator).WithoutRedirects().WithHeader("If-Match", "*")
	start := "/desk/bookings/" + itoa(booked.ID) + "/columns/starts_at"

	moderator.PatchJSON(start, map[string]any{"value": "2027-01-04T13:00:00Z", "end": "2027-01-04T15:00:00Z", "row": barn}).AssertFound()
	moved := client.Find[models.Meetup](booked.ID)
	startsAt := time.Date(2027, time.January, 4, 13, 0, 0, 0, time.UTC)
	if moved.VenueID == nil || *moved.VenueID != barn || !moved.StartsAt.Equal(startsAt) || !moved.EndsAt.Equal(startsAt.Add(2*time.Hour)) {
		t.Errorf("the meetup runs from %s to %s in the venue %v", moved.StartsAt, moved.EndsAt, moved.VenueID)
	}

	// A venue that the select doesn't offer, and the board's rule for the venue that the row writes too.
	moderator.PatchJSON(start, map[string]any{"value": "2027-01-04T14:00:00Z", "row": 999}).AssertUnprocessable()
	moderator.PatchJSON(start, map[string]any{"value": "2027-01-04T14:00:00Z", "row": nil}).AssertForbidden()
	if kept := client.Find[models.Meetup](booked.ID); kept.VenueID == nil || *kept.VenueID != barn || !kept.StartsAt.Equal(startsAt) {
		t.Errorf("a refused move writes %s in the venue %v", kept.StartsAt, kept.VenueID)
	}
}

func TestAPlannerWidgetReadsTheMonthThatThePageAsksFor(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withBookings))
	ctx := client.Context()
	venues := bookedVenues(t, ctx)
	bookMeetup(t, ctx, "In January", &venues[0].ID, time.Date(2027, time.January, 31, 9, 0, 0, 0, time.UTC))
	bookMeetup(t, ctx, "In February", &venues[0].ID, time.Date(2027, time.February, 1, 9, 0, 0, 0, time.UTC))

	page := tests.As(t, client, models.RoleModerator).Get("/desk?rota[date]=2027-01-04").AssertOK()
	shown := halogentest.TableWidgetData[rota](t, page)
	if shown.Query.Planner != schema.PlannerViewMonth || len(shown.PlannerRows) != 3 {
		t.Errorf("the %s shows the rows %v", shown.Query.Planner, shown.PlannerRows)
	}
	if data := shown.Records.Paginator.Data; len(data) != 1 || string(data[0]["title"]) != `"In January"` {
		t.Errorf("the month shows %v", data)
	}
}
