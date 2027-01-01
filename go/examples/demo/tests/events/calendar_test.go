package events

import (
	"context"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The tests run in 2030, a year that the seed's meetups, dated from the day
// the seed runs, never reach. The days that the meetups' calendar reads are
// the HTTP case lists/calendar's.

func TestRegistrationClosesAsLongBeforeAMeetupThatMoves(t *testing.T) {
	client := tests.New(t)
	client.TravelTo(time.Date(2030, time.March, 2, 12, 0, 0, 0, time.UTC))
	startsAt := time.Date(2030, time.March, 4, 11, 0, 0, 0, time.UTC)
	endsAt, closesAt := startsAt.Add(2*time.Hour), startsAt.Add(-6*time.Hour)
	meetup := models.Meetup{Title: "Go Hanoi", StartsAt: startsAt, EndsAt: &endsAt, RegistrationClosesAt: &closesAt}
	if err := model.Create(client.Context(), &meetup); err != nil {
		t.Fatal(err)
	}

	tests.As(t, client, models.RoleModerator).WithoutRedirects().
		WithHeader("If-Match", "*").PatchJSON("/admin/forge/meetups/"+itoa(meetup.ID)+"/columns/starts_at", map[string]string{"value": "2030-03-12T11:00:00Z", "end": "2030-03-12T13:00:00Z"}).
		AssertFound()
	moved := client.Find[models.Meetup](meetup.ID)
	days := 8 * 24 * time.Hour
	if !moved.StartsAt.Equal(startsAt.Add(days)) || !moved.EndsAt.Equal(endsAt.Add(days)) || !moved.RegistrationClosesAt.Equal(closesAt.Add(days)) {
		t.Errorf("the meetup runs from %s to %s, closing at %s", moved.StartsAt, moved.EndsAt, moved.RegistrationClosesAt)
	}
}

func TestTheMeetupsOfTheWeekCountInTheBadgeOfEachPanel(t *testing.T) {
	client := tests.New(t)
	now := time.Date(2030, time.March, 10, 12, 0, 0, 0, time.UTC)
	client.TravelTo(now)
	for _, at := range []time.Time{now, now.Add(48 * time.Hour), now.AddDate(0, 0, 30)} {
		if err := model.Create(client.Context(), &models.Meetup{Title: "Go Hanoi", StartsAt: at}); err != nil {
			t.Fatal(err)
		}
	}

	tests.As(t, client, models.RoleAuthor).Get("/admin/forge").AssertOK().
		ReloadOnly("navigationBadges").
		AssertProp("navigationBadges./admin/forge/meetups", map[string]any{"label": "2", "tooltip": "Meetups this week"})
	tests.As(t, client, models.RoleContributor).Get("/write/forge/drafts").AssertOK().
		ReloadOnly("navigationBadges").
		AssertProp("navigationBadges./write/forge/meetups", map[string]any{"label": "2", "tooltip": "Buổi gặp mặt tuần này"})
}

type meetupAgenda struct{}

func (meetupAgenda) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.CalendarWidget[models.Meetup], error) {
	return widgets.NewCalendarWidget[models.Meetup]().View(schema.CalendarViewDay), nil
}

func TestACalendarWidgetReadsTheDayThatThePageAsksFor(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		meetups := panels.NewResource[models.Meetup]().
			Policy(Policy[models.Meetup]{ViewAny: policies.ViewAnyMeetups, Create: policies.CreateMeetup, Update: policies.UpdateMeetup, Delete: policies.DeleteMeetup}).
			WithoutCreatePage().
			Table(func(m *models.Meetup) *table.Table {
				return table.New(table.NewTextColumn(&m.Title)).Calendar(table.NewCalendar(&m.StartsAt).WithoutMoves())
			})
		options.Packages = append(options.Packages, halogen.NewPanel("agendas", policies.ViewPanel).Renderer(react.New()).
			Resources(meetups).
			Dashboards(panels.NewDashboard[struct{}]("").Widgets(widgets.New(meetupAgenda{}))))
	}))
	for title, day := range map[string]int{"Go Hanoi": 10, "Go Saigon": 11} {
		if err := model.Create(client.Context(), &models.Meetup{Title: title, StartsAt: time.Date(2030, time.March, day, 12, 0, 0, 0, time.UTC)}); err != nil {
			t.Fatal(err)
		}
	}

	page := tests.As(t, client, models.RoleModerator).Get("/agendas?meetup-agenda[date]=2030-03-10").AssertOK()
	agenda := halogentest.TableWidgetData[meetupAgenda](t, page)
	if len(agenda.Records.Paginator.Data) != 1 || string(agenda.Records.Paginator.Data[0]["title"]) != `"Go Hanoi"` {
		t.Errorf("the day shows %v", agenda.Records.Paginator.Data)
	}
}
