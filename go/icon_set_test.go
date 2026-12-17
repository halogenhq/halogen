package halogen_test

import (
	"context"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

const fixtureDrawings = `{
	"fixture-icons-mark": [["rect", {"x": "4", "y": "4", "width": "16", "height": "16", "rx": "2"}]],
	"fixture-icons-search": [["circle", {"cx": "11", "cy": "11", "r": "7", "stroke-width": "1.5"}]],
	"fixture-icons-shelf": [["path", {"d": "M4 20h16M6 4v16M18 4v16", "stroke-linecap": "square"}]]
}`

func fixtureIcons() *halogen.IconSet {
	return halogen.NewIconSet("fixture-icons", []byte(fixtureDrawings)).Icons(map[schema.IconAlias]schema.Icon{
		schema.IconAliasDashboardNavigationItem: schema.CustomIcon("fixture-icons-mark"),
		schema.IconAliasTablesSearchField:       schema.CustomIcon("fixture-icons-search"),
	})
}

func TestAPanelDrawsItsIconSetsIconsUnderItsOwn(t *testing.T) {
	shelf := schema.CustomIcon("fixture-icons-shelf")
	articles := lister("articles", anyone).NavigationIcon(shelf)
	// The preferences page reads no rows, which the module's tests have no database for.
	as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Resources(articles).Pages(preferences).IconSet(fixtureIcons()).IconSet(fixtureIcons()).
			Icons(map[schema.IconAlias]schema.Icon{schema.IconAliasTablesSearchField: schema.IconTextSearch})
	})

	page := as(1).Get("/admin/preferences").AssertOK().
		AssertProp("panel.icons", map[string]any{"dashboardNavigationItem": "custom:fixture-icons-mark", "tablesSearchField": "text-search"})
	drawn := page.Prop[schema.IconNodes]("panel.iconNodes")
	if _, ok := drawn["custom:fixture-icons-mark"]; !ok || len(drawn) != 2 {
		t.Errorf("the panel's drawings are %v", drawn)
	}
	if _, ok := drawn["custom:fixture-icons-search"]; ok {
		t.Error("the panel draws the set's icon of a place that its own icon took")
	}
	groups := page.Prop[[]schema.NavigationGroup]("panel.navigation")
	shelved := slices.IndexFunc(groups, func(group schema.NavigationGroup) bool {
		return slices.ContainsFunc(group.Items, func(item schema.NavigationItem) bool { return item.Icon == shelf })
	})
	if shelved < 0 {
		t.Fatalf("no item of the sidebar wears the set's icon: %+v", groups)
	}
	if drawing := string(groups[shelved].IconNodes[shelf]); !strings.Contains(drawing, `"M4 20h16M6 4v16M18 4v16"`) {
		t.Errorf("the item's drawing is %s", drawing)
	}
}

func TestAPanelRefusesAnIconSetThatBreaksItsRules(t *testing.T) {
	allowed := func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }
	err := halogen.NewPanel("admin", allowed).Renderer(halogentest.NewFixtureRenderer()).
		IconSet(halogen.NewIconSet("halogen-icons", []byte(`{"halogen-icons-mark": [["circle", {"r": "8"}]]}`))).
		IconSet(halogen.NewIconSet("bad-icons", []byte(`{"house": [["circle", {"r": "8"}]], "bad-icons-mark": [["script", {}]], "bad-icons-link": [["path", {"d": "M3 3h18", "href": "javascript:alert(1)"}]]}`)).
			Icons(map[schema.IconAlias]schema.Icon{schema.IconAliasEditAction: schema.CustomIcon("bad-icons-pencil"), schema.IconAliasViewAction: "no-such-eye"})).
		IconSet(halogen.NewIconSet("bad-icons", []byte(`{}`))).Check()
	for _, want := range []string{
		`the admin panel's icon set halogen-icons: its ID "halogen-icons" is Halogen's own`,
		`the admin panel's icon set bad-icons: it draws "house", a name that isn't kebab-case under its ID: name it bad-icons-<name>`,
		`the admin panel's icon set bad-icons: its drawing of bad-icons-mark has a "script", which isn't one of circle, ellipse, line, path, polygon, polyline, rect`,
		`the admin panel's icon set bad-icons: its drawing of bad-icons-link gives a path the attribute "href", which isn't a shape's geometry or paint`,
		"the admin panel's icon set bad-icons: it gives editAction the icon custom:bad-icons-pencil, which it doesn't draw",
		`the admin panel's icon set bad-icons names the icon "no-such-eye", which isn't one of Lucide`,
		"the admin panel has two icon sets of the ID bad-icons with other drawings: give each its own ID",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
		}
	}
}

func TestAnApplicationKeepsOneIconSetOfAnID(t *testing.T) {
	allowed := func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }
	panel := func(set *halogen.IconSet) *halogen.Panel[member] {
		return halogen.NewPanel("admin", allowed).Renderer(halogentest.NewFixtureRenderer()).IconSet(set)
	}
	laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel(halogen.NewIconSet("kept-icons", []byte(`{"kept-icons-mark": [["circle", {"r": "8"}]]}`)))}})

	if err := panel(halogen.NewIconSet("kept-icons", []byte(`{"kept-icons-mark": [["circle", {"r": "8"}]]}`))).Check(); err != nil {
		t.Errorf("the set's own drawings don't boot again: %v", err)
	}
	err := panel(halogen.NewIconSet("kept-icons", []byte(`{"kept-icons-mark": [["circle", {"r": "4"}]]}`))).Check()
	if want := "the admin panel's icon set kept-icons: another icon set has the ID kept-icons and other drawings: give each its own ID"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
	}
}
