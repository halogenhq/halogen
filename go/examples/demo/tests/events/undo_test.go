package events

import (
	"context"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

type retag struct{}

func (retag) Definition(d *action.Definition[models.Meetup, struct{}]) *action.Definition[models.Meetup, struct{}] {
	return d.Undoable()
}

func (retag) Authorize(context.Context, *models.User, *models.Meetup) error { return nil }

func (retag) Handle(ctx context.Context, m *models.Meetup, _ *models.User, _ struct{}) (*action.Result, error) {
	return action.Success("Retagged."), model.Update(ctx, m, db.Values{"keywords": new("go")})
}

// A fixture panel whose form holds a meetup's keywords as tags and whose column holds them as one text, since no action
// of The Forge writes such a field.
func withLeaflets() *halogen.Panel[models.User] {
	leaflets := panels.NewResource[models.Meetup]().Slug("leaflets").WithoutTenantScope().
		Policy(Policy[models.Meetup]{
			ViewAny: policies.Meetups.ViewAny, Create: policies.Meetups.Create, Update: policies.Meetups.Update, Delete: policies.Meetups.Delete,
		}).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title).Required(), form.NewSeparatedTagsInput(&m.Keywords, ","))
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) }).
		RecordActions(action.NewRecordAction(retag{}))

	return halogen.NewPanel("leaflets", policies.Admin.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(leaflets)
}

func TestAnUndoPutsBackTheTagsThatOneColumnHolds(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, withLeaflets())
	}))
	ctx := client.Context()
	meetup := client.Find[models.Meetup](1)
	if err := model.Update(ctx, &meetup, db.Values{"keywords": new("rust,hanoi")}); err != nil {
		t.Fatal(err)
	}
	const list = "/leaflets/forge/leaflets"
	editor := tests.As(t, client, models.RoleEditor)

	halogentest.CallAction(editor.From(list).WithoutRedirects(), list+"/"+strconv.FormatInt(meetup.ID, 10), "retag", nil).AssertFound()
	keywords := func(want string) {
		t.Helper()
		if tags := client.Find[models.Meetup](meetup.ID).Keywords; tags == nil || *tags != want {
			t.Fatalf("the keywords are %v, not %q", tags, want)
		}
	}
	keywords("go")
	undo := halogentest.UndoURL(t, editor.Get(list).AssertOK())
	editor.From(list).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	keywords("rust,hanoi")
}
