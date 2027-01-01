package events

import (
	"context"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A fixture panel whose form asks for a meetup's price in thousands of dong and tells nobody its keywords, since no form
// of The Forge masks or converts a value.
func withBoxOffices() *halogen.Panel[models.User] {
	offices := panels.NewResource[models.Meetup]().Slug("box-offices").WithoutTenantScope().
		Policy(Policy[models.Meetup]{
			ViewAny: policies.ViewAnyMeetups, Create: policies.CreateMeetup, Update: policies.UpdateMeetup, Delete: policies.DeleteMeetup,
		}).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title).Required(), form.NewTextInput(&m.Price), form.NewTextInput(&m.Keywords))
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) }).
		MutateBeforeFill(func(_ context.Context, data *form.FormData[models.Meetup], m *models.Meetup) error {
			shown := data.Record()
			data.Set(&shown.Price, new(*m.Price/1000))
			data.Set(&shown.Keywords, new("withheld"))
			return nil
		}).
		MutateBeforeSave(func(_ context.Context, data *form.FormData[models.Meetup], m *models.Meetup) error {
			sent := data.Record()
			if price, ok := data.Get(&sent.Price); ok && price != nil {
				data.Set(&sent.Price, new(*price*1000))
			}
			data.Set(&sent.Keywords, m.Keywords)
			return nil
		})

	return halogen.NewPanel("box-office", policies.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(offices)
}

func TestAConflictHoldsTheValuesAsTheEditPageShowsThem(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, withBoxOffices())
	}))
	meetup := client.Find[models.Meetup](1)
	if err := model.Update(client.Context(), &meetup, db.Values{"price": new(int64(150_000)), "keywords": new("rust, hanoi")}); err != nil {
		t.Fatal(err)
	}
	record := "/box-office/forge/box-offices/" + strconv.FormatInt(meetup.ID, 10)
	editor := tests.As(t, client, models.RoleEditor).From(record + "/edit")

	conflict := editor.WithHeader("If-Match", `"stale"`).PatchJSON(record, map[string]any{"title": "Mine", "price": 150}).AssertOK().
		AssertFlash("conflict.theirs.price", 150).
		AssertFlash("conflict.theirs.keywords", "withheld")
	if strings.Contains(conflict.Body, "rust, hanoi") {
		t.Error("the conflict tells the keywords that the edit page masks")
	}

	// The form takes their price for the one that the user didn't change, and sends it back.
	version := editor.Get(record + "/edit").AssertOK().Prop[string]("record.$version")
	editor.WithoutRedirects().WithHeader("If-Match", version).PatchJSON(record, map[string]any{"title": "Mine", "price": 150, "keywords": "withheld"}).AssertFound()
	saved := client.Find[models.Meetup](meetup.ID)
	if saved.Title != "Mine" || saved.Price == nil || *saved.Price != 150_000 || saved.Keywords == nil || *saved.Keywords != "rust, hanoi" {
		t.Errorf("the merged save wrote %q, %v and %v", saved.Title, saved.Price, saved.Keywords)
	}
}
