package scenes

import (
	"context"
	"encoding/json/v2"
	"net/url"
	"os"
	"path/filepath"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	shop "shop/admin"
	shopwidgets "shop/admin/widgets"
	"shop/database/factories"
	plugins "shop/docs/extending/build-a-plugin/widgets"
	calendar "shop/docs/tables/calendar/admin"
	calendarwidgets "shop/docs/tables/calendar/widgets"
	planner "shop/docs/tables/planner/admin"
	plannerwidgets "shop/docs/tables/planner/widgets"
	charts "shop/docs/widgets/charts/widgets"
	headeraction "shop/docs/widgets/dashboards/actions"
	stock "shop/docs/widgets/dashboards/admin"
	dashboardcolumns "shop/docs/widgets/dashboards/columns"
	filteredreports "shop/docs/widgets/dashboards/filters/admin"
	tablewidgets "shop/docs/widgets/dashboards/widgets"
	toship "shop/docs/widgets/index/admin"
	heading "shop/docs/widgets/index/heading"
	stats "shop/docs/widgets/stats/widgets"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// A stats overview, which holds a sample's lone stat, or a chart.
var widgetScenes = map[string]func() any{
	"widgets/stats/2":                overviewOf(stats.Warehouses),
	"widgets/stats/4":                overview(stats.Carrier),
	"widgets/stats/9":                overview(stats.ShippingThisMonth),
	"widgets/stats/formatted-values": overviewOf(stats.Catalog),
	"widgets/stats/dates": overviewOf(func() *widgets.StatsOverview {
		return stats.Schedule(moment("2026-12-01T09:00:00Z"), moment("2026-12-23T15:30:00Z"))
	}),
	"widgets/stats/since":              overview(func() *widgets.Stat { return stats.LastOrder(moment("2026-12-19T08:45:00Z")) }),
	"widgets/stats/locale":             overview(stats.ShippingInGermany),
	"widgets/stats/target-colors":      overview(stats.ShelvesInUse),
	"widgets/stats/thresholds":         overview(stats.PackedToday),
	"widgets/stats/10":                 overview(stats.Customers),
	"widgets/stats/11":                 overview(stats.Returns),
	"widgets/stats/description-icon":   overview(stats.MoreOrders),
	"widgets/stats/description-values": overview(func() *widgets.Stat { return stats.OrdersToday(moment("2026-12-22T08:45:00Z")) }),
	"widgets/stats/sparkline":          overview(stats.WeekOfOrders),
	"widgets/stats/empty-state":        overviewOf(stats.NoOrders),
	"widgets/stats/13":                 overview(stats.RisingReturns),
	"widgets/stats/14":                 overview(stats.Pending),
	"widgets/charts/2":                 chart(charts.OrdersPerDay),
	"widgets/charts/4":                 chart(charts.PricesAndSales),
	"widgets/charts/5":                 chart(charts.OrdersAndReturns),
	"widgets/charts/9":                 chart(charts.Dollars),
	"widgets/charts/10":                chart(charts.Short),
	"widgets/charts/11":                chart(charts.NothingSold),
	"widgets/charts/area":              chart(charts.OrdersPerMonth),
	"widgets/charts/slices":            chart(charts.OrdersByMethod),
	"widgets/charts/polar-area":        chart(charts.MethodsCompared),
	"widgets/charts/radar":             chart(charts.Ratings),
	"widgets/charts/bubbles":           chart(charts.Categories),
	"widgets/charts/stacked":           chart(charts.ShippingMethods),
	"widgets/charts/horizontal":        chart(charts.BestSellers),
	"widgets/charts/curve":             chart(charts.Visitors),
	"widgets/charts/locale":            chart(charts.GermanRevenue),
	"widgets/charts/collapsible":       chart(charts.FoldedOrders),

	// A trend's labels follow the clock, so these draw the buckets that their
	// scenes hold as the samples draw the query's.
	"widgets/charts/1": func() any {
		return widgets.NewAreaChart().
			Trend("Revenue", buckets("widgets/charts/1", schema.IntervalWeek)[0]).
			Curve(schema.CurveSmooth).
			YAxis(schema.NumberFormat{Currency: new("USD"), DecimalPlaces: new(0)}).
			Schema(context.Background())
	},
	"widgets/charts/6": func() any {
		return widgets.NewBarChart().
			Trend("New customers", buckets("widgets/charts/6", schema.IntervalMonth)[0]).
			Schema(context.Background())
	},
	"widgets/charts/7": func() any {
		weeks := buckets("widgets/charts/7", schema.IntervalWeek)

		return widgets.NewBarChart().Stacked().Trend("Germany", weeks[0]).Trend("France", weeks[1]).Schema(context.Background())
	},
	"widgets/charts/12": func() any {
		return widgets.NewLineChart().
			Trend("Revenue", buckets("widgets/charts/12", schema.IntervalWeek)[0]).
			Filter(charts.PeriodQuarter, charts.PeriodQuarter, charts.PeriodYear).
			Schema(context.Background())
	},
}

// The Rust scene draws a lone stat in an overview.
func overview(stat func() *widgets.Stat) func() any {
	return func() any { return widgets.NewStatsOverview(stat()).Schema(context.Background()) }
}

func overviewOf(build func() *widgets.StatsOverview) func() any {
	return func() any { return build().Schema(context.Background()) }
}

func chart(build func() *widgets.Chart) func() any {
	return func() any { return build().Schema(context.Background()) }
}

func moment(text string) time.Time {
	at, err := time.Parse(time.RFC3339, text)
	if err != nil {
		panic(err)
	}

	return at
}

// buckets are the trends that the scene of id draws, the last bucket of each
// still open.
func buckets(id string, interval schema.Interval) [][]widgets.TrendValue {
	var scene struct {
		Data struct {
			Preview schema.Chart `json:"preview"`
		} `json:"data"`
	}
	data, err := os.ReadFile(filepath.Join(previews, id+".json"))
	if err != nil {
		panic(err)
	}
	if err := json.Unmarshal(data, &scene); err != nil {
		panic(err)
	}
	drawn := scene.Data.Preview
	trends := make([][]widgets.TrendValue, len(drawn.Datasets))
	for i, dataset := range drawn.Datasets {
		for at, label := range drawn.Labels {
			trends[i] = append(trends[i], widgets.TrendValue{
				Start:     moment(label + "T00:00:00Z"),
				Interval:  interval,
				Aggregate: dataset.Data[at],
				Partial:   at == len(drawn.Labels)-1,
			})
		}
	}

	return trends
}

func TestEachPreviewedWidgetDrawsItsPreview(t *testing.T) {
	for id, build := range widgetScenes {
		t.Run(id, func(t *testing.T) {
			compare(t, "content", build(), previewOf(t, id))
		})
	}
}

func previewOf(t *testing.T, id string) any {
	t.Helper()
	var scene struct {
		Data struct {
			Preview any `json:"preview"`
		} `json:"data"`
	}
	read(t, filepath.Join(previews, id+".json"), &scene)

	return scene.Data.Preview
}

type noFilters = widgets.Context[models.User, struct{}]

// seeded is a widget that reads Shop's seed, whose figures don't follow the
// clock, and how a page that shows it gives its data.
type seeded struct {
	item *widgets.Item
	data func(t testing.TB, page *webtest.Response) any
}

var seededWidgetScenes = map[string]seeded{
	"widgets/index/write-a-widget-2":       {widgets.New(toship.OrdersToShip{}), overviewData[toship.OrdersToShip]},
	"widgets/index/write-a-widget-3":       {widgets.New(heading.OrdersToShip{}), overviewData[heading.OrdersToShip]},
	"widgets/dashboards/widgets-1":         {widgets.New(stock.StockLevels{}), overviewData[stock.StockLevels]},
	"extending/build-a-plugin/reference-9": {widgets.New(plugins.OutOfStock{}), overviewData[plugins.OutOfStock]},

	"widgets/stats/5":       lone(stats.CustomerCount),
	"widgets/stats/6":       several(stats.OrderSizes),
	"widgets/stats/7":       lone(stats.OutOfStock),
	"widgets/stats/8":       lone(stats.NewCustomers),
	"widgets/stats/ranges":  lone(stats.NewCustomersByRange),
	"widgets/stats/targets": lone(stats.MonthlyRevenue),
	"widgets/charts/3":      {widgets.New(shopwidgets.OrdersByStatus{}), chartData[shopwidgets.OrdersByStatus]},
	"widgets/charts/8":      {widgets.New(charts.UnitsByProduct{}), chartData[charts.UnitsByProduct]},
}

func overviewData[W any](t testing.TB, page *webtest.Response) any {
	t.Helper()

	return halogentest.StatsOverviewData[W](t, page)
}

func chartData[W any](t testing.TB, page *webtest.Response) any {
	t.Helper()

	return halogentest.ChartData[W](t, page)
}

// figures shows the stats of a sample that queries them.
type figures struct {
	stats func(ctx context.Context, c *noFilters) ([]*widgets.Stat, error)
}

func (f figures) Content(ctx context.Context, c *noFilters) (*widgets.StatsOverview, error) {
	stats, err := f.stats(ctx, c)

	return widgets.NewStatsOverview(stats...), err
}

func several(stats func(ctx context.Context, c *noFilters) ([]*widgets.Stat, error)) seeded {
	return seeded{widgets.New(figures{stats}), overviewData[figures]}
}

func lone(stat func(ctx context.Context, c *noFilters) (*widgets.Stat, error)) seeded {
	return several(func(ctx context.Context, c *noFilters) ([]*widgets.Stat, error) {
		figure, err := stat(ctx, c)

		return []*widgets.Stat{figure}, err
	})
}

func TestEachPreviewedWidgetOfTheSeedDrawsItsPreview(t *testing.T) {
	for id, sample := range seededWidgetScenes {
		t.Run(id, func(t *testing.T) {
			compare(t, "content", withoutHost(t, sample.data(t, shown(t, sample.item, ""))), previewOf(t, id))
		})
	}
}

// shown is the page of a dashboard of Shop's panel that shows an admin item,
// at the query string query.
func shown(t *testing.T, item *widgets.Item, query string) *webtest.Response {
	t.Helper()

	return visit(t, "/admin/preview?"+query, shop.Panel().Dashboards(panels.NewDashboard[struct{}]("preview").Title("Preview").Widgets(item)))
}

func visit(t *testing.T, url string, panel *halogen.Panel[models.User]) *webtest.Response {
	t.Helper()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{panel}
	}))
	admin := client.Create(factories.User)

	return client.ActingAs(&admin).Get(url).AssertOK()
}

