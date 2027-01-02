# Dashboards

Arrange widgets on your panel's home page and on pages of their own, with shared filters and actions.

## Introduction

A dashboard is a page of [widgets](index.md). Most panels have one as their home page, which your team sees after they sign in. This one shows the shop's figures above two charts:

```go title="admin/dashboard.go" preview="A dashboard with four stat cards above an area chart of revenue per week beside a doughnut of orders by status."
import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page: how the shop did over the last
// month.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}


```

You create a dashboard by passing its slug to `NewDashboard`. The `Widgets` method takes the widgets, and they appear in that order. An empty slug makes the dashboard the home page.

You may write a home page with a command. It also writes a widget that counts the records of your panel's first resources, so that the page isn't empty:

```sh
laravel make:halogen-dashboard Shop --home
```

The page is headed "Dashboard", unless you set another `Title`. Its item is always the first one in the menu, and every user sees it. The item has the same name as the page. To give it a shorter one, use `NavigationLabel`.

## Adding another dashboard

A panel may have as many dashboards as you need. Give each of the others a slug, which becomes its address, and a title. The same command writes one if you leave out `--home`. In this example, the reports are at `/admin/reports`, and only admins may open them:

```go title="admin/reports.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ReadReports lets the admins read the reports.
func ReadReports() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role != models.RoleAdmin {
			return auth.Deny("Only an admin reads the reports.")
		}

		return nil
	}
}

// ReportsDashboard is the shop's results, for the admins who run it.
func ReportsDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("reports").
		Title("Reports").
		NavigationLabel("Sales reports").
		NavigationIcon(schema.IconChartLine).
		NavigationGroup("Sales").
		NavigationSort(3).
		VisibleFor(ReadReports).
		Widgets(
			halogenwidgets.New(widgets.RevenuePerWeek{}),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

```

The command registers the dashboard on your panel. If you wrote the file yourself, add it:

```go title="admin/panel.go"

// Dashboards adds the home page and the reports to the panel.
func Dashboards(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.Dashboards(ShopDashboard(), ReportsDashboard())
}

```

If a dashboard with a slug has no title, the panel refuses to start. A title may also be a label from your [translations](../panels/languages.md).

By default, everyone who may open the panel may open its dashboards. The `VisibleFor` method narrows that. Other users get no link in the menu, and the address answers with a 403 page.

### Changing the menu item

A dashboard with a slug gets its own item in the menu, named after its title. You may change this item, as the reports above do:

