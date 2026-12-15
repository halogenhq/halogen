package halogen_test

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

// readOnlyFor lets the staff of ids see the clippings' table read-only.
func readOnlyFor(ids ...int64) func() auth.Ability[staffer] {
	return func() auth.Ability[staffer] {
		return func(_ context.Context, user *staffer) error {
			for _, id := range ids {
				if user.ID == id {
					return nil
				}
			}
			return auth.Deny("Readers keep to reading.")
		}
	}
}

func TestAReadOnlyTableOffersAndRunsNoneOfItsActions(t *testing.T) {
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}, versions: map[string]string{}}
	renderer := halogentest.NewFixtureRenderer()
	resource := clippingResource(store).WithoutCreatePage().WithoutViewPage().
		Table(func(c *clipping) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).ReadOnlyFor(readOnlyFor(2))
		}).
		RecordActions(action.NewRecordAction(bookmark{})).
		EditHeaderActions()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).Resources(resource)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
	editor, reader := client.ActingAs(&staffer{ID: 1}), client.ActingAs(&staffer{ID: 2})

	editor.Get("/admin/clippings").AssertOK().
		AssertPropMissing("resource.table.readOnly").
		AssertProp("resource.table.recordActions.0.name", "bookmark")
	reader.Get("/admin/clippings").AssertOK().
		AssertProp("resource.table.readOnly", true).
		AssertProp("resource.table.recordActions", []any{}).
		AssertProp("recordActions", nil)

	halogentest.CallAction(editor.Client, "/admin/clippings/hanoi.png", "bookmark", nil).AssertSuccessful()
	halogentest.CallAction(reader.Client, "/admin/clippings/hanoi.png", "bookmark", nil).AssertForbidden()
}

func TestAnEmptyListOffersOnlyItsListsHeaderActions(t *testing.T) {
	store := editableClippings{versions: map[string]string{}}
	resource := func() *halogen.StoreResource[clipping, staffer] {
		return clippingResource(store).WithoutCreatePage().WithoutViewPage().EditHeaderActions().
			Table(func(c *clipping) *table.Table {
				return table.New(table.NewTextColumn(&c.Name)).EmptyStateAction[bookmark]()
			})
	}
	err := hooks(resource()).Boot()
	if want := "its table's empty state offers the halogen_test.bookmark action, which isn't one of its IndexHeaderActions"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error doesn't say %q:\n%v", want, err)
	}
}

// syncFeed is a record-less action that an empty list of clippings
// offers, which fetches them from the newsroom's feed.
type syncFeed struct{}

func (syncFeed) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Name("sync-feed").Label("Sync the feed")
}

func (syncFeed) Authorize(context.Context, *staffer) error { return nil }

func (syncFeed) Handle(context.Context, *staffer, struct{}) (*action.Result, error) {
	return action.None(), nil
}

func TestAnEmptyListOffersItsHeadersActionByName(t *testing.T) {
	store := editableClippings{versions: map[string]string{}}
	renderer := halogentest.NewFixtureRenderer()
	resource := clippingResource(store).WithoutCreatePage().WithoutViewPage().EditHeaderActions().RecordActions().
		IndexHeaderActions(action.NewResourceAction(syncFeed{})).
		Table(func(c *clipping) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).EmptyStateAction[syncFeed]()
		})
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).Resources(resource)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})

	client.ActingAs(&staffer{ID: 1}).Get("/admin/clippings").AssertOK().AssertProp("resource.table.emptyStateActions", []any{"sync-feed"})
}
