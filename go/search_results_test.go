package halogen_test

import (
	"context"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// zones are the time zones that a clipping's note chooses among as the
// user types.
var zones = []schema.SelectOption{form.Option("Asia/Ho_Chi_Minh", "Ho Chi Minh City"), form.Option("Europe/Berlin", "Berlin")}

func TestASearchResultsSelectFindsLabelsAndChecksItsChoices(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Asia/Ho_Chi_Minh"}, {Name: "hue.png", Note: "Moon/Base"}}},
		versions:  map[string]string{},
	}
	search := func(_ context.Context, search string) ([]schema.SelectOption, error) {
		var found []schema.SelectOption
		for _, zone := range zones {
			if search == "" || zone.Label == search {
				found = append(found, zone)
			}
		}
		return found, nil
	}
	labels := func(_ context.Context, values []string) ([]schema.SelectOption, error) {
		var labelled []schema.SelectOption
		for _, zone := range zones {
			for _, value := range values {
				if zone.Value == value {
					labelled = append(labelled, zone)
				}
			}
		}
		return labelled, nil
	}
	renderer := halogentest.NewFixtureRenderer()
	resource := halogen.NewStoreResource(store, func(c *clipping) *string { return &c.Name }).
		Policy(clippingPolicy()).
		Form(func(c *clipping) *form.Form {
			return form.New(form.NewSelect(&c.Note).SearchResultsFunc(search).OptionLabelsFunc(labels))
		}).
		Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
		WithoutViewPage().WithoutCreatePage().RecordActions().EditHeaderActions()
	panel := halogen.NewPanel("admin", func(context.Context, *staffer) error { return nil }).Renderer(renderer).Resources(resource)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
	editor := client.ActingAs(&staffer{ID: 1})

	editor.GetJSON("/admin/clippings/fields/note/options?search=Berlin").AssertOK().
		AssertJSON([]map[string]any{{"value": "Europe/Berlin", "label": "Berlin"}})
	editor.Get("/admin/clippings/hanoi.png/edit").AssertOK().AssertProp("optionLabels.note", "Ho Chi Minh City")

	editor.From("/admin/clippings/hanoi.png/edit").PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Mars/Base"}).
		AssertInvalidMessage("note", "The selected note is invalid.")
	if store.rows[0].Note != "Asia/Ho_Chi_Minh" {
		t.Errorf("a choice that the select doesn't label wrote %q", store.rows[0].Note)
	}
	editor.From("/admin/clippings/hanoi.png/edit").PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Europe/Berlin"}).AssertOK()
	if store.rows[0].Note != "Europe/Berlin" {
		t.Errorf("the save wrote %q", store.rows[0].Note)
	}
	// An edit keeps the record's own value, which the select no longer labels.
	editor.From("/admin/clippings/hue.png/edit").PatchJSON("/admin/clippings/hue.png", map[string]any{"note": "Moon/Base"}).AssertOK().AssertPropMissing("errors.note")
}
