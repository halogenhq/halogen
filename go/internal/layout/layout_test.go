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
