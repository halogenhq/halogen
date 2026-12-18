package halogen_test

import (
	"context"
	"fmt"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// notedClippings keeps the clippings whose note the list's note filter chooses, as a
// store that filters does.
type notedClippings struct{ clippings }

func (notedClippings) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name"}, Filterable: []string{"note"}}
}

func (c notedClippings) Records(_ context.Context, query halogen.SourceQuery, _ *staffer) (halogen.SourcePage[clipping], error) {
	var rows []clipping
	for _, row := range c.rows {
		if note, ok := query.Filters["note"]; !ok || note.Value == row.Note {
			rows = append(rows, row)
		}
	}

	return halogen.SourcePage[clipping]{Rows: rows, Total: new(len(rows))}, nil
}

func TestASelectFiltersOptionsComeFromItsFunctionOnEachVisit(t *testing.T) {
	store := notedClippings{clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}, {Name: "hue.png", Note: "Citadel"}}}}
	reads := 0
	resource := halogen.NewStoreResource[clipping, staffer](store, func(c *clipping) *string { return &c.Name }).
		Policy(clippingPolicy()).
		WithoutCreatePage().WithoutEditPage().WithoutViewPage().RecordActions().
		Form(func(c *clipping) *form.Form { return form.New(form.NewTextInput(&c.Note)) }).
		Table(func(c *clipping) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).Filters(table.NewSelectFilter(&c.Note).
				OptionsFunc(func(_ context.Context, user *staffer) ([]schema.SelectOption, error) {
					reads++
					options := []schema.SelectOption{{Value: "Old Quarter", Label: "Old Quarter"}}
					if user.ID == 1 {
						options = append(options, schema.SelectOption{Value: "Citadel", Label: "Citadel"})
					}
					return options, nil
				}))
		})
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(resource)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	offered := func(user int64) map[string]string {
		page := client.ActingAs(&staffer{ID: user}).Get("/admin/clippings").AssertOK()
		if options := page.Prop[map[string]any]("resource.table.filters.0"); options["options"] != nil {
			t.Errorf("the schema, which other users share, offers %v", options["options"])
		}
		return page.Prop[map[string]string]("filters.0.options")
	}

	if got := fmt.Sprint(offered(1)); got != "map[Citadel:Citadel Old Quarter:Old Quarter]" {
		t.Errorf("the editor is offered %s", got)
	}
	if got := fmt.Sprint(offered(2)); got != "map[Old Quarter:Old Quarter]" {
		t.Errorf("the writer is offered %s", got)
	}
	if reads != 2 {
		t.Errorf("the options were read %d times for two visits", reads)
	}
	page := client.ActingAs(&staffer{ID: 2}).Get("/admin/clippings?filter[note]=Citadel").AssertOK()
	halogentest.ReadList(t, page).AssertCanSeeTableRecords("hue.png").AssertCanNotSeeTableRecords("hanoi.png")
}

func TestASelectFiltersOptionsFunctionTakesThePanelsUser(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).Resources(panels.NewResource[post]().Policy(open[post]()).
		Table(func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).Filters(table.NewSelectFilter(&p.Title).
				OptionsFunc(func(context.Context, *staffer) ([]schema.SelectOption, error) { return nil, nil }))
		})))
	if want := "its table's title filter's OptionsFunc takes a *staffer, but the panel's user is *user"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}
