package halogen_test

import (
	"context"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/dashboardlayouts"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

type layoutsInMemory map[string][]dashboardlayouts.Widget

func (l layoutsInMemory) HasTable(context.Context) (bool, error) { return true, nil }

func (l layoutsInMemory) Get(_ context.Context, user, scope, dashboard string) ([]dashboardlayouts.Widget, bool, error) {
	widgets, ok := l[user+" "+scope+" "+dashboard]
	return widgets, ok, nil
}

func (l layoutsInMemory) Put(_ context.Context, user, scope, dashboard string, widgets []dashboardlayouts.Widget) error {
	l[user+" "+scope+" "+dashboard] = widgets
	return nil
}

func (l layoutsInMemory) Delete(_ context.Context, user, scope, dashboard string) error {
	delete(l, user+" "+scope+" "+dashboard)
	return nil
}

// It counts what it runs.
type visitors struct{ runs *int }

func (v visitors) Content(context.Context, *widgets.Context[staffer, struct{}]) (*widgets.StatsOverview, error) {
	*v.runs++
	return widgets.NewStatsOverview(widgets.NewStat("Visitors", 40)), nil
}

type payroll struct{}

func (payroll) Content(context.Context, *widgets.Context[staffer, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(widgets.NewStat("Payroll", 9)), nil
}

func isFirst() auth.Ability[staffer] {
	return func(_ context.Context, user *staffer) error {
		if user.ID != 1 {
			return auth.Deny("The first alone.")
		}
		return nil
	}
}

func anyStaffer() auth.Ability[staffer] {
	return func(context.Context, *staffer) error { return nil }
}

func arrangedPanel(t *testing.T, store halogen.DashboardLayoutStore, runs *int) func(id int64) *webtest.Client {
	t.Helper()
	of := halogen.For[staffer]()
	reports := of.NewDashboard[struct{}]("reports").Title("Reports").VisibleFor(func() auth.Ability[staffer] {
		return func(_ context.Context, user *staffer) error {
			if user.ID > 2 {
				return auth.Deny("Not theirs.")
			}
			return nil
		}
	}).Widgets(widgets.New(visitors{runs}), widgets.New(payroll{}).VisibleFor(isFirst), widgets.New(figures{}).HiddenByDefault())
	panel := halogen.NewPanel("admin", anyStaffer).DashboardLayouts(store).Dashboards(
		of.NewDashboard[struct{}]("").Widgets(widgets.New(figures{})),
		reports,
		of.NewDashboard[struct{}]("desk").Title("Desk").WithoutLayouts().Widgets(widgets.New(figures{})),
	).Widgets(widgets.New(visitors{runs}))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel.Renderer(halogentest.NewFixtureRenderer())}})

	return func(id int64) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: id}) }).WithoutRedirects()
	}
}

func assertArranged(t *testing.T, user *webtest.Client, path string, shown, offered []string, isCustomized bool) {
	t.Helper()
	declared := user.Get(path).AssertOK().Prop[schema.Dashboard]("dashboard")
	names := func(widgets []schema.Widget) []string {
		listed := []string{}
		for _, widget := range widgets {
			listed = append(listed, widget.Name)
		}
		return listed
	}
	if declared.Layout == nil {
		t.Fatalf("%s has no layout", path)
	}
	if got, hidden := names(declared.Widgets), names(declared.Layout.Hidden); !slices.Equal(got, shown) || !slices.Equal(hidden, offered) {
		t.Errorf("%s shows %v and offers %v, not %v and %v", path, got, hidden, shown, offered)
	}
	if got := declared.Layout.IsCustomized != nil; got != isCustomized {
		t.Errorf("%s is customized: %t, not %t", path, got, isCustomized)
	}
	if want := path + "/layout"; declared.Layout.URL != want {
		t.Errorf("a layout of %s goes to %s, not %s", path, declared.Layout.URL, want)
	}
}