// withoutHost gives data without the drawings of its icons, which the frame
// loads, and its links from the site's root.
func withoutHost(t *testing.T, data any) any {
	t.Helper()
	text, err := json.Marshal(data)
	if err != nil {
		t.Fatal(err)
	}
	var value map[string]any
	if err := json.Unmarshal(text, &value); err != nil {
		t.Fatal(err)
	}
	delete(value, "iconNodes")
	stats, _ := value["stats"].([]any)
	for _, stat := range stats {
		figure, _ := stat.(map[string]any)
		if link, ok := figure["url"].(string); ok {
			parsed, err := url.Parse(link)
			if err != nil {
				t.Fatal(err)
			}
			figure["url"] = parsed.RequestURI()
		}
	}

	return value
}

type (
	packing struct{}
	summary struct{}
	latest  struct{}
)

func (packing) Content(ctx context.Context, c *noFilters) (*widgets.TableWidget[models.Order], error) {
	return tablewidgets.OrdersToPack{}.Content(ctx, c)
}

func (summary) Content(context.Context, *noFilters) (*widgets.TableWidget[models.Order], error) {
	return tablewidgets.Summary(), nil
}

func (latest) Content(context.Context, *noFilters) (*widgets.TableWidget[models.Order], error) {
	return tablewidgets.Latest(), nil
}

