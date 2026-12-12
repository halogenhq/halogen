package halogen_test

import (
	"context"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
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
