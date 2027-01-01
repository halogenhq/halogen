package layout

import (
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestTheShellNamesTheTenantWhereThePanelHasItsMenu(t *testing.T) {
	words := func(key string) string { return key }
	for name, test := range map[string]struct {
		menu *schema.TenantMenu
		want string
	}{
		"with the menu":    {menu: &schema.TenantMenu{}, want: "The Forge"},
		"without the menu": {},
	} {
		t.Run(name, func(t *testing.T) {
			panel := schema.Panel{Tenant: schema.NewNullable(schema.PanelTenant{Name: "The Forge", Menu: test.menu})}
			if got := Of("Halogen/Dashboard", map[string]any{"panel": panel}, words).Tenant; got != test.want {
				t.Errorf("the shell names the tenant %q, not %q", got, test.want)
			}
		})
	}
}

func TestTheShellTitlesAPageByThePropThatHoldsItsTitle(t *testing.T) {
	words := func(key string) string { return key }
	resource := schema.Resource{NavigationLabel: "Posts", ModelLabel: "post", MaxContentWidth: schema.WidthFull}
	for name, test := range map[string]struct {
		component string
		props     map[string]any
		title     string
		width     schema.Width
	}{
		"a dashboard":           {"Halogen/Dashboard", map[string]any{"dashboard": map[string]any{"title": "Newsroom"}}, "Newsroom", schema.Width6XL},
		"a list":                {"Halogen/Resources/Index", map[string]any{"resource": resource}, "Posts", schema.WidthFull},
		"a list with a heading": {"Halogen/Resources/Index", map[string]any{"resource": resource, "heading": schema.PageHeading{Title: new("Posts of the week"), Heading: new("This week")}}, "This week", schema.WidthFull},
		"a new record":          {"Halogen/Resources/Create", map[string]any{"resource": resource}, "", schema.WidthFull},
		"a page of the host":    {"Reports/Show", map[string]any{"title": "Reports", "view": 2}, "", schema.Width6XL},
	} {
		t.Run(name, func(t *testing.T) {
			test.props["panel"] = schema.Panel{MaxContentWidth: schema.Width6XL}
			painted := Of(test.component, test.props, words)
			if painted.Title != test.title || painted.ContentWidth != test.width {
				t.Errorf("the shell has the title %q and the width %q, not %q and %q", painted.Title, painted.ContentWidth, test.title, test.width)
			}
		})
	}
}

func TestTheShellTitlesARecordsPageByItsRecord(t *testing.T) {
	words := func(key string) string { return key }
	for name, test := range map[string]struct {
		record  map[string]any
		heading *schema.PageHeading
		title   string
	}{
		"by the title's column":    {record: map[string]any{"id": 7, "title": "Phở"}, title: "Phở"},
		"by the title it gives":    {record: map[string]any{"id": 7, "title": "Phở", "$title": "Phở, the post"}, title: "Phở, the post"},
		"by its key":               {record: map[string]any{"id": 7}, title: "7"},
		"without a title":          {record: map[string]any{"id": 7, "title": nil}},
		"by the page's own header": {record: map[string]any{"id": 7}, heading: &schema.PageHeading{Title: new("The cover")}, title: "The cover"},
	} {
		t.Run(name, func(t *testing.T) {
			resource := map[string]any{"recordTitleAttribute": "title", "recordRouteKeyName": "id"}
			painted := Of("Halogen/Resources/Edit", map[string]any{"resource": resource, "record": test.record, "heading": test.heading}, words)
			if painted.Title != test.title {
				t.Errorf("the title is %q, not %q", painted.Title, test.title)
			}
		})
	}
}

func TestTheShellTakesTheWidthOfAFormThatStandsAlone(t *testing.T) {
	words := func(key string) string { return key }
	narrow := map[string]any{"maxWidth": "xl"}
	record := map[string]any{"$title": "Phở"}
	for name, test := range map[string]struct {
		component string
		props     map[string]any
		title     string
		width     schema.Width
		form      schema.Width
		hangs     bool
	}{
		"a form whose cards say how wide it is": {"Halogen/Resources/View", map[string]any{"resource": map[string]any{"form": map[string]any{}}, "record": record}, "Phở", schema.Width6XL, "", true},
		"a narrow form":                         {"Halogen/Resources/View", map[string]any{"resource": map[string]any{"form": narrow}, "record": record}, "Phở", schema.Width6XL, schema.WidthXL, false},
		"a form wider than the page":            {"Halogen/Resources/View", map[string]any{"resource": map[string]any{"form": map[string]any{"maxWidth": "7xl"}}, "record": record}, "Phở", schema.Width6XL, "", false},
		"a table beside the form":               {"Halogen/Resources/Edit", map[string]any{"resource": map[string]any{"form": narrow}, "record": record, "relationManagers": []string{"comments"}, "headerWidgets": []string{}}, "Phở", schema.Width6XL, "", false},
		"an infolist":                           {"Halogen/Resources/View", map[string]any{"resource": map[string]any{"form": narrow, "infolist": map[string]any{"components": []any{}}}, "record": record}, "", schema.Width6XL, "", false},
		"a page with a table":                   {"Halogen/Pages/Show", map[string]any{"page": map[string]any{"title": "Reports", "maxContentWidth": "full", "form": map[string]any{}}, "table": map[string]any{}}, "Reports", schema.WidthFull, "", false},
	} {
		t.Run(name, func(t *testing.T) {
			test.props["panel"] = schema.Panel{MaxContentWidth: schema.Width6XL}
			painted := Of(test.component, test.props, words)
			if painted.Title != test.title || painted.ContentWidth != test.width || painted.FormWidth != test.form || painted.HangsOnForm != test.hangs {
				t.Errorf("the shell has %q, %q, %q and %t", painted.Title, painted.ContentWidth, painted.FormWidth, painted.HangsOnForm)
			}
		})
	}
}
