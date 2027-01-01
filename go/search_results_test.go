package halogen_test

import (
	"context"
	"slices"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

var zones = []schema.SelectOption{{Value: "Asia/Ho_Chi_Minh", Label: "Ho Chi Minh City"}, {Value: "Europe/Berlin", Label: "Berlin"}}

func searchZones(_ context.Context, search string) ([]schema.SelectOption, error) {
	var found []schema.SelectOption
	for _, zone := range zones {
		if search == "" || zone.Label == search {
			found = append(found, zone)
		}
	}

	return found, nil
}

func zoneLabels(_ context.Context, values []string) ([]schema.SelectOption, error) {
	var labelled []schema.SelectOption
	for _, zone := range zones {
		if slices.Contains(values, zone.Value) {
			labelled = append(labelled, zone)
		}
	}

	return labelled, nil
}

func TestASearchResultsSelectFindsLabelsAndChecksItsChoices(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Asia/Ho_Chi_Minh"}, {Name: "hue.png", Note: "Moon/Base"}}},
		versions:  map[string]string{},
	}
	renderer := halogentest.NewFixtureRenderer()
	resource := halogen.NewStoreResource(store, func(c *clipping) *string { return &c.Name }).
		Policy(clippingPolicy()).
		Form(func(c *clipping) *form.Form {
			return form.New(form.NewSelect(&c.Note).SearchResultsFunc(searchZones).OptionLabelsFunc(zoneLabels))
		}).
		Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
		WithoutViewPage().WithoutCreatePage().RecordActions().EditHeaderActions()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).Resources(resource)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1})

	editor.GetJSON("/admin/clippings/fields/note/options?search=Berlin").AssertOK().
		AssertJSON([]map[string]any{{"value": "Europe/Berlin", "label": "Berlin"}})
	editor.Get("/admin/clippings/hanoi.png/edit").AssertOK().AssertProp("optionLabels.note", "Ho Chi Minh City")

	editor.From("/admin/clippings/hanoi.png/edit").WithHeader("If-Match", "*").PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Mars/Base"}).
		AssertInvalidMessage("note", "The selected note is invalid.")
	if store.rows[0].Note != "Asia/Ho_Chi_Minh" {
		t.Errorf("a choice that the select doesn't label wrote %q", store.rows[0].Note)
	}
	editor.From("/admin/clippings/hanoi.png/edit").WithHeader("If-Match", "*").PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Europe/Berlin"}).AssertOK()
	if store.rows[0].Note != "Europe/Berlin" {
		t.Errorf("the save wrote %q", store.rows[0].Note)
	}
	// An edit keeps the record's own value, which the select no longer labels.
	editor.From("/admin/clippings/hue.png/edit").WithHeader("If-Match", "*").PatchJSON("/admin/clippings/hue.png", map[string]any{"note": "Moon/Base"}).AssertOK().AssertPropMissing("errors.note")
}

func TestAPageThatMountsNothingLabelsItsDefaults(t *testing.T) {
	anyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	page := halogen.NewPage[tourStop]("Calls", anyone).
		Form(func(s *tourStop) *form.Form {
			return form.New(form.NewSelect(&s.Timezone).SearchResultsFunc(searchZones).OptionLabelsFunc(zoneLabels).Default("Asia/Ho_Chi_Minh"))
		})
	panel := halogen.NewPanel("admin", anyone).Renderer(halogentest.NewFixtureRenderer()).Pages(page)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	client.ActingAs(&staffer{ID: 1}).Get("/admin/calls").AssertOK().
		AssertPropMissing("record").
		AssertProp("optionLabels.timezone", "Ho Chi Minh City")
}

type tour struct {
	Name string             `json:"name"`
	Days db.JSON[[]tourDay] `json:"days"`
}

type tourDay struct {
	Label string              `json:"label"`
	Stops db.JSON[[]tourStop] `json:"stops"`
}

type tourStop struct {
	Place    string `json:"place"`
	Timezone string `json:"timezone"`
}

type tours struct{ rows []tour }

func (tours) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name"}}
}

func (s *tours) Records(context.Context, halogen.SourceQuery, *staffer) (halogen.SourcePage[tour], error) {
	return halogen.SourcePage[tour]{Rows: s.rows, Total: new(len(s.rows))}, nil
}

func (s *tours) Find(_ context.Context, key string, _ *staffer) (*tour, error) {
	for i := range s.rows {
		if s.rows[i].Name == key {
			return &s.rows[i], nil
		}
	}

	return nil, nil
}

