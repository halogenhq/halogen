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
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

// The stores of these tests are fixtures: a list of clippings kept in
// memory that only lists, and one that also finds and saves them with a
// version.

type clipping struct {
	Name string `json:"name"`
	Note string `json:"note"`
}

// clippings lists its records and does nothing else.
type clippings struct{ rows []clipping }

func (clippings) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name"}}
}

func (c clippings) Records(context.Context, halogen.SourceQuery, *staffer) (halogen.SourcePage[clipping], error) {
	total := len(c.rows)

	return halogen.SourcePage[clipping]{Rows: c.rows, Total: &total}, nil
}

// editableClippings finds and saves its records, each with a version.
type editableClippings struct {
	clippings
	versions map[string]string
}

func (c editableClippings) Find(_ context.Context, key string, _ *staffer) (*clipping, error) {
	for _, row := range c.rows {
		if row.Name == key {
			return &row, nil
		}
	}

	return nil, nil
}

func (c editableClippings) Version(record *clipping) string { return c.versions[record.Name] }

func (c editableClippings) Update(_ context.Context, key, version string, data *halogen.FormData[clipping], _ *staffer) (halogen.Stored[clipping], error) {
	for i, row := range c.rows {
		if row.Name != key {
			continue
		}
		if version != c.versions[key] {
			return halogen.Stored[clipping]{Record: &row, Stale: true}, nil
		}
		if note, ok := data.Get(&data.Record().Note); ok {
			c.rows[i].Note = note
		}
		return halogen.Stored[clipping]{Record: &c.rows[i]}, nil
	}

	return halogen.Stored[clipping]{}, nil
}

func clippingPolicy() halogen.Policy[clipping, staffer] {
	allowed := func(context.Context, *staffer) error { return nil }
	all := func() auth.Ability[staffer] { return allowed }
	each := func(*clipping) auth.Ability[staffer] { return allowed }

	return halogen.Policy[clipping, staffer]{ViewAny: all, Create: all, Update: each, Delete: each}
}

func clippingResource(store halogen.TableSource[clipping, staffer]) *halogen.Resource[clipping, staffer] {
	return halogen.NewStoreResource(store, func(c *clipping) *string { return &c.Name }).
		Policy(clippingPolicy()).
		Form(func(c *clipping) *form.Form { return form.New(form.NewTextInput(&c.Note)) }).
		Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Name).Sortable()) })
}

func TestAStoreResourceRefusesPagesAndActionsThatItsStoreCantServe(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(halogen.NewStoreResource[clipping, user](listedClippings{}, func(c *clipping) *string { return &c.Name }).
		Policy(halogen.Policy[clipping, user]{ViewAny: func() auth.Ability[user] { return everyone() }, Create: func() auth.Ability[user] { return everyone() }, Update: func(*clipping) auth.Ability[user] { return everyone() }, Delete: func(*clipping) auth.Ability[user] { return everyone() }}).
		Form(func(c *clipping) *form.Form { return form.New(form.NewTextInput(&c.Note)) }).
		Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Note).Sortable()) })))
	for _, want := range []string{
		"it has a View page, which its store halogen_test.listedClippings can't serve: the store has no Find method, of StoreFinder. Implement it, or leave the page out with WithoutViewPage",
		"it has a Create page, which its store halogen_test.listedClippings can't serve: the store has no Create method, of StoreCreator. Implement it, or leave the page out with WithoutCreatePage",
		"it has an Edit page, which its store halogen_test.listedClippings can't serve: the store has no Update method, of StoreUpdater",
		"it has a delete action, which its store halogen_test.listedClippings can't serve: the store has no Delete method, of StoreDeleter",
		"the source cannot sort by note",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

// listedClippings lists no clippings, and does nothing else.
type listedClippings struct{}

func (listedClippings) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name"}}
}

func (listedClippings) Records(context.Context, halogen.SourceQuery, *user) (halogen.SourcePage[clipping], error) {
	return halogen.SourcePage[clipping]{}, nil
}

func TestAStoreResourceSavesThroughItsStoreAndRefusesAStaleSave(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}, {Name: "hue.png", Note: "Citadel"}}},
		versions:  map[string]string{"hanoi.png": "7:1024", "hue.png": "3:2048"},
	}
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func(context.Context, *staffer) error { return nil }).Renderer(renderer).
		Resources(clippingResource(store).WithoutViewPage().WithoutCreatePage().
			RecordActions(action.NewEditAction()).EditHeaderActions())
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
	editor := client.ActingAs(&staffer{ID: 1})

	editor.Get("/admin/clippings").AssertOK().AssertProp("records.total", 2)
	editor.Get("/admin/clippings/hanoi.png/edit").AssertOK().
		AssertProp("record.note", "Old Quarter").
		AssertProp("record.version", "7:1024")
	editor.Get("/admin/clippings/hanoi.png").AssertNotFound()
	editor.Get("/admin/clippings/halong.png/edit").AssertNotFound()

	editor.From("/admin/clippings/hanoi.png/edit").PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Hoàn Kiếm", "version": "6:1024"}).
		AssertOK().
		AssertFlash("conflict.theirs.note", "Old Quarter").
		AssertFlash("conflict.version", "7:1024")
	if store.rows[0].Note != "Old Quarter" {
		t.Errorf("a stale save wrote %q", store.rows[0].Note)
	}
	editor.From("/admin/clippings/hanoi.png/edit").WithoutRedirects().PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Hoàn Kiếm", "version": "7:1024"}).
		AssertRedirectContains("/admin/clippings/hanoi.png/edit")
	if store.rows[0].Note != "Hoàn Kiếm" {
		t.Errorf("the save wrote %q", store.rows[0].Note)
	}
}
