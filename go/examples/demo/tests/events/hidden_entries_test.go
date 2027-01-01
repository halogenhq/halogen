package events

import (
	"context"
	"encoding/json/v2"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

type nextMeetup struct {
	Title string `json:"title"`
	Price int64  `json:"price"`
}

// What a layout's VisibleFor hides of the entries in it, on each way that a form's record leaves the server: the edit
// and View pages, the record behind a modal, a conflict, a schema page, the HTTP API and the MCP server.
func TestALayoutsAbilityHidesItsEntriesOnEachWayOutOfARecord(t *testing.T) {
	briefings := hiding("briefings").
		Form(func(m *models.Meetup) *form.Form {
			return form.New(
				form.NewTextInput(&m.Title).Required(),
				form.NewSection("Costs").VisibleFor(adminsAlone).Schema(
					entries.NewTextEntry(&m.Price).URLFunc(func(_ context.Context, m *models.Meetup) (string, error) {
						return "https://example.com/" + strconv.FormatInt(m.ID, 10), nil
					}),
					form.NewGroup().Schema(entries.NewComputedTextEntry("margin", func(context.Context, *models.Meetup) any { return "40%" })),
				),
			)
		}).
		API(func(*models.Meetup) *api.Access { return api.NewReadAccess() }).
		AI(func(*models.Meetup) *ai.Access { return ai.NewReadAccess() })
	next := halogen.NewPage[nextMeetup]("Next meetup", policies.ViewPanel).
		Form(func(m *nextMeetup) *form.Form {
			return form.New(
				form.NewTextInput(&m.Title),
				form.NewSection("Costs").VisibleFor(adminsAlone).Schema(entries.NewTextEntry(&m.Price)),
			)
		}).
		MountFunc(func(context.Context, *models.User) (*nextMeetup, error) {
			return &nextMeetup{Title: "Rust Hanoi", Price: 150_000}, nil
		})
	renderer := halogentest.NewFixtureRenderer()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, halogen.NewPanel("feed", policies.ViewPanel).
			Renderer(renderer).
			AccessTokens(admin.AccessTokens).
			Resources(briefings).
			Pages(next).
			API(api.New()).
			MCP(mcp.New()))
	}))
	meetup := lineUp(t, client)
	record := "/feed/briefings/" + strconv.FormatInt(meetup.ID, 10)

	for role, sees := range map[models.Role]bool{models.RoleAdmin: true, models.RoleEditor: false} {
		reader := tests.As(t, client, role).From(record + "/edit")
		check := func(place, body string, read map[string]any) {
			t.Helper()
			_, price := read["price"]
			_, margin := read["margin"]
			if read["title"] != meetup.Title || price != sees || margin != sees || strings.Contains(body, "150000") != sees {
				t.Errorf("the %s reads %v on the %s", role, read, place)
			}
		}
		for place, path := range map[string]string{"edit page": record + "/edit", "View page": record} {
			page := reader.Get(path).AssertOK()
			check(place, page.Body, page.Prop[map[string]any]("record"))
			if _, linked := page.Prop[map[string]string]("entryUrls")["price"]; linked != sees {
				t.Errorf("the %s gets the price's link on the %s: %v", role, place, linked)
			}
		}
		modal := reader.GetJSON(record + "/record-view").AssertOK()
		check("record's modal", modal.Body, modal.JSON[struct {
			Record map[string]any `json:"record"`
		}]().Record)
		for program, read := range reads(t, client, role, "briefings", meetup.ID) {
			encoded, err := json.Marshal(read)
			if err != nil {
				t.Fatal(err)
			}
			check(program+"'s record", string(encoded), read)
		}
		stale := reader.WithHeader("If-Match", `"stale"`).PatchJSON(record, map[string]any{"title": "Rust Hanoi at night"}).AssertOK()
		if theirs := stale.AssertFlash("conflict.theirs.title", meetup.Title).Body; !sees && strings.Contains(theirs, "150000") {
			t.Errorf("a conflict tells the %s the price", role)
		}
		page := reader.Get("/feed/next-meetup").AssertOK()
		if _, price := page.Prop[map[string]any]("record")["price"]; price != sees {
			t.Errorf("the %s reads the price on the schema page: %v", role, price)
		}
	}
}
