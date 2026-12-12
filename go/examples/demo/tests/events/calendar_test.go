package events

import (
	"net/url"
	"slices"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// The Calendar's tests run in 2030, a year that the seed's posts and
// meetups, dated from the day the seed runs, never reach.

// calendarAt returns a client of The Forge whose clock stands at now, and
// a browser of each persona.
func calendarAt(t *testing.T, now time.Time) (*laraveltest.Client, func(persona string) *webtest.Client) {
	t.Helper()
	client := tests.New(t)
	client.TravelTo(now)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	return client, func(persona string) *webtest.Client { return actAs(client.Client.NewBrowser(), persona) }
}

// written creates post at The Forge.
func written(t *testing.T, client *laraveltest.Client, post models.Post) models.Post {
	t.Helper()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	post.PublicationID = forge.ID
	if err := model.Create(client.Context(), &post); err != nil {
		t.Fatal(err)
	}

	return post
}

// published creates a post of writer's at The Forge, published at at
// unless it's withdrawn, when it keeps its publication time but is no
// longer out.
func published(t *testing.T, client *laraveltest.Client, writer *models.User, title string, at time.Time, withdrawn bool) models.Post {
	t.Helper()

	return written(t, client, models.Post{UserID: writer.ID, Title: title, Stage: models.StageReady, Published: !withdrawn, PublishedAt: &at})
}

// held creates a meetup titled title that starts at at.
func held(t *testing.T, client *laraveltest.Client, title string, at time.Time) models.Meetup {
	t.Helper()
	meetup := models.Meetup{Title: title, StartsAt: at}
	if err := model.Create(client.Context(), &meetup); err != nil {
		t.Fatal(err)
	}

	return meetup
}

// pathOf returns the path of the absolute URL location.
func pathOf(t *testing.T, location string) string {
	t.Helper()
	parsed, err := url.Parse(location)
	if err != nil || !parsed.IsAbs() {
		t.Fatalf("%q isn't an absolute URL", location)
	}

	return parsed.Path
}

// days returns the days of the calendar's month grid, week by week.
func days(page *webtest.Response) []admin.CalendarDay {
	return slices.Concat(page.Prop[[][]admin.CalendarDay]("props.weeks")...)
}

// events returns the calendar's events, day by day.
func events(page *webtest.Response) []admin.CalendarEvent {
	var found []admin.CalendarEvent
	for _, day := range days(page) {
		found = append(found, day.Events...)
	}

	return found
}

func TestTheCalendarShowsTheMonthsPostsAndMeetupsOnTheirDays(t *testing.T) {
	now := time.Date(2030, time.March, 10, 12, 0, 0, 0, time.UTC)
	client, as := calendarAt(t, now)
	editor := staff(t, client, models.RoleEditor)
	published(t, client, editor, "Rust 1.92 lands", now, false)
	published(t, client, editor, "An old story", now.AddDate(0, 0, -400), false)
	written(t, client, models.Post{UserID: editor.ID, Title: "A draft", Stage: models.StageDraft})
	held(t, client, "Rust Hanoi", now)

	page := as("editor").Get("/admin/forge/calendar").AssertOK().
		AssertInertia("Calendar").
		AssertProp("title", "Calendar").
		AssertProp("maxContentWidth", "full").
		AssertProp("props.month", "2030-03")
	weeks := page.Prop[[][]admin.CalendarDay]("props.weeks")
	if len(weeks) < 4 || len(weeks) > 6 {
		t.Fatalf("the month spans %d weeks", len(weeks))
	}
	grid := days(page)
	if len(grid) != len(weeks)*7 {
		t.Errorf("the weeks hold %d days", len(grid))
	}
	if first, err := time.Parse(time.DateOnly, grid[0].Date); err != nil || first.Weekday() != time.Monday {
		t.Errorf("the weeks start on %s", grid[0].Date)
	}
	for _, day := range grid {
		if day.InMonth != (day.Date[:7] == "2030-03") {
			t.Errorf("%s is in the month: %t", day.Date, day.InMonth)
		}
	}
	today := grid[slices.IndexFunc(grid, func(day admin.CalendarDay) bool { return day.Date == "2030-03-10" })]
	var shown []string
	for _, event := range today.Events {
		shown = append(shown, event.Kind+": "+event.Title)
	}
	if !slices.Equal(shown, []string{"post: Rust 1.92 lands", "meetup: Rust Hanoi"}) {
		t.Errorf("today shows %v", shown)
	}
	if all := events(page); len(all) != 2 || all[0].At != "2030-03-10T12:00:00Z" {
		t.Errorf("the month shows %+v", all)
	}
}

func TestTheCalendarShowsEachEventOnItsDayInTheReadersZone(t *testing.T) {
	client, as := calendarAt(t, time.Date(2030, time.March, 10, 12, 0, 0, 0, time.UTC))
	admin := staff(t, client, models.RoleAdmin)
	if err := model.Update(client.Context(), admin, db.Values{"timezone": "Europe/Berlin"}); err != nil {
		t.Fatal(err)
	}
	// 20:00 UTC on 4 March: 03:00 on 5 March in Hanoi, 21:00 on 4 March in
	// Berlin.
	held(t, client, "Rust Hanoi", time.Date(2030, time.March, 4, 20, 0, 0, 0, time.UTC))

	for persona, want := range map[string]string{"editor": "2030-03-05", "admin": "2030-03-04"} {
		var shown []string
		for _, day := range days(as(persona).Get("/admin/forge/calendar").AssertOK()) {
			if len(day.Events) > 0 {
				shown = append(shown, day.Date)
			}
		}
		if !slices.Equal(shown, []string{want}) {
			t.Errorf("the %s sees the meetup on %v", persona, shown)
		}
	}
}

func TestTheCalendarShowsWritersTheirOwnPostsThatAreStillOut(t *testing.T) {
	now := time.Date(2030, time.March, 10, 12, 0, 0, 0, time.UTC)
	client, as := calendarAt(t, now)
	editor, author := staff(t, client, models.RoleEditor), staff(t, client, models.RoleAuthor)
	published(t, client, author, "Mine", now, false)
	published(t, client, editor, "The editor's", now, false)
	published(t, client, author, "Withdrawn", now, true)

	for persona, want := range map[string][]string{"author": {"Mine"}, "editor": {"Mine", "The editor's"}} {
		var posts []string
		for _, event := range events(as(persona).Get("/admin/forge/calendar").AssertOK()) {
			if event.Kind == "post" {
				posts = append(posts, event.Title)
			}
		}
		slices.Sort(posts)
		if !slices.Equal(posts, want) {
			t.Errorf("the %s sees %v", persona, posts)
		}
	}
}

func TestEachEventLinksToThePageItsReaderMayOpen(t *testing.T) {
	now := time.Date(2030, time.March, 10, 12, 0, 0, 0, time.UTC)
	client, as := calendarAt(t, now)
	post := published(t, client, staff(t, client, models.RoleContributor), "A freelancer's piece", now, false)
	meetup := held(t, client, "Rust Hanoi", now)
	view := "/admin/forge/posts/" + itoa(post.ID)
	organise := "/admin/forge/meetups/" + itoa(meetup.ID) + "/edit"

	// Contributors open no View page, but edit their own post; only the
	// community team organises meetups.
	for persona, want := range map[string][2]string{
		"editor":      {view, organise},
		"moderator":   {view, organise},
		"contributor": {view + "/edit", ""},
		"viewer":      {view, ""},
	} {
		shown := events(as(persona).Get("/admin/forge/calendar").AssertOK())
		var urls [2]string
		for i, event := range shown {
			if event.URL != nil {
				urls[i] = pathOf(t, *event.URL)
			}
		}
		if len(shown) != 2 || urls != want {
			t.Errorf("the %s's events link to %v", persona, urls)
		}
	}
}

func TestTheCalendarHasASidebarItemAtTheEventsDesk(t *testing.T) {
	_, as := calendarAt(t, time.Date(2030, time.March, 10, 12, 0, 0, 0, time.UTC))

	for _, group := range as("editor").Get("/admin/forge").AssertOK().Prop[[]schema.NavigationGroup]("panel.navigation") {
		if group.Label == nil || *group.Label != "Events" {
			continue
		}
		last := group.Items[len(group.Items)-1]
		if last.Label != "Calendar" || last.URL != "/admin/forge/calendar" || last.Icon != "calendar" {
			t.Errorf("Events ends with %+v", last)
		}
		return
	}
	t.Error("the sidebar has no Events desk")
}

func TestTheCalendarCountsTheMeetupsOfTheWeekInItsBadge(t *testing.T) {
	now := time.Date(2030, time.March, 10, 12, 0, 0, 0, time.UTC)
	client, as := calendarAt(t, now)
	held(t, client, "Rust Hanoi", now)
	held(t, client, "Async Saigon", now.Add(48*time.Hour))
	held(t, client, "Next month", now.AddDate(0, 0, 30))

	as("author").Get("/admin/forge").AssertOK().
		AssertProp("panel.hasNavigationBadges", true).
		ReloadOnly("navigationBadges").
		AssertProp("navigationBadges./admin/forge/calendar", map[string]any{"label": "2", "tooltip": "Meetups this week"})
}

func TestTheCalendarPagesFromMonthToMonth(t *testing.T) {
	client, as := calendarAt(t, time.Date(2030, time.March, 10, 12, 0, 0, 0, time.UTC))
	held(t, client, "New Year's Rust", time.Date(2030, time.January, 8, 11, 0, 0, 0, time.UTC))
	editor := as("editor")

	page := editor.Get("/admin/forge/calendar?month=2030-01").AssertOK().
		AssertProp("props.month", "2030-01").
		AssertProp("props.previousMonth", "2029-12").
		AssertProp("props.nextMonth", "2030-02")
	if shown := events(page); len(shown) != 1 || shown[0].Title != "New Year's Rust" {
		t.Errorf("January shows %+v", shown)
	}

	// A month that the calendar can't read shows the current one.
	editor.Get("/admin/forge/calendar?month=soon").AssertOK().AssertProp("props.month", "2030-03")
}

func TestAnOrganiserDropsAMeetupOnAnotherDay(t *testing.T) {
	client, as := calendarAt(t, time.Date(2030, time.March, 2, 12, 0, 0, 0, time.UTC))
	// 18:00 in Hanoi on 4 March until 20:00, with registration closing at
	// noon.
	startsAt := time.Date(2030, time.March, 4, 11, 0, 0, 0, time.UTC)
	endsAt, closesAt := startsAt.Add(2*time.Hour), startsAt.Add(-6*time.Hour)
	meetup := models.Meetup{Title: "Rust Hanoi", StartsAt: startsAt, EndsAt: &endsAt, RegistrationClosesAt: &closesAt}
	if err := model.Create(client.Context(), &meetup); err != nil {
		t.Fatal(err)
	}
	organiser := as("moderator")

	page := organiser.Get("/admin/forge/calendar").AssertOK()
	moveURL := page.Prop[string]("props.moveUrl")
	if pathOf(t, moveURL) != "/admin/forge/calendar/move-meetup" {
		t.Errorf("a meetup moves at %s", moveURL)
	}
	if shown := events(page); len(shown) != 1 || shown[0].Meetup == nil || *shown[0].Meetup != meetup.ID {
		t.Errorf("the organiser may move %+v", shown)
	}

	organiser.PostJSON(moveURL, map[string]any{"meetup": meetup.ID, "day": "2030-03-12"}).
		AssertOK().
		AssertJSONPath("message", "Rust Hanoi moves to Tuesday 12 March.")
	moved, err := model.Find[models.Meetup](client.Context(), meetup.ID)
	if err != nil {
		t.Fatal(err)
	}
	week := 8 * 24 * time.Hour
	if !moved.StartsAt.Equal(startsAt.Add(week)) || !moved.EndsAt.Equal(endsAt.Add(week)) || !moved.RegistrationClosesAt.Equal(closesAt.Add(week)) {
		t.Errorf("the meetup runs from %s to %s, closing at %s", moved.StartsAt, moved.EndsAt, moved.RegistrationClosesAt)
	}

	organiser.PostJSON(moveURL, map[string]any{"meetup": meetup.ID, "day": "someday"}).AssertStatus(422)
	// A page has the handlers that it lists, and no others.
	organiser.PostJSON("/admin/forge/calendar/cancel-meetup", map[string]any{"meetup": meetup.ID}).AssertNotFound()
}

func TestOnlyTheCommunityTeamMovesMeetups(t *testing.T) {
	now := time.Date(2030, time.March, 10, 12, 0, 0, 0, time.UTC)
	client, as := calendarAt(t, now)
	meetup := held(t, client, "Rust Hanoi", now)
	author := as("author")

	page := author.Get("/admin/forge/calendar").AssertOK().AssertProp("props.moveUrl", nil)
	if shown := events(page); len(shown) != 1 || shown[0].Meetup != nil {
		t.Errorf("the author may move %+v", shown)
	}
	author.PostJSON("/admin/forge/calendar/move-meetup", map[string]any{"meetup": meetup.ID, "day": "2030-03-12"}).
		AssertForbidden().
		AssertJSONPath("message", "The community team organises meetups.")
	kept, err := model.Find[models.Meetup](client.Context(), meetup.ID)
	if err != nil {
		t.Fatal(err)
	}
	if !kept.StartsAt.Equal(now) {
		t.Errorf("the meetup moved to %s", kept.StartsAt)
	}
}

func TestAGuestIsSentToLogIn(t *testing.T) {
	tests.New(t).WithoutRedirects().Get("/admin/forge/calendar").AssertRedirect("/admin/login")
}
