package parity

import (
	"encoding/json/v2"
	"maps"
	"testing"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"widgets/chart-widgets": chartWidgets,
		"widgets/dashboards":    dashboards,
	})
}

// shownWidget is a widget as a case's page shows it: its name, its
// component and its heading, with its data.
type shownWidget struct {
	name, component, heading string
	data                     any
}

// widgetsCase is a case of a page of widgets, which shows widgets.
func widgetsCase(name string, shown []shownWidget, expect ...any) map[string]any {
	listed := make([]any, 0, len(shown))
	data := map[string]any{}
	for _, widget := range shown {
		listed = append(listed, map[string]any{"name": widget.name, "component": widget.component, "heading": widget.heading})
		data[widget.name] = widget.data
	}

	return map[string]any{"name": name, "widgets": listed, "data": data, "expect": expect}
}

// hook is what a case expects of an element that carries the renderer
// contract's hook, with text as its whole text.
func hook(hook, text string) map[string]any { return map[string]any{"hook": hook, "text": text} }

// roleNamedWith is what a case expects of an element of role, named in the
// panel's own words, by its message's key and replacements.
func roleNamedWith(role, message string, replace map[string]any) map[string]any {
	return map[string]any{"role": role, "name": map[string]any{"message": message, "replace": replace}}
}

// window is a chart's filter in the corpus: the window of the trend that it
// shows.
type window string

const (
	windowQuarter window = "quarter"
	windowYear    window = "year"
)

func (w window) Label() string {
	return map[window]string{windowQuarter: "Last 12 weeks", windowYear: "This year"}[w]
}

// week is the week of a trend that starts on Monday day of November 2026.
func week(day int, aggregate float64, partial bool) widgets.TrendValue {
	return widgets.TrendValue{Start: time.Date(2026, time.November, day, 0, 0, 0, 0, time.UTC), Interval: schema.IntervalWeek, Aggregate: aggregate, Partial: partial}
}

func chartWidgets(testing.TB) []any {
	weekly := widgets.NewBarChart().
		Trend("News", []widgets.TrendValue{week(23, 3, false), week(30, 5, true)}).
		Dataset(widgets.NewDataset("Tutorials", 1, 2).Color(schema.ColorInfo)).
		Stacked().
		MaxHeight(240).
		Collapsible().
		Curve(schema.CurveSmooth).
		Filter(windowQuarter, windowQuarter, windowYear)
	sections := []widgets.PartitionValue{{Label: "News", Aggregate: 8}, {Label: "Tutorials", Aggregate: 3}}
	empty := widgets.NewLineChart().EmptyState(widgets.NewEmptyState("No subscribers yet").
		Description("Readers who subscribe show here.").
		Action("Add a subscriber", "/admin/subscribers/create"))
	stats := widgets.NewStatsOverview(
		widgets.NewStat("Published", 112).
			Icon("newspaper").
			URL("/admin/posts?tab=published").
			Description("In the last 30 days").
			Color(schema.ColorSuccess).
			DescriptionColor(schema.ColorGray).
			ChartColor(schema.ColorInfo).
			Chart(3, 5, 4, 8),
		widgets.NewStat("Pending comments", 4),
	)

	return []any{
		widgetsCase("A weekly trend stacked by section, with its filter and its collapse, and its week in progress",
			[]shownWidget{{"posts-per-week", "ChartWidget", "Posts per week", weekly.Schema()}},
			hook("data-halogen-chart-labels", "Nov 23"),
			hook("data-halogen-chart-labels", "Nov 30"),
			roleNamedWith("combobox", "widgets.chart.filter", map[string]any{"heading": "Posts per week"}),
			roleNamedWith("button", "widgets.chart.collapse", map[string]any{"heading": "Posts per week"}),
		),
		widgetsCase("A partition as a polar area, a radar, and a bubble chart",
			[]shownWidget{
				{"posts-by-section", "ChartWidget", "Posts by section", widgets.NewPolarAreaChart().Partition("Posts", sections).Schema()},
				{"reading", "ChartWidget", "Reading by section", widgets.NewRadarChart().
					Labels("News", "Tutorials", "Opinion").
					Dataset(widgets.NewDataset("Views", 120, 80, 40)).
					Schema()},
				{"talks", "ChartWidget", "Talks by length and audience", widgets.NewBubbleChart().
					Dataset(widgets.NewBubblesDataset("Talks", [3]float64{20, 40, 3}, [3]float64{45, 90, 5})).
					Schema()},
			},
			text("Posts by section"), text("Reading by section"), text("Talks by length and audience"),
		),
		widgetsCase("A chart without values, which shows its empty state and its action",
			[]shownWidget{{"audience-growth", "ChartWidget", "Audience growth", empty.Schema()}},
			text("No subscribers yet"), role("link", "Add a subscriber"),
		),
		widgetsCase("Stats with an icon, a link to the records they count, colors and a sparkline",
			[]shownWidget{{"posts-overview", "StatsOverviewWidget", "Posts", stats.Schema()}},
			text("Published"), text("112"), map[string]any{"role": "link"}, text("Pending comments"),
		),
	}
}

// newsroomFilters is what a dashboard's widgets read: the section whose
// posts they count, every section unless set.
type newsroomFilters struct {
	Section *string `json:"section"`
}

// section is the sections that a dashboard's filter offers.
func section(f *newsroomFilters) *form.Form {
	return form.New(form.NewSelect(&f.Section).
		Label("Section").
		Options(form.Option("news", "News"), form.Option("tutorials", "Tutorials")))
}

// dashboardCase is a case of a dashboard's page: its schema as its builder
// declares it, at url, with the widgets that the page shows and their data.
func dashboardCase(t testing.TB, name string, dashboard *halogen.Dashboard[staff, newsroomFilters], url string, shown []shownWidget, expect ...any) map[string]any {
	t.Helper()
	declared, err := dashboard.Declared(t.Context())
	if err != nil {
		t.Fatal(err)
	}
	declared.URL = url
	page := widgetsCase(name, shown, expect...)
	data, err := json.Marshal(declared)
	if err != nil {
		t.Fatal(err)
	}
	encoded := map[string]any{}
	if err := json.Unmarshal(data, &encoded); err != nil {
		t.Fatal(err)
	}
	encoded["widgets"] = page["widgets"]

	return map[string]any{"name": name, "dashboard": encoded, "data": page["data"], "expect": expect}
}

func dashboards(t testing.TB) []any {
	newsroom := halogen.NewDashboard[staff, newsroomFilters]("").
		Title("Newsroom").
		Columns(3).
		Filters(section)
	desk := halogen.NewDashboard[staff, newsroomFilters]("desk").
		Title("Desk").
		PersistFilters().
		FiltersInModal().
		Filters(section)

	return []any{
		dashboardCase(t, "A home dashboard of three columns, whose section filter sits above its widgets", newsroom, "/admin",
			[]shownWidget{{"posts-overview", "StatsOverviewWidget", "Posts", widgets.NewStatsOverview(widgets.NewStat("Published", 112)).Schema()}},
			role("heading", "Newsroom"), role("combobox", "Section"), text("Published"), text("112"),
		),
		dashboardCase(t, "A dashboard at a slug of its own, whose filters open from its header and which keeps them", desk, "/admin/desk",
			[]shownWidget{{"pending-comments", "StatsOverviewWidget", "Comments", widgets.NewStatsOverview(widgets.NewStat("Pending", 4)).Schema()}},
			role("heading", "Desk"), roleNamed("button", "table.filters.label"), text("Pending"), text("4"),
		),
	}
}