func layout(shown []string, hidden ...string) map[string]any {
	listed := make([]map[string]any, len(shown))
	for i, widget := range shown {
		name, span, _ := strings.Cut(widget, ":")
		listed[i] = map[string]any{"name": name}
		if columns, err := strconv.Atoi(span); err == nil {
			listed[i]["columnSpan"] = columns
		} else if span != "" {
			listed[i]["columnSpan"] = span
		}
	}

	return map[string]any{"widgets": listed, "hidden": slices.Concat([]string{}, hidden)}
}

func TestAUserArrangesADashboardUntilTheyResetIt(t *testing.T) {
	store := layoutsInMemory{}
	staff := arrangedPanel(t, store, new(int))
	ada, bob := staff(1).From("/admin/reports"), staff(2).From("/admin/reports")
	assertArranged(t, ada, "/admin", []string{"figures", "visitors"}, []string{}, false)
	assertArranged(t, ada, "/admin/reports", []string{"visitors", "payroll"}, []string{"figures"}, false)

	ada.PutJSON("/admin/reports/layout", layout([]string{"figures:full", "payroll", "gone"}, "visitors")).AssertRedirect("/admin/reports")
	assertArranged(t, ada, "/admin/reports", []string{"figures", "payroll"}, []string{"visitors"}, true)
	assertArranged(t, ada, "/admin", []string{"figures", "visitors"}, []string{}, false)
	ada.Get("/admin/reports").AssertProp("dashboard.widgets.0.columnSpan", map[string]any{"default": "full"})
	assertArranged(t, bob, "/admin/reports", []string{"visitors"}, []string{"figures"}, false)

	// A tab that names no width keeps the one before.
	ada.PutJSON("/admin/reports/layout", layout([]string{"payroll:2", "figures"}, "visitors")).AssertRedirect("/admin/reports")
	full := schema.ColumnSpanFull
	two := schema.NewColumnSpan(2)
	want := []dashboardlayouts.Widget{{Name: "payroll", ColumnSpan: &two}, {Name: "figures", ColumnSpan: &full}, {Name: "visitors", Hidden: true}}
	if kept := store["1 /admin reports"]; !slices.EqualFunc(kept, want, func(a, b dashboardlayouts.Widget) bool {
		return a.Name == b.Name && a.Hidden == b.Hidden && (a.ColumnSpan == nil) == (b.ColumnSpan == nil) && (a.ColumnSpan == nil || *a.ColumnSpan == *b.ColumnSpan)
	}) {
		t.Errorf("the store keeps %+v of %+v", kept, store)
	}

	bob.Delete("/admin/reports/layout").AssertRedirect("/admin/reports")
	assertArranged(t, ada, "/admin/reports", []string{"payroll", "figures"}, []string{"visitors"}, true)
	ada.Delete("/admin/reports/layout").AssertRedirect("/admin/reports")
	assertArranged(t, ada, "/admin/reports", []string{"visitors", "payroll"}, []string{"figures"}, false)
}

func TestADashboardNeitherTellsNorLosesAWidgetThatTheUserMayNotSee(t *testing.T) {
	store := layoutsInMemory{"2 /admin reports": {{Name: "payroll"}, {Name: "visitors"}}}
	bob := arrangedPanel(t, store, new(int))(2)
	assertArranged(t, bob, "/admin/reports", []string{"visitors"}, []string{"figures"}, true)

	bob.PutJSON("/admin/reports/layout", layout([]string{"visitors", "figures", "payroll", "gone"})).AssertStatus(http.StatusFound)
	names := []string{}
	for _, widget := range store["2 /admin reports"] {
		names = append(names, widget.Name)
	}
	if want := []string{"payroll", "visitors", "figures"}; !slices.Equal(names, want) {
		t.Errorf("the store keeps %v, not %v", names, want)
	}
}

func TestADashboardRunsNoWidgetThatItDoesNotShowOrAnAskLeavesOut(t *testing.T) {
	runs := 0
	store := layoutsInMemory{}
	ada := arrangedPanel(t, store, &runs)(1)
	page := ada.Get("/admin/reports").AssertOK()
	page.ReloadOnly("dashboard").AssertOK()
	if runs != 0 {
		t.Errorf("the dashboard's schema ran the visitors %d times", runs)
	}
	page.ReloadOnly("widget:visitors").AssertOK().AssertPropCount("widget:visitors.stats", 1)
	if runs != 1 {
		t.Errorf("the visitors ran %d times, not once", runs)
	}

	store["1 /admin reports"] = []dashboardlayouts.Widget{{Name: "payroll"}, {Name: "visitors", Hidden: true}}
	ada.Get("/admin/reports").AssertOK().ReloadOnly("widget:visitors").AssertOK().AssertPropMissing("widget:visitors")
	if runs != 1 {
		t.Errorf("a removed widget ran")
	}
}

