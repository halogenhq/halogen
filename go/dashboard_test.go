package halogen_test

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"runtime"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

// The tests place it where a page refuses it.
type tally struct{}

func (tally) Content(context.Context, *widgets.Context[user, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(widgets.NewStat("Posts", 3)), nil
}

func TestAPanelRefusesAWidgetThatAPageShowsInItsHeaderAndItsFooter(t *testing.T) {
	posts := panels.NewResource[post]().Policy(open[post]()).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		HeaderWidgets(widgets.New(tally{}).On(widgets.PageIndex, widgets.PageView)).
		FooterWidgets(widgets.New(tally{}).On(widgets.PageView))

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(posts))
	if !strings.Contains(message, "shows the tally widget in both its header and its footer on its View page") {
		t.Errorf("the boot error doesn't name the page that shows the widget twice:\n%s", message)
	}
}

func TestAPanelRefusesADashboardWithoutATitleAndAWidgetPlacedOnAResourcesPage(t *testing.T) {
	desk := panels.NewDashboard[struct{}]("desk").Widgets(widgets.New(tally{}).On(widgets.PageIndex))

	message := boot(t, halogen.NewPanel("admin", everyone).Dashboards(desk))
	for _, problem := range []string{
		"it is at desk and has no title",
		"its widget tally is placed on a resource's page with On",
	} {
		if !strings.Contains(message, problem) {
			t.Errorf("the boot error doesn't say %q:\n%s", problem, message)
		}
	}
}

func TestAPanelWithoutAHomeDashboardBootsWithWidgets(t *testing.T) {
	halogentest.AssertPanelBoots(t, halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Widgets(widgets.New(tally{})))
}

// Its Name calls it tally, as the tally widget is.
type count struct{}

func (count) Name() string { return "tally" }

func (count) Content(context.Context, *widgets.Context[user, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(widgets.NewStat("Comments", 4)), nil
}

func TestAPanelRefusesTwoWidgetsOfOneNameAndAWidgetPlacedTwice(t *testing.T) {
	desk := panels.NewDashboard[struct{}]("desk").Title("Desk").Widgets(widgets.New(tally{}), widgets.New(count{}))
	home := panels.NewDashboard[struct{}]("").Widgets(widgets.New(tally{}), widgets.New(tally{}))

	message := boot(t, halogen.NewPanel("admin", everyone).Dashboards(home, desk))
	for _, problem := range []string{
		"its widgets halogen_test.tally and halogen_test.count share the name tally: give one of them another with a Name method",
		"its widgets place the tally widget twice: place it once",
	} {
		if !strings.Contains(message, problem) {
			t.Errorf("the boot error doesn't say %q:\n%s", problem, message)
		}
	}
}

// It shares a key with sweep.
type tidy struct{ binding action.KeyBinding }

func (t tidy) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.KeyBindings(t.binding)
}

func (tidy) Authorize(context.Context, *user) error { return nil }

func (tidy) Handle(context.Context, *user, struct{}) (*action.Result, error) {
	return action.None(), nil
}

// They take the assistant's key and the sidebar's.
type (
	ask  struct{ binding action.KeyBinding }
	fold struct{ binding action.KeyBinding }
)

func (a ask) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.KeyBindings(a.binding)
}

func (ask) Authorize(context.Context, *user) error { return nil }

func (ask) Handle(context.Context, *user, struct{}) (*action.Result, error) {
	return action.None(), nil
}

func (f fold) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.KeyBindings(f.binding)
}

func (fold) Authorize(context.Context, *user) error { return nil }

func (fold) Handle(context.Context, *user, struct{}) (*action.Result, error) {
	return action.None(), nil
}

func TestADashboardRefusesHeaderActionsThatClashOrRepeat(t *testing.T) {
	p := action.NewKeyBinding(action.KeyP)
	desk := panels.NewDashboard[struct{}]("desk").Title("Desk").HeaderActions(
		action.NewPageAction(sweep{p}),
		action.NewPageAction(tidy{p}),
		action.NewPageAction(sweep{action.NewKeyBinding(action.KeyK).Primary()}),
		action.NewPageAction(ask{action.NewKeyBinding(action.KeyJ).Primary()}),
		action.NewPageAction(fold{action.NewKeyBinding(action.KeyB).Primary()}),
	)

	message := boot(t, halogen.NewPanel("admin", everyone).Dashboards(desk))
	for _, problem := range []string{
		"its header's actions sweep and tidy both bind p: give each its own",
		"its header's sweep action binds mod+k, which opens the command palette: give it another key",
		"its header's ask action binds mod+j, which opens the assistant: give it another key",
		"its header's fold action binds mod+b, which shows or hides the sidebar: give it another key",
		"its header actions hold the sweep action twice: show it once",
	} {
		if !strings.Contains(message, problem) {
			t.Errorf("the boot error doesn't say %q:\n%s", problem, message)
		}
	}
}