// The records change with the clock, so the test compares the table that the
// widget asks for on its first page of ten: its columns, its query and
// whether it has a pager.
var tableWidgetScenes = map[string]struct {
	name string
	seeded
}{
	"widgets/dashboards/table-widgets-1": {"packing", seeded{widgets.New(packing{}), tableData[packing]}},
	"widgets/dashboards/table-widgets-2": {"summary", seeded{widgets.New(summary{}), tableData[summary]}},
	"widgets/dashboards/table-widgets-7": {"latest", seeded{widgets.New(latest{}), tableData[latest]}},
}

func tableData[W any](t testing.TB, page *webtest.Response) any {
	t.Helper()
	data := halogentest.TableWidgetData[W](t, page)

	return []any{data.Resource.Table.Columns, data.Query, data.Paginated}
}

func TestEachPreviewedTableWidgetDrawsItsPreview(t *testing.T) {
	for id, sample := range tableWidgetScenes {
		t.Run(id, func(t *testing.T) {
			var scene struct {
				Data struct {
					Preview struct {
						Resource struct {
							Table struct {
								Columns any `json:"columns"`
							} `json:"table"`
						} `json:"resource"`
						Query     any `json:"query"`
						Paginated any `json:"paginated"`
					} `json:"preview"`
				} `json:"data"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			drawn := scene.Data.Preview
			compare(t, "table", sample.data(t, shown(t, sample.item, sample.name+"%5Bpage%5D=1&"+sample.name+"%5Bper_page%5D=10")), []any{drawn.Resource.Table.Columns, drawn.Query, drawn.Paginated})
		})
	}
}

// The days of a calendar are today's unless the query names a date, so the test
// compares the calendar's columns, its settings and its view.
func TestThePreviewedCalendarWidgetDrawsItsPreview(t *testing.T) {
	var scene struct {
		Data struct {
			Preview struct {
				Resource struct {
					Table struct {
						Columns  any `json:"columns"`
						Calendar any `json:"calendar"`
					} `json:"table"`
				} `json:"resource"`
				Query struct {
					Calendar any `json:"calendar"`
				} `json:"query"`
			} `json:"preview"`
		} `json:"data"`
	}
	read(t, filepath.Join(previews, calendarWidget+".json"), &scene)
	page := visit(t, "/admin/preview", halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Dashboards(panels.NewDashboard[struct{}]("preview").Title("Preview").Widgets(widgets.New(calendarwidgets.Sales{}))).
		Resources(calendar.Products()))
	data := halogentest.TableWidgetData[calendarwidgets.Sales](t, page)
	drawn := scene.Data.Preview
	compare(t, "calendar", []any{data.Resource.Table.Columns, data.Resource.Table.Calendar, data.Query.Calendar}, []any{drawn.Resource.Table.Columns, drawn.Resource.Table.Calendar, drawn.Query.Calendar})
}

const calendarWidget = "tables/calendar/widget"

// A planner widget, as the calendar's. Its rows are categories, which need
// their resource.
func TestThePreviewedPlannerWidgetDrawsItsPreview(t *testing.T) {
	var scene struct {
		Data struct {
			Preview struct {
				Resource struct {
					Table struct {
						Columns any `json:"columns"`
						Planner any `json:"planner"`
					} `json:"table"`
				} `json:"resource"`
				Query struct {
					Planner any `json:"planner"`
				} `json:"query"`
			} `json:"preview"`
		} `json:"data"`
	}
	read(t, filepath.Join(previews, plannerWidget+".json"), &scene)
	page := visit(t, "/admin/preview", halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Dashboards(panels.NewDashboard[struct{}]("preview").Title("Preview").Widgets(widgets.New(plannerwidgets.SalesByCategory{}))).
		Resources(shop.Categories(), planner.Products()))
	data := halogentest.TableWidgetData[plannerwidgets.SalesByCategory](t, page)
	drawn := scene.Data.Preview
	compare(t, "planner", []any{data.Resource.Table.Columns, data.Resource.Table.Planner, data.Query.Planner}, []any{drawn.Resource.Table.Columns, drawn.Resource.Table.Planner, drawn.Query.Planner})
}

const plannerWidget = "tables/planner/widget"

// The dashboards, each on a panel that has no other.
var dashboardScenes = map[string]struct {
	dashboard func() halogen.DashboardPage[models.User]
	url       string
}{
	"widgets/dashboards/1":                {func() halogen.DashboardPage[models.User] { return shop.ShopDashboard() }, "/admin"},
	"widgets/dashboards/2":                {func() halogen.DashboardPage[models.User] { return dashboardcolumns.ShopDashboard() }, "/admin"},
	"widgets/dashboards/5":                {func() halogen.DashboardPage[models.User] { return filteredreports.ReportsDashboard() }, "/admin/reports"},
	"widgets/dashboards/filters-in-modal": {func() halogen.DashboardPage[models.User] { return filteredreports.RememberedReports() }, "/admin/reports"},
	"widgets/dashboards/8":                {func() halogen.DashboardPage[models.User] { return headeraction.ReportsDashboard() }, "/admin/reports"},
}

func TestEachPreviewedDashboardDrawsItsPreview(t *testing.T) {
	for id, sample := range dashboardScenes {
		t.Run(id, func(t *testing.T) {
			// A scene draws the page, or the actions of its header.
			var scene struct {
				Dashboard any `json:"dashboard"`
				Actions   any `json:"actions"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			page := visit(t, sample.url, shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).
				Renderer(react.New()).
				DatabaseNotifications(shop.Notifications).
				Dashboards(sample.dashboard()).
				Resources(shop.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags()))
			if scene.Dashboard == nil {
				compare(t, "actions", page.Prop[map[string]any]("dashboard")["headerActions"], scene.Actions)
				return
			}
			compare(t, "dashboard", page.Prop[any]("dashboard"), scene.Dashboard)
		})
	}
}