func (s *tours) Update(ctx context.Context, key, _ string, data *form.FormData[tour], user *staffer) (halogen.Stored[tour], error) {
	found, err := s.Find(ctx, key, user)
	if found == nil || err != nil {
		return halogen.Stored[tour]{}, err
	}
	if days, ok := data.Get(&data.Record().Days); ok {
		found.Days = days
	}

	return halogen.Stored[tour]{Record: found}, nil
}

func TestASearchResultsSelectInAListOfAListChecksItsChoices(t *testing.T) {
	stops := db.JSON[[]tourStop]{V: []tourStop{{Place: "Hanoi", Timezone: "Asia/Ho_Chi_Minh"}, {Place: "Base", Timezone: "Moon/Base"}}}
	store := &tours{rows: []tour{{Name: "vietnam", Days: db.JSON[[]tourDay]{V: []tourDay{{Label: "Day one", Stops: stops}}}}}}
	stop := func() string { return store.rows[0].Days.V[0].Stops.V[1].Timezone }
	allowed := func(context.Context, *staffer) error { return nil }
	each := func(*tour) auth.Ability[staffer] { return allowed }
	all := func() auth.Ability[staffer] { return allowed }
	renderer := halogentest.NewFixtureRenderer()
	resource := halogen.NewStoreResource[tour, staffer](store, func(t *tour) *string { return &t.Name }).
		Policy(halogen.Policy[tour, staffer]{ViewAny: all, Create: all, Update: each, Delete: each}).
		Form(func(t *tour) *form.Form {
			return form.New(form.NewRepeater(&t.Days).Schema(func(d *tourDay) []form.Component {
				return []form.Component{
					form.NewTextInput(&d.Label),
					form.NewRepeater(&d.Stops).Schema(func(s *tourStop) []form.Component {
						return []form.Component{
							form.NewTextInput(&s.Place),
							form.NewSelect(&s.Timezone).SearchResultsFunc(searchZones).OptionLabelsFunc(zoneLabels),
						}
					}),
				}
			}))
		}).
		Table(func(t *tour) *table.Table { return table.New(table.NewTextColumn(&t.Name)) }).
		WithoutViewPage().WithoutCreatePage().RecordActions().EditHeaderActions()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).Resources(resource)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1})
	days := func(zone string) map[string]any {
		return map[string]any{"days": []map[string]any{{"label": "Day one", "stops": []map[string]any{
			{"place": "Hanoi", "timezone": "Asia/Ho_Chi_Minh"},
			{"place": "Base", "timezone": zone},
		}}}}
	}

	editor.From("/admin/tours/vietnam/edit").WithHeader("If-Match", "*").PatchJSON("/admin/tours/vietnam", days("Mars/Base")).
		AssertInvalidMessage("days.0.stops.1.timezone", "The selected timezone is invalid.")
	if zone := stop(); zone != "Moon/Base" {
		t.Errorf("a choice that the select doesn't label wrote %q", zone)
	}
	// An edit keeps the stop's own value, which the select no longer labels.
	editor.From("/admin/tours/vietnam/edit").WithHeader("If-Match", "*").PatchJSON("/admin/tours/vietnam", days("Moon/Base")).AssertOK()
	editor.From("/admin/tours/vietnam/edit").WithHeader("If-Match", "*").PatchJSON("/admin/tours/vietnam", days("Europe/Berlin")).AssertOK()
	if zone := stop(); zone != "Europe/Berlin" {
		t.Errorf("the save wrote %q", zone)
	}
}

type visit struct {
	Guide    string              `json:"guide"`
	Timezone string              `json:"timezone"`
	Stops    db.JSON[[]tourStop] `json:"stops"`
}