func TestADashboardsColumnsFollowTheContainersSize(t *testing.T) {
	desk := panels.NewDashboard[struct{}]("desk").Title("Desk").
		ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeMD, 2).From(schema.ContainerSize2XL, 3))

	declared, err := desk.Declared(context.Background())
	if err != nil {
		t.Fatal(err)
	}
	if want := schema.NewResponsive(1).From(schema.ContainerSizeMD, 2).From(schema.ContainerSize2XL, 3); !reflect.DeepEqual(declared.Columns, want) {
		t.Errorf("the dashboard lays out in %v columns, not %v", declared.Columns, want)
	}

	none := panels.NewDashboard[struct{}]("none").Title("None").ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeXL, 0))
	if message := boot(t, halogen.NewPanel("admin", everyone).Dashboards(none)); !strings.Contains(message, "its grid has 0 columns from xl: give ResponsiveColumns 1 to 255 at each size") {
		t.Errorf("the boot error doesn't refuse a size without columns:\n%s", message)
	}
	wide := panels.NewDashboard[struct{}]("wide").Title("Wide").Columns(256)
	if message := boot(t, halogen.NewPanel("admin", everyone).Dashboards(wide)); !strings.Contains(message, "its grid has 256 columns") {
		t.Errorf("the boot error doesn't refuse too many columns:\n%s", message)
	}
}

type figures struct{}

func (figures) Content(context.Context, *widgets.Context[staffer, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(widgets.NewStat("Posts", 3)), nil
}

func homeClient(t *testing.T, panel *halogen.Panel[staffer], renderer *halogentest.FixtureRenderer) (*laraveltest.Client, *webtest.Client) {
	t.Helper()
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel.Renderer(renderer)}})

	return client, client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) })
}

type broken struct{}

func (broken) Content(context.Context, *widgets.Context[staffer, struct{}]) (*widgets.StatsOverview, error) {
	return nil, errors.New("no such column: views")
}

type fatalRecorder struct {
	testing.TB
	failure string
}

func (r *fatalRecorder) Helper() {}

func (r *fatalRecorder) Fatalf(format string, args ...any) {
	r.failure = fmt.Sprintf(format, args...)
	runtime.Goexit()
}

func TestAWidgetThatFailsSaysWhyInDebugModeAlone(t *testing.T) {
	for _, isDebug := range []bool{true, false} {
		reports := halogen.For[staffer]().NewDashboard[struct{}]("reports").Title("Reports").Widgets(widgets.New(broken{}))
		panel := halogen.NewPanel("admin", anyStaffer).Dashboards(reports).Renderer(halogentest.NewFixtureRenderer())
		member := laraveltest.New(t, laravel.Options{
			Packages:  []laravel.Package{panel},
			Configure: func(cfg *config.Config, _ *config.Env) { cfg.App.Debug = isDebug },
		}).ActingAs(&staffer{ID: 1})

		shown := member.Get("/admin/reports").AssertOK()
		page := shown.ReloadOnly("widget:broken").AssertOK()
		if isDebug {
			page.AssertProp("widget:broken", map[string]any{"widgetError": "no such column: views"})
			recorded := &fatalRecorder{TB: t}
			done := make(chan struct{})
			go func() {
				defer close(done)
				halogentest.StatsOverviewData[broken](recorded, shown)
			}()
			<-done
			if want := "expected the broken widget's data, but it failed: no such column: views"; recorded.failure != want {
				t.Errorf("a test that reads the widget fails with %q, not %q", recorded.failure, want)
			}
		} else {
			page.AssertPropMissing("widget:broken")
			if strings.Contains(page.Body, "no such column") {
				t.Errorf("the page tells the error:\n%s", page.Body)
			}
		}
	}
}

func TestAPanelWhoseHomeIsAnotherPageLeadsThereAndItsLogoToo(t *testing.T) {
	reports := halogen.For[staffer]().NewDashboard[struct{}]("reports").Title("Reports").Widgets(widgets.New(figures{}))
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Dashboards(reports).HomeURL("/admin/reports")
	client, member := homeClient(t, panel, halogentest.NewFixtureRenderer())

	member.Get("/admin").AssertRedirect("/admin/reports")
	member.Get("/admin/reports").AssertOK().AssertInertia("Halogen/Dashboard").
		AssertProp("panel.homeUrl", "/admin/reports").
		AssertProp("dashboard.title", "Reports").
		AssertProp("dashboard.url", "/admin/reports").
		AssertProp("dashboard.widgets.0.name", "figures")
	client.Client.NewBrowser().Get("/admin/login").AssertOK().AssertProp("panel.homeUrl", "/admin/reports")
}

