package halogen_test

import (
	"context"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

// tally is a widget of the fixtures' users, which the tests place where a
// page refuses it.
type tally struct{}

func (tally) Content(context.Context, *widgets.Context[user, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(widgets.NewStat("Posts", 3)), nil
}

func TestAPanelRefusesAWidgetThatAPageShowsInItsHeaderAndItsFooter(t *testing.T) {
	posts := halogen.NewResource[post, user]().Policy(open[post]()).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		HeaderWidgets(widgets.New(tally{}).On(halogen.WidgetPageIndex, halogen.WidgetPageView)).
		FooterWidgets(widgets.New(tally{}).On(halogen.WidgetPageView))

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(posts))
	if !strings.Contains(message, "shows the tally widget in both its header and its footer on its View page") {
		t.Errorf("the boot error doesn't name the page that shows the widget twice:\n%s", message)
	}
}

func TestAPanelRefusesADashboardWithoutATitleAndAWidgetPlacedOnAResourcesPage(t *testing.T) {
	desk := halogen.NewDashboard[user, struct{}]("desk").Widgets(widgets.New(tally{}).On(halogen.WidgetPageIndex))

	message := boot(t, halogen.NewPanel("admin", everyone()).Dashboards(desk))
	for _, problem := range []string{
		"it is at desk and has no title",
		"its widget tally is placed on a resource's page with On",
	} {
		if !strings.Contains(message, problem) {
			t.Errorf("the boot error doesn't say %q:\n%s", problem, message)
		}
	}
}

func TestAPanelRefusesWidgetsWithoutAHomeDashboard(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).Widgets(widgets.New(tally{})))
	if !strings.Contains(message, "the admin panel's widgets show on its home dashboard, which it has none of") {
		t.Errorf("the boot error doesn't refuse the panel's widgets:\n%s", message)
	}
}

// count is another widget, which its Name calls tally, as the tally widget
// is.
type count struct{}

func (count) Name() string { return "tally" }

func (count) Content(context.Context, *widgets.Context[user, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(widgets.NewStat("Comments", 4)), nil
}

func TestAPanelRefusesTwoWidgetsOfOneNameAndAWidgetPlacedTwice(t *testing.T) {
	desk := halogen.NewDashboard[user, struct{}]("desk").Title("Desk").Widgets(widgets.New(tally{}), widgets.New(count{}))
	home := halogen.NewDashboard[user, struct{}]("").Widgets(widgets.New(tally{}), widgets.New(tally{}))

	message := boot(t, halogen.NewPanel("admin", everyone()).Dashboards(home, desk))
	for _, problem := range []string{
		"its widgets halogen_test.tally and halogen_test.count share the name tally: give one of them another with a Name method",
		"its widgets place the tally widget twice: place it once",
	} {
		if !strings.Contains(message, problem) {
			t.Errorf("the boot error doesn't say %q:\n%s", problem, message)
		}
	}
}

// tidy is another page action of the fixtures' users, which shares a key
// with sweep.
type tidy struct{ binding action.KeyBinding }

func (t tidy) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.KeyBindings(t.binding)
}

func (tidy) Authorize(context.Context, *user) error { return nil }

func (tidy) Handle(context.Context, *user, struct{}) (*action.Result, error) {
	return action.None(), nil
}

func TestADashboardRefusesHeaderActionsThatClashOrRepeat(t *testing.T) {
	p := action.NewKeyBinding(action.KeyP)
	desk := halogen.NewDashboard[user, struct{}]("desk").Title("Desk").HeaderActions(
		action.NewPageAction(sweep{p}),
		action.NewPageAction(tidy{p}),
		action.NewPageAction(sweep{action.NewKeyBinding(action.KeyK).Primary()}),
	)

	message := boot(t, halogen.NewPanel("admin", everyone()).Dashboards(desk))
	for _, problem := range []string{
		"its header's actions sweep and tidy both bind p: give each its own",
		"its header's sweep action binds mod+k, which opens the command palette: give it another key",
		"its header actions hold the sweep action twice: show it once",
	} {
		if !strings.Contains(message, problem) {
			t.Errorf("the boot error doesn't say %q:\n%s", problem, message)
		}
	}
}

func TestADashboardsColumnsFollowTheContainersSize(t *testing.T) {
	desk := halogen.NewDashboard[user, struct{}]("desk").Title("Desk").
		ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeMD, 2).From(schema.ContainerSize2XL, 3))

	declared, err := desk.Declared(context.Background())
	if err != nil {
		t.Fatal(err)
	}
	if want := schema.NewResponsive(1).From(schema.ContainerSizeMD, 2).From(schema.ContainerSize2XL, 3); !reflect.DeepEqual(declared.Columns, want) {
		t.Errorf("the dashboard lays out in %v columns, not %v", declared.Columns, want)
	}

	none := halogen.NewDashboard[user, struct{}]("none").Title("None").ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeXL, 0))
	if message := boot(t, halogen.NewPanel("admin", everyone()).Dashboards(none)); !strings.Contains(message, "its grid has 0 columns from xl: give ResponsiveColumns one or more at each size") {
		t.Errorf("the boot error doesn't refuse a size without columns:\n%s", message)
	}
}