// Only the user 1 submits the page.
func TestASchemaPagesSelectFindsItsResultsForWhomItsSubmitAllows(t *testing.T) {
	page := halogen.NewPage[visit]("Visit", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Form(func(v *visit) *form.Form {
			return form.New(
				form.NewTextInput(&v.Guide),
				form.NewSelect(&v.Timezone).SearchResultsFunc(searchZones).OptionLabelsFunc(zoneLabels),
				form.NewRepeater(&v.Stops).Schema(func(s *tourStop) []form.Component {
					return []form.Component{
						form.NewTextInput(&s.Place),
						form.NewSelect(&s.Timezone).SearchResultsFunc(searchZones).OptionLabelsFunc(zoneLabels),
					}
				}),
			)
		}).
		MountFunc(func(context.Context, *staffer) (*visit, error) {
			return &visit{Guide: "Ada", Timezone: "Asia/Ho_Chi_Minh", Stops: db.JSON[[]tourStop]{V: []tourStop{{Place: "Gate", Timezone: "Europe/Berlin"}}}}, nil
		}).
		SubmitFunc(func(context.Context, *staffer, visit) (*halogen.Notification, error) { return nil, nil }).
		SubmitFor(func() auth.Ability[staffer] {
			return func(_ context.Context, s *staffer) error { return auth.Allow(s.ID == 1) }
		})
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).Pages(page)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	guide, reader := client.ActingAs(&staffer{ID: 1}), client.ActingAs(&staffer{ID: 2})
	berlin := map[string]any{"value": "Europe/Berlin", "label": "Berlin"}

	for _, field := range []string{"timezone", "stops.timezone"} {
		options := "/admin/visit/fields/" + field + "/options"
		guide.GetJSON(options + "?search=Berlin").AssertOK().AssertJSON([]map[string]any{berlin})
		reader.GetJSON(options).AssertForbidden()
	}
	guide.GetJSON("/admin/visit/fields/guide/options").AssertNotFound()

	// A user who may only read the page sees what its selects hold.
	reader.Get("/admin/visit").AssertOK().
		AssertPropMissing("page.submit").
		AssertProp("optionLabels", map[string]any{"timezone": "Ho Chi Minh City", "stops.timezone": []map[string]any{berlin}})
}

func TestAPageNamesTheChoicesThatAnItemAddedToItsListsStartsWith(t *testing.T) {
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	first := func() auth.Ability[staffer] {
		return func(_ context.Context, s *staffer) error { return auth.Allow(s.ID == 1) }
	}
	zone := func(s *tourStop) *form.Select {
		return form.NewSelect(&s.Timezone).SearchResultsFunc(searchZones).OptionLabelsFunc(zoneLabels)
	}
	planned := halogen.NewPage[tour]("Plan", everyone).Form(func(t *tour) *form.Form {
		return form.New(form.NewRepeater(&t.Days).Schema(func(d *tourDay) []form.Component {
			return []form.Component{form.NewRepeater(&d.Stops).Schema(func(s *tourStop) []form.Component {
				return []form.Component{zone(s).DefaultFunc(func(context.Context) (string, error) { return "Asia/Ho_Chi_Minh", nil })}
			})}
		}))
	}).SubmitFunc(func(context.Context, *staffer, tour) (*halogen.Notification, error) { return nil, nil })
	held := halogen.NewPage[tourDay]("Day", everyone).
		Form(func(d *tourDay) *form.Form {
			return form.New(form.NewRepeater(&d.Stops).Schema(func(s *tourStop) []form.Component {
				return []form.Component{form.NewTextInput(&s.Place), zone(s).Default("Asia/Ho_Chi_Minh").VisibleFor(first)}
			}))
		}).
		MountFunc(func(context.Context, *staffer) (*tourDay, error) {
			return &tourDay{Stops: db.JSON[[]tourStop]{V: []tourStop{{Place: "Gate", Timezone: "Europe/Berlin"}}}}, nil
		}).
		SubmitFunc(func(context.Context, *staffer, tourDay) (*halogen.Notification, error) { return nil, nil })
	panel := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Pages(planned, held)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	guide, reader := client.ActingAs(&staffer{ID: 1}), client.ActingAs(&staffer{ID: 2})
	hanoi, berlin := map[string]any{"value": "Asia/Ho_Chi_Minh", "label": "Ho Chi Minh City"}, map[string]any{"value": "Europe/Berlin", "label": "Berlin"}

	guide.Get("/admin/plan").AssertOK().
		AssertProp("page.form.components.0.children.0.children.0.default", "Asia/Ho_Chi_Minh").
		AssertProp("optionLabels", map[string]any{"days.stops.timezone": []map[string]any{hanoi}})
	guide.Get("/admin/day").AssertOK().
		AssertProp("optionLabels", map[string]any{"stops.timezone": []map[string]any{hanoi, berlin}})
	// A field that the user doesn't see names nothing.
	reader.Get("/admin/day").AssertOK().AssertPropMissing("optionLabels")
}
