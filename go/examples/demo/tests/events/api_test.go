package events

import (
	"net/http"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A meetup's programme through the newsroom's HTTP API: the venue's screen
// reads the evening's slots under their meetup, and a slot of another meetup
// is out of its reach, whatever key it sends.

func TestTheProgrammeIsReadUnderItsMeetupAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	rust, slots := programme(t, ctx, "Rust Hanoi", "Opening talk")
	_, others := programme(t, ctx, "Go Saigon", "Lightning talks")
	read := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", tests.Staff(t, ctx, models.RoleEditor))
	under := "/meetups/" + itoa(rust.ID) + "/agenda-items"

	var titles []string
	for _, slot := range read.Request(http.MethodGet, under, nil).AssertOK().JSON[struct {
		Data []struct {
			Title string `json:"title"`
		} `json:"data"`
	}]().Data {
		titles = append(titles, slot.Title)
	}
	if len(titles) != 1 || titles[0] != "Opening talk" {
		t.Errorf("the meetup's programme lists %q", titles)
	}
	read.Request(http.MethodGet, under+"/"+itoa(slots["Opening talk"]), nil).AssertOK()
	// Another meetup's slot is no slot of this one.
	halogentest.AssertProblemStatus(t, read.Request(http.MethodGet, under+"/"+itoa(others["Lightning talks"]), nil), http.StatusNotFound)
	// A slot is reached through its meetup alone.
	halogentest.AssertProblemStatus(t, read.Request(http.MethodGet, "/agenda-items/"+itoa(slots["Opening talk"]), nil), http.StatusNotFound)
}

// withProgrammes adds /desk, whose meetups a script reads and renames over the
// version of the whole form, the agenda's slots included.
func withProgrammes(_ testing.TB, options *laravel.Options) {
	meetups := panels.NewResource[models.Meetup]().WithoutCreatePage().
		Policy(Policy[models.Meetup]{
			ViewAny: policies.Meetups.ViewAny, Create: policies.Meetups.Create, Update: policies.Meetups.Update, Delete: policies.Meetups.Delete,
		}).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(
				form.NewTextInput(&m.Title).Required(),
				form.NewHasManyRepeater(&m.AgendaItems).Schema(func(a *models.AgendaItem) []form.Component {
					return []form.Component{form.NewTextInput(&a.Title).Required(), form.NewTimePicker(&a.StartsAt).Required()}
				}),
			)
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) }).
		API(func(*models.Meetup) *api.Access { return api.NewReadAccess().Update() })
	options.Packages = append(options.Packages, halogen.NewPanel("desk", policies.Admin.ViewPanel).
		Renderer(halogentest.NewFixtureRenderer()).
		AccessTokens(admin.AccessTokens).
		API(api.New()).
		Resources(meetups, admin.AgendaItems(meetups)))
}

// A slot moved by the editors changes the meetup's ETag, so a script that read
// the meetup before renames it over a form it never saw no more than a page
// would.
func TestAMeetupsETagFollowsItsAgenda(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withProgrammes))
	ctx := client.Context()
	meetup, slots := programme(t, ctx, "Rust Hanoi", "Opening talk")
	script := halogentest.NewAPI(t, client, "desk", "/desk/api", tests.Staff(t, ctx, models.RoleEditor)).Scopes(ai.ScopeRead, ai.ScopeWrite)
	read := script.Get("meetups", meetup.ID).AssertOK().Header.Get("ETag")

	if _, err := model.Query[models.AgendaItem]().WhereEq("id", slots["Opening talk"]).Update(ctx, db.Values{"title": "Keynote"}); err != nil {
		t.Fatal(err)
	}
	moved := script.Get("meetups", meetup.ID).AssertOK().Header.Get("ETag")
	if moved == read {
		t.Fatalf("the meetup keeps its ETag %s once its agenda changed", read)
	}
	script.WithHeader("If-None-Match", read).Get("meetups", meetup.ID).AssertOK()

	stale := script.WithHeader("If-Match", read).Patch("meetups", meetup.ID, map[string]any{"title": "Rust Hanoi #12"})
	halogentest.AssertPreconditionFailed(t, stale)
	stale.AssertHeader("ETag", moved)
	if title := client.Find[models.Meetup](meetup.ID).Title; title != "Rust Hanoi" {
		t.Errorf("the stale write renamed the meetup %s", title)
	}
	script.WithHeader("If-Match", moved).Patch("meetups", meetup.ID, map[string]any{"title": "Rust Hanoi #12"}).AssertOK()
	if title := client.Find[models.Meetup](meetup.ID).Title; title != "Rust Hanoi #12" {
		t.Errorf("the meetup is %s", title)
	}
	assertAgenda(t, ctx, meetup, "1 Keynote 15")
}