- `NavigationLabel` sets another name for the item.
- `NavigationIcon` sets its icon.
- `NavigationGroup` puts it in a [group](../panels/navigation.md#declare-navigation-groups).
- `NavigationSort` sets its position, lowest first.

To leave the item out, call `WithoutNavigation`. The page keeps its address, so you may still link to it.

To build that link, call `ReportsDashboard().URL(ctx)` while you handle a request of the same panel. From anywhere else, pass the panel to `URLIn(ctx, panel)`. Both return an error if they can't build the address.

If the dashboard belongs with other pages, you may add it to a [cluster](../panels/navigation.md#clusters) using `Cluster`. Its address and its menu item then move into the cluster, so leave the group out. The home page can't be in a cluster.

### Opening another page first

You don't need a home dashboard. If your team starts with the orders, you may send them there instead:

```go title="admin/panel.go"
import (
	"context"

	"halogenhq.dev/halogen"

	"shop/models"
)

// OrdersHome sends the panel's home visits to the orders list.
func OrdersHome(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.HomeURLFunc(func(ctx context.Context, _ *models.User) (string, error) {
		return Orders().IndexURL(ctx)
	})
}

```

`HomeURLFunc` receives the user, so different people may start on different pages. In a panel with tenants, the address belongs to the current tenant.

If the address is fixed, such as another website, pass it to `HomeURL`. A panel can't have both a home dashboard and a home address.

### The page you get without a dashboard

If a panel has neither a home dashboard nor a home address, Halogen draws the first page itself. It follows what the panel has and what the user may open:

- **Recently opened** lists up to five records that the user opened last in this browser, with the time. A record shows only while its resource is in the menu. Each panel has its own list, and so does each tenant.
- Each page of the menu has a card, under its group and in the menu's order. A card also has a **New** button if the user may create a record there.

The page counts no records, so it costs no query of its own.

While a panel has no resource and no page of its own, the page shows the commands that write the first one and a dashboard, and the file that decides who can log in. The guide appears in every environment, and goes away once you register a resource or a page. The profile and a tenant's own pages don't count.

If a policy hides a resource from you, its card is missing. In debug mode, the page names each such resource and the policy's method to check. It doesn't name a resource that you left out of the menu, or any resource if you [build the menu yourself](../panels/navigation.md#building-the-menu-for-each-user). Without debug mode, the server sends neither.

## Arranging the widgets

Stats and tables take the whole row. Charts and custom widgets share a row: two from `42rem`, and up to three from `64rem`. Halogen divides them so that every row is full. Of five charts, two share the first row and three the second, and four make two rows of two. The widths are those of the page beside the sidebar, not of the window.

You may set the number of columns yourself using the `Columns` or `ResponsiveColumns` method, and the width of a widget using `ColumnSpan`. In this example, the revenue takes two of three columns:

```go title="admin/dashboard.go" preview="A dashboard whose revenue chart is twice as wide as the doughnut of orders by status beside it."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page, one column wide until its
// container is lg, then three, two of which the revenue takes.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeLG, 3)).
		Widgets(
			halogenwidgets.New(widgets.RevenuePerWeek{}).ColumnSpan(2),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

```

Pass a number to `Columns`, such as `3`, for the most columns that the grid may have. Halogen uses fewer when they don't fit, because each column stays at least 14rem wide.

With a number of your own, each widget keeps its column, and only a widget alone in its row fills it.

For exact control, give a number for each size, as in this example, which has one column until there is room for three. The sizes measure the grid itself, not the screen.

### Changing the width with the screen

You may do the same with the width of a widget using the `ResponsiveColumnSpan` method. In this example, the grid has four columns. The revenue takes the whole row until the grid is wide, then three columns. The order statuses don't appear on small screens at all:

```go title="admin/dashboard.go"

// WideDashboard is the panel's home page, whose revenue takes the row until
// there is room for three columns of it, and which leaves the statuses out of
// narrow screens.
func WideDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Columns(4).
		Widgets(
			halogenwidgets.New(widgets.RevenuePerWeek{}).ResponsiveColumnSpan(
				schema.NewResponsive(schema.ColumnSpanFull).From(schema.ContainerSize4XL, schema.NewColumnSpan(3)),
			),
			halogenwidgets.New(widgets.OrdersByStatus{}).VisibleFrom(schema.ContainerSizeMD),
		)
}

```

:::warning
The `VisibleFrom` method only hides the widget from view, and stats and tables still load their data. To keep figures from a user, use `VisibleFor` instead.
:::

To take the whole row at every size, use the `ColumnSpanFull` method.

## Sharing filters between widgets

If several widgets answer the same question, you may put one set of filters above them. First, write a type for the values. In this example, the team may choose the days and a category. Without a choice, the days end today in the user's [time zone](../panels/languages.md#time-zones):

```go title="admin/widgets/report_filters.go"
import (
	"context"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"

	"shop/models"
)

// ReportFilters is what the reports count, from the query string, as
// filters[from]=2026-11-01.
type ReportFilters struct {
	// From is the first day: 29 days before the last, unless set.
	From *date.Date `json:"from"`
	// To is the last day: today, unless set.
	To *date.Date `json:"to"`
	// CategoryID is the category whose products the stock figures count:
	// every category, unless set.
	CategoryID *int64           `json:"category_id"`
	Category   *models.Category `json:"category,omitzero" model:"belongs_to"`
}

// Days returns the days that the filters name, or else the last 30.
func (f *ReportFilters) Days(ctx context.Context) (date.Date, date.Date) {
	to := date.TodayIn(ctx, i18n.Timezone(ctx))
	if f.To != nil {
		to = *f.To
	}
	from := to.AddDays(-29)
	if f.From != nil {
		from = *f.From
		if to.Before(from) {
			from = to
		}
	}

	return from, to
}

```

Then, build the form in the `Filters` method of the dashboard:

```go title="admin/reports.go" preview="A Reports dashboard with a Days range and a Category select above a bar chart of revenue per day and two stat cards."

// ReportsDashboard is the shop's results over the days and the category
// that its filters choose.
func ReportsDashboard() *halogen.Dashboard[models.User, widgets.ReportFilters] {
	return panels.NewDashboard[widgets.ReportFilters]("reports").
		Title("Reports").
		VisibleFor(ReadReports).
		Filters(func(f *widgets.ReportFilters) *form.Form {
			return form.New(
				form.NewDateRangePicker(&f.From, &f.To).Label("Days"),
				form.NewSelect(&f.CategoryID).
					Relationship(&f.Category, &f.Category.Name).
					Label("Category").
					Placeholder("Every category"),
			).Columns(2)
		}).
		Widgets(
			halogenwidgets.New(widgets.DailyRevenue{}),
			halogenwidgets.New(widgets.StockLevels{}),
		)
}

```

You may use the same [fields](../forms/index.md) as in any other form. The category select reads another model, so register the resource of that model on the panel.

Finally, read the values in each widget:

```go title="admin/widgets/daily_revenue.go"
import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// DailyRevenue is the revenue of each day that the reports' filters name.
type DailyRevenue struct{}

func (DailyRevenue) Heading(context.Context, *widgets.Context[models.User, ReportFilters]) string {
	return "Revenue per day"
}

func (DailyRevenue) Content(ctx context.Context, c *widgets.Context[models.User, ReportFilters]) (*widgets.Chart, error) {
	from, to := c.Filters().Days(ctx)
	paid := c.Scope(model.Query[models.Order]()).WhereNe("status", models.OrderStatusCancelled)
	days, err := widgets.NewTrend(paid, func(o *models.Order) *time.Time { return &o.PlacedAt }).
		Per(schema.IntervalDay).
		Between(from, to).
		Sum(ctx, func(o *models.Order) *numeric.Decimal { return &o.Total })
	if err != nil {
		return nil, err
	}

	return widgets.NewBarChart().Trend("Revenue", days), nil
}

```

The other widget reads the category. If the user hasn't chosen one, it counts every product:

```go title="admin/widgets/stock_levels.go"
products := c.Scope(model.Query[models.Product]())
if id := c.Filters().CategoryID; id != nil {
	products = products.WhereEq("category_id", *id)
}
```

A widget names the filters in the type of its context. For a dashboard without filters, use `struct{}`. A widget with `struct{}` also works on a dashboard with filters, and ignores them.

When the user presses **Apply**, the widgets reload and the values go into the address, such as `filters[from]=2026-11-01`. Your team may share that link. If a value isn't valid, the field shows an error, and the widgets use their defaults.

Some features of a form need a record, so they don't work in filters. The panel refuses to start if a filter has:

- a `unique` rule
- a server function that runs when a field changes
- a form action
- a select that creates or edits options, or opens a table
- a condition that depends on itself, such as two fields that hide each other

File uploads don't work in filters either.

### Choosing a period

Instead of two dates, you may offer a few periods in a select, such as the last 7 or 30 days. The address holds the name of the period, so a saved link always covers the days up to today. First, write a type for the periods, and turn the choice into a first and a last day:

```go title="admin/widgets/sales_filters.go"
import (
	"context"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"
)

// Period is the days up to today that the dashboard covers.
type Period string

const (
	PeriodWeek    Period = "week"
	PeriodMonth   Period = "month"
	PeriodQuarter Period = "quarter"
)

func (p Period) Label() string {
	switch p {
	case PeriodWeek:
		return "Last 7 days"
	case PeriodQuarter:
		return "Last 90 days"
	default:
		return "Last 30 days"
	}
}

type SalesFilters struct {
	Period *Period `json:"period"`
}

// Days returns the first and the last day of the period: the last 30 days,
// unless set.
func (f *SalesFilters) Days(ctx context.Context) (date.Date, date.Date) {
	days := 30
	if f.Period != nil {
		switch *f.Period {
		case PeriodWeek:
			days = 7
		case PeriodQuarter:
			days = 90
		}
	}
	today := date.TodayIn(ctx, i18n.Timezone(ctx))

	return today.AddDays(1 - days), today
}

```

Then, show the periods in a select:

```go title="admin/sales.go"
return panels.NewDashboard[widgets.SalesFilters]("sales").
	Title("Sales").
	Filters(func(f *widgets.SalesFilters) *form.Form {
		return form.New(
			form.NewSelect(&f.Period).
				EnumOptions(widgets.PeriodWeek, widgets.PeriodMonth, widgets.PeriodQuarter).
				Label("Period").
				Placeholder("Last 30 days"),
		)
	}).
	Widgets(halogenwidgets.New(widgets.SalesOverview{}))
```

Finally, give the same two days to each figure. In this example, the [stat](stats.md#given-days) counts the orders of the period and compares them with as many days before, and the line shows each day:

```go title="admin/widgets/sales_overview.go"

// SalesOverview counts the orders of the period that the filters choose.
type SalesOverview struct{}

func (SalesOverview) Content(ctx context.Context, c *widgets.Context[models.User, SalesFilters]) (*widgets.StatsOverview, error) {
	from, to := c.Filters().Days(ctx)
	placed := func(o *models.Order) *time.Time { return &o.PlacedAt }
	orders := c.Scope(model.Query[models.Order]())
	days, err := widgets.NewTrend(orders, placed).
		Per(schema.IntervalDay).
		Between(from, to).
		Count(ctx)
	if err != nil {
		return nil, err
	}
	points := make([]float64, len(days))
	for i, day := range days {
		points[i] = day.Aggregate
	}
	stat, err := widgets.NewStatAggregate(orders).
		CompareBetween(placed, from, to).
		Label("Orders").
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(stat.Chart(points...)), nil
}

```

### Moving the filters into a dialog

If you have many filters, you may put them behind a **Filters** button by calling `FiltersInModal`. To remember what each user chose, call `PersistFilters`. Both are off by default:

```go title="admin/reports.go" preview="A Reports dashboard with a Filters button in its header instead of the filter fields."
return ReportsDashboard().
	FiltersInModal().
	PersistFilters()
```

The button shows how many filters are set. On a phone, the filters are always behind this button.

If you remember the filters, a user who comes back sees their last choice. It's kept in their browser, for each tenant. Filters in the address always win.

## Adding buttons to the header

A dashboard may have [actions](../actions/index.md) in its header. For example, an admin may cancel the orders that nobody paid for:

```go title="admin/cancel_unpaid_orders.go"
import (
	"context"
	"fmt"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// CancelUnpaidOrders cancels the orders still pending a week after they
// were placed.
type CancelUnpaidOrders struct{}

// Definition asks the user to confirm before anything is cancelled.
func (CancelUnpaidOrders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Cancel unpaid orders").
		Icon(schema.IconCircleX).
		RequiresConfirmation().
		ModalDescription("Orders still pending after 7 days are cancelled.")
}

// Authorize lets the admins cancel orders.
func (CancelUnpaidOrders) Authorize(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

// Handle cancels each order pending for more than a week.
func (CancelUnpaidOrders) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	weekAgo := date.Now(ctx).AddDate(0, 0, -7)
	cancelled, err := model.Query[models.Order]().
		WhereEq("status", models.OrderStatusPending).
		WhereLt("placed_at", weekAgo).
		Update(ctx, db.Values{"status": models.OrderStatusCancelled})
	if err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("%d orders cancelled.", cancelled)), nil
}

```

:::warning
This action changes every order that matches, not only the ones the user may list. If your users have different [scopes](../users/authorization.md#scoping), apply the scope to the query before you update it.
:::

Then, add the action in the `HeaderActions` method:

```go title="admin/reports.go" preview="A Reports page with a Cancel unpaid orders button in its header, and a dialog that asks the user to confirm."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ReportsDashboard is the shop's results, whose header cancels the unpaid
// orders.
func ReportsDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("reports").
		Title("Reports").
		VisibleFor(ReadReports).
		HeaderActions(action.NewPageAction(CancelUnpaidOrders{})).
		Widgets(halogenwidgets.New(widgets.RevenuePerWeek{}))
}

```

The user confirms before the action runs, because it calls `RequiresConfirmation`. Halogen also checks that they may open the dashboard and run the action.

## Adding widgets from the panel

Sometimes a widget comes from outside the dashboard, such as from a [plugin](../plugins/index.md). You may add it to the panel using the `Widgets` method:

```go title="admin/plugins/stock.go"

// Stock adds the orders to pack and the stock levels to the home dashboard.
func Stock(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.Widgets(
		halogenwidgets.New(packing.OrdersToPack{}),
		halogenwidgets.New(stock.StockLevels{}).VisibleFor(policies.ViewRevenue),
	)
}

```

These widgets appear on the home dashboard, after its own. If the dashboard already has the same widget, the panel's is left out. They can't read filters. A panel without a home dashboard doesn't show them anywhere.

If you don't want one of them, you may leave it out of your dashboard using the `WithoutPanelWidgets` method:

```go title="admin/dashboard.go"
return panels.NewDashboard[struct{}]("").
	Widgets(halogenwidgets.New(widgets.ShopOverview{})).
	WithoutPanelWidgets("stock-levels")
```

## Letting users arrange the dashboard

You may let each user arrange a dashboard for themselves. The header then has a **Customize** button, which lets the user drag the widgets into another order, change how wide each one is, remove the ones they don't need and add them back. Each change is saved at once. **Reset** brings back the dashboard that you declared.

With a keyboard or on a phone, the menu of each widget has the same choices.

The layout belongs to one user and one dashboard, so nobody else's page changes. In a panel with tenants, each tenant has its own. A widget that a policy hides from the user appears neither on the page nor among those to add.

Halogen keeps the layouts in your database. The installer writes the migration when you pass `--dashboard-layouts`:

```sh
laravel halogen:install --dashboard-layouts
laravel migrate
```

Then turn the layouts on for your panel using `DashboardLayouts`. Pass the name of the table to `dashboardlayouts.New`:

```go title="admin/panel.go"

// Dashboards lets each user arrange the home page.
func Dashboards(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.
		Dashboards(ShopDashboard()).
		DashboardLayouts(dashboardlayouts.New("dashboard_layouts"))
}

```

If you add a widget to your code later, it appears in the place where you declare it, for the users who have a layout too. If you rename one, its place and its width are lost.

### Offering a widget without showing it

Some widgets matter to a few people only. Use the `HiddenByDefault` method to leave one out until a user adds it:

```go title="admin/dashboard.go"

// ShopDashboard is the panel's home page, which offers the orders by status.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
			halogenwidgets.New(widgets.OrdersByStatus{}).HiddenByDefault(),
		)
}

```

The page loads no data for a widget that it leaves out. The panel doesn't start if nobody could add the widget, such as on a resource's page.

### Keeping a dashboard the same for everyone

If your team reads a dashboard together, everyone should see the same page. Call `WithoutLayouts` on it:

```go title="admin/reports.go"

// ReportsDashboard is the same page for everyone.
func ReportsDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("reports").
		Title("Reports").
		Widgets(halogenwidgets.New(widgets.RevenuePerWeek{})).
		WithoutLayouts()
}

```

## Widgets on resource pages

You may also show widgets on the pages of a [resource](../resources/index.md). The `HeaderWidgets` method puts them above the content, and `FooterWidgets` puts them below. In this example, the list of products starts with the stock levels:

```go title="admin/products.go" preview="Three stat cards, Active products showing 15, Low on stock showing 1 with Below 10 units, and Sold out showing 0."
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
	"shop/policies"
)

// StockLevels is the active products, and how many of them are low on
// stock or sold out.
type StockLevels struct{}

func (StockLevels) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	active := c.Scope(model.Query[models.Product]()).WhereEq("status", models.ProductStatusActive)
	all, err := widgets.NewStatAggregate(active).Label("Active products").Count(ctx)
	if err != nil {
		return nil, err
	}
	low, err := widgets.NewStatAggregate(active.WhereBetween("stock", 1, 9)).Label("Low on stock").Count(ctx)
	if err != nil {
		return nil, err
	}
	soldOut, err := widgets.NewStatAggregate(active.WhereLe("stock", 0)).Label("Sold out").Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(
		all,
		low.Description("Below 10 units").Icon(schema.IconTriangleExclamationPoint).Color(schema.ColorWarning),
		soldOut.Color(schema.ColorDanger),
	), nil
}

// Products is the catalog, with its stock levels above the list.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		HeaderWidgets(widgets.New(StockLevels{}).On(widgets.PageIndex)).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Sortable().Searchable())
		})
}

```

By default, a widget appears on the list, the edit page and the view page. The `On` method limits it to the pages you name. You may pass several pages. The same widget can't be both above and below the content of one page.

Above a list, the charts are lower than on a dashboard, and a button hides the widgets to bring the records closer. The browser remembers each user's choice. Until someone chooses, the widgets show on a wide screen and wait behind the button on a phone.

### Showing figures for one record

On the edit and view pages, `RecordKey` returns the key of the record in the address. In this example, a widget shows what one customer has ordered:

```go title="admin/customers.go"
import (
	"context"
	"strconv"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
	"shop/policies"
)

// CustomerOrders is the orders a customer placed and what they spent,
// cancelled orders left out.
type CustomerOrders struct{}

func (CustomerOrders) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	customer, err := strconv.ParseInt(c.RecordKey(), 10, 64)
	if err != nil {
		return widgets.NewStatsOverview(), nil
	}
	paid := c.Scope(model.Query[models.Order]()).
		WhereEq("customer_id", customer).
		WhereNe("status", models.OrderStatusCancelled)
	orders, err := widgets.NewStatAggregate(paid).Label("Orders").Count(ctx)
	if err != nil {
		return nil, err
	}
	spent, err := widgets.NewStatAggregate(paid).Label("Spent").Sum(ctx, func(o *models.Order) *numeric.Decimal { return &o.Total })
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(orders, spent.Money("USD")), nil
}

// Customers is the shop's customers, with their orders under the edit and
// View pages.
func Customers() *Resource[models.Customer] {
	return panels.NewResource[models.Customer]().
		Policy(Policy[models.Customer]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		FooterWidgets(widgets.New(CustomerOrders{}).On(widgets.PageEdit, widgets.PageView)).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Sortable().Searchable())
		})
}

```

The key is text, so turn it into a number if your model uses one. If your resource uses a slug in the address, you receive the slug.

### Following the list

A widget above a list doesn't follow the search or the tab by itself. It reloads each time they change, and `TableQuery` tells you what the user chose. In this example, the total follows the **Pending** tab:

```go title="admin/widgets/order_value.go"
import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// OrderValue is the value of the orders in the open tab.
type OrderValue struct{}

func (OrderValue) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	orders := c.Scope(model.Query[models.Order]())
	if query, ok := c.TableQuery(); ok && query.Tab != nil && *query.Tab == "pending" {
		orders = orders.WhereEq("status", models.OrderStatusPending)
	}
	value, err := widgets.NewStatAggregate(orders).Label("Order value").Sum(ctx, func(o *models.Order) *numeric.Decimal { return &o.Total })
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(value.Money("USD")), nil
}

```

You also receive the search, the filters and the sort. On a [nested resource](../resources/nested-resources.md), the scope already keeps to the records of the parent.

If a widget may be on several pages, `c.Page()` tells you which one it is on. On a dashboard, its second value is `false`.

### Setting options on a resource

The [options of a widget](index.md#available-methods) work here too. In this example, users who may create products see the stock levels, which reload every minute:

```go title="admin/products.go"

// AdminProducts shows the stock levels above the list to the users whom
// CreateProduct allows, the admins, and reloads them every minute.
func AdminProducts() *Resource[models.Product] {
	return Products().HeaderWidgets(
		widgets.New(StockLevels{}).
			On(widgets.PageIndex).
			VisibleFor(policies.CreateProduct).
			Poll(time.Minute),
	)
}

```

## Table widgets

If your team has to act on the records, show them in a table. A table widget uses the table of a resource, so you don't declare the columns again. You create one with `widgets.NewTableWidget` and the model of the resource. In this example, the team packs the oldest orders first:

```go title="admin/widgets/orders_to_pack.go" preview="A table headed To pack with six processing orders, oldest first, each with a Mark as shipped button and a menu."
import (
	"context"
	"time"

	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// OrdersToPack is the paid orders that wait to be packed, oldest first, with
// the list's row actions.
type OrdersToPack struct{}

// Heading returns the table's heading.
func (OrdersToPack) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "To pack"
}

// Content returns the orders' table.
func (OrdersToPack) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.TableWidget[models.Order], error) {
	return widgets.NewTableWidget[models.Order]().
		Tab("processing").
		DefaultSort(func(o *models.Order) *time.Time { return &o.PlacedAt }, table.SortDirectionAsc).
		RecordActions(), nil
}

```

The table keeps the scope of its resource, and only appears for users who may list the records.

The `RecordActions` method adds the actions of each row. Without it, the table is for reading only. The buttons above the list, the bulk actions and the inline editing of cells don't come along.

**Open the list** above the table leads to the resource's list, with the tab, the search, the sort and the filters that the widget shows. It isn't there if the list can't show the same records, because the widget [changes the query](#choosing-the-records) or the resource has no list of its own.

Clicking a row opens the record's edit page, or its view page if the user may only view it. If the resource's table [sends its rows to another address](../tables/layout.md#choosing-what-a-click-does), the widget does the same.

After an action runs, the widget reloads and stays on the same page, sort and search. The badges in the menu are updated too.

To show the records by date instead, [put the resource's calendar on the dashboard](../tables/calendar.md#putting-a-calendar-on-a-dashboard).

### Choosing the columns

A widget often has less room than the list. The `Columns` method chooses the columns, in the order you want them:

```go title="admin/widgets/tables.go" preview="A table of orders with three columns, the order number, the total and the date."
return widgets.NewTableWidget[models.Order]().
	Columns(func(o *models.Order) []any { return []any{&o.Number, &o.Total, &o.PlacedAt} })
```

### Choosing the records

To show only some of the records, change the query using the `Scope` method. The user can't leave this selection. It needs a model, so a resource on a [custom data source](../resources/custom-data-sources.md) uses a filter instead:

```go title="admin/widgets/tables.go"
// The large orders, which the team checks before they ship.
return widgets.NewTableWidget[models.Order]().
	Scope(func(orders *model.Builder[models.Order]) *model.Builder[models.Order] {
		return orders.WhereGe("total", numeric.FromInt(500))
	})
```

If the selection is only a starting point, open one of the [tabs](../tables/tabs-and-saved-views.md) of the list instead, using the `Tab` method:

```go title="admin/widgets/tables.go"
return widgets.NewTableWidget[models.Order]().Tab("pending")
```

Or, set a [filter](../tables/filters.md) using `Filter`, which takes its name and a value:

```go title="admin/widgets/tables.go"
return widgets.NewTableWidget[models.Product]().Filter("status", models.ProductStatusArchived)
```

The user may choose another tab. When they change or clear a filter, all the filters that you set here are replaced.

### Sorting the records

The table starts with the sort of the list. You may choose another using the `DefaultSort` method. The column must be sortable:

```go title="admin/widgets/tables.go"
return widgets.NewTableWidget[models.Order]().
	DefaultSort(func(o *models.Order) *numeric.Decimal { return &o.Total }, table.SortDirectionDesc)
```

### Limiting the rows

You may set the number of rows on each page using the `PerPage` method. A size that the resource doesn't offer joins the others, but it can't be larger than the table's [selection limit](../tables/sorting-and-pagination.md#limiting-bulk-selection):

```go title="admin/widgets/tables.go"
return widgets.NewTableWidget[models.Order]().PerPage(10)
```

A size of zero or less is ignored, and the table keeps the size of the list.

For a short list, such as the last five orders, use the `Limit` method:

```go title="admin/widgets/tables.go" preview="A table headed Latest orders with the five newest orders and no pager."
return widgets.NewTableWidget[models.Order]().
	DefaultSort(func(o *models.Order) *time.Time { return &o.PlacedAt }, table.SortDirectionDesc).
	Limit(5)
```

There is no pager below it. If the table has a summary, it still covers every matching record, not only the rows you see.

To keep the size of the page and only remove the pager, use the `WithoutPagination` method:

```go title="admin/widgets/tables.go"
return widgets.NewTableWidget[models.Order]().WithoutPagination()
```

### Leaving out the search

A short list rarely needs a search. To remove the search box and the searches of the columns, use the `WithoutSearch` method:

```go title="admin/widgets/tables.go"
return widgets.NewTableWidget[models.Order]().Limit(5).WithoutSearch()
```

### Several tables on one page

Each table has its own search, sort, filters and page in the address, such as `orders-to-pack[page]=2`. Two tables on one dashboard don't change each other, and a shared link opens both as they were.

## Available methods

In a test, `Declared(ctx)` returns the dashboard as the browser receives it, but without its address and its widgets.

### Dashboard

These methods describe the page.

| Option | Method | Does |
|---|---|---|
| Registration | `Panel.Dashboards` | Adds a dashboard to the panel. |
| Address | `NewDashboard` | Sets the slug. An empty one is the home page. |
| Title | `Title` | Names the page. |
| Widgets | `Widgets` | Lists the widgets, in order. |
| Access | `VisibleFor` | Decides who may open the page. |

| Link | `URL`, `URLIn` | Returns the address of the page. |
| Menu name | `NavigationLabel` | Sets another name in the menu. |
| Menu icon | `NavigationIcon` | Sets the icon. |

| Menu group | `NavigationGroup` | Puts the item in a group. |

| Menu position | `NavigationSort` | Orders the item, lowest first. |
| No menu item | `WithoutNavigation` | Leaves the item out and keeps the page. |
| Cluster | `Cluster` | Moves the page into a cluster. |
| Columns | `Columns`, `ResponsiveColumns` | Sets the columns of the grid. |
| Filters | `Filters` | Adds a form that all widgets read. |
| Filters in a dialog | `FiltersInModal` | Moves the form behind a button. |
| Remembered filters | `PersistFilters` | Restores the user's last filters. |
| Header | `HeaderActions` | Adds actions to the header. |
| Without a panel's widget | `WithoutPanelWidgets` | Leaves out a widget that the panel adds. |
| Panel's widgets | `Panel.Widgets` | Adds widgets to the home dashboard. |
| Schema | `Declared` | Returns the page as the browser receives it, without its address and widgets. |
| Layouts of the users | `Panel.DashboardLayouts` | Lets each user arrange the dashboards. |
| One layout for all | `WithoutLayouts` | Keeps the dashboard as you declared it. |
| Home address | `Panel.HomeURL`, `HomeURLFunc` | Opens another page first. |

### Placing a widget

These methods set where a widget goes and how wide it is.

| Option | Method | Does |
|---|---|---|
| Width | `ColumnSpan`, `ResponsiveColumnSpan` | Sets the columns the widget takes. |
| Whole row | `ColumnSpanFull` | Takes the row at every size. |
| Left out | `HiddenByDefault` | Leaves the widget out until a user adds it. |
| Small screens | `VisibleFrom` | Hides the widget until the grid is wide enough. |
| Resource pages | `HeaderWidgets`, `FooterWidgets` | Shows widgets above or below the content. |
| Chosen pages | `On` | Limits the widget to some of the pages. |

### Table widget

These methods choose what a table widget shows.

| Option | Method | Does |
|---|---|---|
| Table | `NewTableWidget` | Shows the table of a resource. |
| Row actions | `RecordActions` | Adds the actions of each row. |
| Columns | `Columns` | Chooses the columns and their order. |
| Records | `Scope` | Narrows the records for good. |
| Tab | `Tab` | Opens a tab to start with. |
| Filter | `Filter` | Sets a filter to start with. |
| Sort | `DefaultSort` | Sets the sort to start with. |
| Page size | `PerPage` | Sets the rows on each page. |
| Limit | `Limit` | Shows the first rows, without a pager. |
| No search | `WithoutSearch` | Removes the search box and the searches of the columns. |
| No pager | `WithoutPagination` | Shows the first page, without a pager. |
