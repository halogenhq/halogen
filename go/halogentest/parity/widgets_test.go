package parity

import (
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
		"v1/chart-widgets.json": chartWidgets,
		"v1/dashboards.json":    dashboards,
	})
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

func chartWidgets(testing.TB) []halogentest.Parts {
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

	return []halogentest.Parts{
		{Data: map[string]any{"posts-per-week": weekly.Schema()}},
		{Data: map[string]any{
			"posts-by-section": widgets.NewPolarAreaChart().Partition("Posts", sections).Schema(),
			"reading": widgets.NewRadarChart().
				Labels("News", "Tutorials", "Opinion").
				Dataset(widgets.NewDataset("Views", 120, 80, 40)).
				Schema(),
			"talks": widgets.NewBubbleChart().
				Dataset(widgets.NewBubblesDataset("Talks", [3]float64{20, 40, 3}, [3]float64{45, 90, 5})).
				Schema(),
		}},
		{Data: map[string]any{"audience-growth": empty.Schema()}},
		{Data: map[string]any{"posts-overview": stats.Schema()}},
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

// dashboardOf returns dashboard's schema as a panel shows it at url, with the
// widgets that its page shows.
func dashboardOf(t testing.TB, dashboard *halogen.Dashboard[staff, newsroomFilters], url string, shown ...schema.Widget) *schema.Dashboard {
	t.Helper()
	declared, err := dashboard.Declared(t.Context())
	if err != nil {
		t.Fatal(err)
	}
	declared.URL, declared.Widgets = url, shown

	return &declared
}

func dashboards(t testing.TB) []halogentest.Parts {
	newsroom := halogen.NewDashboard[staff, newsroomFilters]("").
		Title("Newsroom").
		Columns(3).
		Filters(section)
	desk := halogen.NewDashboard[staff, newsroomFilters]("desk").
		Title("Desk").
		PersistFilters().
		FiltersInModal().
		Filters(section)

	return []halogentest.Parts{
		{
			Dashboard: dashboardOf(t, newsroom, "/admin", schema.Widget{Name: "posts-overview", Component: "StatsOverviewWidget", Heading: new("Posts")}),
			Data:      map[string]any{"posts-overview": widgets.NewStatsOverview(widgets.NewStat("Published", 112)).Schema()},
		},
		{
			Dashboard: dashboardOf(t, desk, "/admin/desk", schema.Widget{Name: "pending-comments", Component: "StatsOverviewWidget", Heading: new("Comments")}),
			Data:      map[string]any{"pending-comments": widgets.NewStatsOverview(widgets.NewStat("Pending", 4)).Schema()},
		},
	}
}