func TestADashboardRefusesWhatIsNoLayout(t *testing.T) {
	store := layoutsInMemory{}
	ada := arrangedPanel(t, store, new(int))(1)
	many := make([]string, 201)
	for i := range many {
		many[i] = strconv.Itoa(i)
	}
	for name, sent := range map[string]any{
		"nothing":                 map[string]any{},
		"no hidden":               map[string]any{"widgets": []any{}},
		"a widget without a name": map[string]any{"widgets": []any{map[string]any{"columnSpan": 1}}, "hidden": []any{}},
		"no list":                 map[string]any{"widgets": map[string]any{"a": map[string]any{"name": "figures"}}, "hidden": []any{}},
		"a width of none":         layout([]string{"figures:0"}),
		"a width over the widest": layout([]string{"figures:256"}),
		"a width of another kind": layout([]string{"figures:half"}),
		"a name twice":            layout([]string{"figures", "figures"}),
		"a name shown and hidden": layout([]string{"figures"}, "figures"),
		"a name hidden twice":     layout(nil, "figures", "figures"),
		"too many":                layout(nil, many...),
	} {
		t.Run(name, func(t *testing.T) {
			ada.PutJSON("/admin/reports/layout", sent).AssertStatus(http.StatusUnprocessableEntity)
			if len(store) > 0 {
				t.Errorf("the store keeps %v", store)
			}
		})
	}
}

func TestADashboardTakesNoLayoutWithoutOneOrFromThoseWhoCannotOpenIt(t *testing.T) {
	store := layoutsInMemory{}
	staff := arrangedPanel(t, store, new(int))
	staff(1).Get("/admin/desk").AssertOK().AssertPropMissing("dashboard.layout")
	staff(1).PutJSON("/admin/desk/layout", layout(nil)).AssertStatus(http.StatusNotFound)
	staff(3).PutJSON("/admin/reports/layout", layout(nil)).AssertForbidden()
	staff(3).Delete("/admin/reports/layout").AssertForbidden()
	if len(store) > 0 {
		t.Errorf("the store keeps %v", store)
	}
}

func TestAWidgetIsHiddenByDefaultOnlyWhereAUserCanAddIt(t *testing.T) {
	hidden := func() *widgets.Item { return widgets.New(tally{}).HiddenByDefault() }
	posts := panels.NewResource[post]().Policy(open[post]()).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		HeaderWidgets(hidden())
	home := func() *halogen.Dashboard[user, struct{}] { return panels.NewDashboard[struct{}]("") }

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(posts).Dashboards(home().Widgets(hidden())))
	for _, want := range []string{
		"its widget tally is HiddenByDefault, and nobody can add it there: leave that to a dashboard",
		"its widget tally is HiddenByDefault, and nobody can add it there: leave that to a dashboard with layouts, in a panel with DashboardLayouts",
	} {
		if !strings.Contains(message, want+"\n") && !strings.HasSuffix(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
	optedOut := boot(t, halogen.NewPanel("admin", everyone).DashboardLayouts(layoutsInMemory{}).Dashboards(home().WithoutLayouts()).Widgets(hidden()))
	if !strings.Contains(optedOut, "leave that to a dashboard with layouts") {
		t.Errorf("the boot error doesn't refuse the panel's widget on a dashboard without layouts:\n%s", optedOut)
	}
	if message := boot(t, halogen.NewPanel("admin", everyone).DashboardLayouts(layoutsInMemory{})); !strings.Contains(message, "the admin panel has DashboardLayouts and no dashboard to arrange") {
		t.Errorf("the boot error doesn't ask for a dashboard:\n%s", message)
	}
}