// It counts the files that it would remove.
type clean struct{}

func (clean) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.CountBadgeFunc(func(context.Context, *staffer) (*schema.NavigationBadge, error) {
		return &schema.NavigationBadge{Label: "7"}, nil
	})
}

func (clean) Authorize(context.Context, *staffer) error { return nil }

func (clean) Handle(context.Context, *staffer, struct{}) (*action.Result, error) {
	return action.None(), nil
}

func TestAHeadersBadgeLoadsAfterItsDashboard(t *testing.T) {
	reports := halogen.For[staffer]().NewDashboard[struct{}]("reports").Title("Reports").Widgets(widgets.New(figures{})).HeaderActions(action.NewPageAction(clean{}))
	plain := halogen.For[staffer]().NewDashboard[struct{}]("plain").Title("Plain").Widgets(widgets.New(figures{}))
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Dashboards(reports, plain).HomeURL("/admin/reports")
	_, member := homeClient(t, panel, halogentest.NewFixtureRenderer())

	member.Get("/admin/reports").AssertOK().
		AssertProp("actionStates", map[string]any{"clean": map[string]any{}}).
		AssertPropMissing("actionBadges").
		AssertDeferredIn("default", "actionBadges").
		ReloadOnly("actionBadges").AssertProp("actionBadges", map[string]any{"clean": map[string]any{"label": "7"}})
	member.Get("/admin/plain").AssertOK().ReloadOnly("actionBadges").AssertPropMissing("actionBadges")
}

func TestAPanelsHomeIsNamedByItsDashboard(t *testing.T) {
	home := func() *halogen.Dashboard[staffer, struct{}] {
		return halogen.For[staffer]().NewDashboard[struct{}]("").Widgets(widgets.New(figures{}))
	}
	for name, test := range map[string]struct {
		dashboard *halogen.Dashboard[staffer, struct{}]
		want      any
	}{
		"its title":            {home().Title("Newsroom"), "Newsroom"},
		"its navigation label": {home().Title("Newsroom").NavigationLabel("Desk"), "Desk"},
		"the panel's words":    {home(), nil},
	} {
		t.Run(name, func(t *testing.T) {
			panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Dashboards(test.dashboard)
			client, member := homeClient(t, panel, halogentest.NewFixtureRenderer())

			page := member.Get("/admin").AssertOK()
			if test.want == nil {
				page.AssertPropMissing("panel.homeLabel")
			} else {
				page.AssertProp("panel.homeLabel", test.want)
			}
			client.Client.NewBrowser().Get("/admin/login").AssertOK().AssertPropMissing("panel.homeLabel")
		})
	}
}

func TestAPanelsHomeURLFuncBuildsTheHomeForTheMemberAlone(t *testing.T) {
	all := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	each := func(*post) auth.Ability[staffer] { return all() }
	posts := halogen.For[staffer]().NewResource[post]().
		Policy(halogen.Policy[post, staffer]{ViewAny: all, Create: all, Update: each, Delete: each}).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	panel := halogen.NewPanel("admin", all).Resources(posts).
		HomeURLFunc(func(ctx context.Context, _ *staffer) (string, error) { return posts.IndexURL(ctx) })
	client, member := homeClient(t, panel, halogentest.NewFixtureRenderer())

	member.Get("/admin").AssertRedirect("http://example.com/admin/posts")
	client.Client.NewBrowser().Get("/admin/login").AssertOK().AssertProp("panel.homeUrl", nil)
}

func TestAPanelRefusesAHomeDashboardBesideAHomeURL(t *testing.T) {
	home := panels.NewDashboard[struct{}]("").Widgets(widgets.New(tally{}))

	message := boot(t, halogen.NewPanel("admin", everyone).Dashboards(home).HomeURL("/admin/reports"))
	if want := "halogen: the admin panel has a home dashboard and a HomeURL, which both claim the panel's own path: give the dashboard a slug, or drop the HomeURL"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestTheHomeDashboardLeavesOutAWidgetThatThePanelAdds(t *testing.T) {
	home := panels.NewDashboard[struct{}]("").WithoutPanelWidgets("tally", "uptime")
	desk := panels.NewDashboard[struct{}]("desk").Title("Desk").WithoutPanelWidgets("tally")
	message := boot(t, halogen.NewPanel("admin", everyone).Dashboards(home, desk).Widgets(widgets.New(tally{})))
	for _, want := range []string{
		"the admin panel's home dashboard leaves out the widget uptime, which the panel's Widgets don't add",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
	if strings.Contains(message, "leaves out the widget tally") {
		t.Errorf("the home dashboard may leave out the panel's widget:\n%s", message)
	}
}
