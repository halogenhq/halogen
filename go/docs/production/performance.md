# Performance

Find what makes a page slow, keep large tables fast and show the first page sooner.

## Introduction

A list of thousands of records is fast without any settings. As a table grows, a few parts of its list become slow, most often the count, the search and the order.

This list of orders covers all three. It stops counting at 10,000, and the latest orders come first. On PostgreSQL, it also searches through an index:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrderTable lists the latest orders first, counts 10,000 at most and finds
// any part of a number.
func OrderTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
		table.NewTextColumn(&o.PlacedAt).DateTime().Sortable(),
	).
		DefaultSort(&o.PlacedAt, table.SortDirectionDesc).
		CountLimit(10_000).
		SearchMode(schema.SearchModeTrigram)
}

```

The sections below explain each part, and the indexes your database needs for it.

## Finding what is slow

Measure before you change anything. Use a copy of your real data, and log in as somebody who sees most of it. Look at the first visit to a page and at a change of filter separately, since they do different work.

To see where a request spends its time, turn on [tracing](health-checks.md#observability). It shows the permission checks, the queries and the writes apart from each other.

If a page runs more queries when it shows more rows, it has an N+1 query. Look for:

- A policy that reads the database for each record.
- A column or a value of your own that [loads a related record](#loading-related-records) for each row.

A [navigation badge](../panels/navigation.md) that counts records runs its query on every page. Also look at the size of the response in your browser. A select that loads all its options with the page makes every visit heavier.

You may compare your numbers with [the benchmark of our demo application](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/README.md#running-the-benchmark), which you can run on your own machine.

### Loading related records

A [relationship column](../tables/relationship-columns.md) loads the related records of the whole page in one query. Counts and sums are part of the list's own query.

A function of your own is different, since Halogen can't see what it reads. If it uses a related record, load that record with the list. Add it to the query in the resource's `Scope`, as in `query.With("customer")`.

### Keeping the database near the server

Run your application and its database in the same region, and in the same zone if you can. A page of the panel sends ten or more queries, most of them one after another, so it waits for the network that many times. In our demo application in Go, a list sends 17 queries and takes 10 ms. With a delay of 1 ms added to each query it takes 34 ms, and with 5 ms it takes 109 ms. An edit page goes from 7 to 77 ms, and a dashboard from 8 to 65 ms.

## Speeding up large tables

### Adding indexes

An index lets the database find rows without reading the whole table. Add one for the order of your list, and one for each filter your team uses with that order:

```go title="database/migrations/migrations.go"

func createOrdersTable(ctx context.Context) error {
	return schema.Create(ctx, "orders", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("customer_id").Constrained()
		table.String("number").Length(20).Unique()
		table.String("status").Default("pending")
		table.Decimal("total", 10, 2)
		table.String("shipping_country").Length(100)
		table.Text("notes").Nullable()
		table.Timestamp("placed_at")
		table.Timestamp("shipped_at").Nullable()
		table.Timestamps()

		// The list, newest first on each status's tab, and the dashboard's days.
		table.Index("placed_at")
		table.Index("status", "placed_at")
	})
}

```

The index on `placed_at` serves the whole list. The one on `status` and then `placed_at` serves a tab such as **Pending**.

Halogen always sorts by the record's key last, so that records with equal values keep one order. For a large table, end the index of your default order with the key as well, such as `(placed_at, id)`. If the list belongs to one tenant or one parent record, put that column first, as in `(store_id, placed_at, id)`. If a column of the order may be empty, take the index from [this table](../reference/databases.md#adding-an-index-for-a-column-that-may-be-empty), or the database can't use it.

Once a table reaches 100,000 rows, the [health checks](health-checks.md#large-tables) tell you when a column that your list sorts by, or that holds the key of a related record, has no index.

### Adding an index while people work

On PostgreSQL, nobody can save to a table while it builds an index, which takes a while on a large table. To keep the writes going, add the index with `Online`, in a migration of its own:

```go title="database/migrations/index_orders_by_member.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

var indexOrdersByMember = db.Migration{
	Name:          "2026_12_10_020000_index_orders_by_member",
	NoTransaction: true,
	Run: func(ctx context.Context) error {
		return schema.Alter(ctx, "orders", func(table *schema.Blueprint) {
			table.Index("user_id", "placed_at").Online()
		})
	},
}

```

PostgreSQL can't build this index in a transaction, so the migration sets `NoTransaction`. If the build fails, it leaves an invalid index behind. Drop that index before you run the migration again. Other databases ignore `Online`.

### Counting less

To show the total and the last page, the database counts every record that matches.

If your team doesn't need an exact total, stop the count early using `CountLimit`, as in the first example. A longer list then shows `10,000+` and has no last page, while a shorter one keeps its exact total. The counts on your tabs stop there too.

You may also [leave out the count](../tables/sorting-and-pagination.md#skipping-the-count) using `SimplePaginate`. The list then has no total, and only buttons to the next and the previous page. You can't combine it with a count limit.

### Reading far into a list

With page numbers, the database reads past every earlier record to reach a page. If your team goes hundreds of pages deep, use `CursorPaginate` to continue from the last record instead:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersByKeyset reads each page of orders from the last one's place.
func OrdersByKeyset(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).DateTime(),
	).
		CursorPaginate().
		DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
}

```

The list then has no total and no page numbers. This works only with [columns that can't be empty](../tables/sorting-and-pagination.md#keep-a-cursor-stable).

### Searching through an index

By default, a search reads every row. You may choose a search that can use an index with the `SearchMode` method:

- [Trigram](../tables/searching.md#trigram) finds part of a number or an email address. It needs PostgreSQL with the `pg_trgm` and `unaccent` extensions, and an index on each column. On other databases, it searches like the default mode.
- [Full text](../tables/searching.md#fulltext) finds words, on every database. It needs one index over the columns you search. On SQLite, this is an FTS5 table.

The mode alone makes nothing faster, so create the index in a migration too. The page on searching shows how. In a full-text search, a user who may not see a searched column gets the default mode.

If you run a search engine, [your table may use it](../tables/searching.md#engine) instead.

### Showing the page before its records

If a query stays slow, you may show the page first and load the records after it using `LazyLoaded`. The query takes as long as before, but your team sees the title and the filters at once:

```go title="admin/customers.go"

// CustomersAfterThePage loads the customers once the page shows.
func CustomersAfterThePage(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Email).Searchable()).
		CountLimit(10_000).
		LazyLoaded()
}

```

You can't combine this with infinite scroll. A relation manager can't use it either, since it already loads its records when its tab opens.

A test may check both steps. Check first that the page has no records, because `LoadTable` also accepts a page that already has them:

```go title="tests/customers_test.go"

// lazyCustomers serves the page's customers in place of Shop's own panel. A
// test of your own panel calls tests.New(t) alone.
func lazyCustomers(_ testing.TB, o *laravel.Options) {
	panel := shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).
		Renderer(react.New()).
		DatabaseNotifications(shop.Notifications).
		Resources(
			shop.Customers().Table(admin.CustomersAfterThePage),
			shop.Orders(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags(),
		)
	o.Packages = []laravel.Package{panel}
}

func TestTheCustomersArriveAfterTheList(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(lazyCustomers))
	admin := client.Create(factories.User)
	customer := client.Create(factories.Customer)

	page := client.ActingAs(&admin).
		Get("/admin/customers?search=" + url.QueryEscape(customer.Email)).
		AssertOK().
		AssertPropMissing("records")

	halogentest.ReadList(t, halogentest.LoadTable(t, page)).
		AssertCanSeeTableRecords(customer.ID)
}

```

## Loading less with each page

These settings also make a page lighter:

- An expensive column may [load after the rest](../tables/relationship-columns.md#lazy) using `Lazy`.
- A relationship select loads 50 options at a time, [as your team searches](../forms/relationship-select.md#loading-the-options). Change this number with `OptionsLimit`. If you call `Preload`, the options come with the page.
- A bulk action runs on 1,000 records at most. You may [lower this](../tables/sorting-and-pagination.md#limiting-bulk-selection) with `MaxSelectableRecords`.
- An [export](../resources/exporting.md#exporting-in-the-background) above 50,000 rows runs on the queue, if the panel has database notifications. Without them, your team has to narrow the list. Change the limit with `MaxRows`, or queue every export with `Queued`.

A page receives only the values it shows, the record's key and its title. If you turn this off with `WithoutProjection`, each page [sends whole records](security.md#sending-whole-records).

## Keeping the results of a widget

A dashboard adds up its numbers each time somebody opens it. You may keep a [widget's](../widgets/index.md) result for a while using `Cache`:

```go title="admin/dashboard.go"
import (
	"time"

	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard loads its overview with the page and keeps the revenue for
// ten minutes.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
			halogenwidgets.New(widgets.RevenuePerWeek{}).Cache(10*time.Minute, time.Hour),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

```

For ten minutes, the revenue comes from the cache. For the rest of the hour, the old result still shows at once while a fresh one is prepared. Each user has a result of their own.

Widgets load after the page by default. If one is quick to read, send it with the page using `Eager`.

## Caching the panel's files

Browsers keep the panel's scripts and fonts for a year. This applies to a file whose address changes with its content, through its name or an `id` at the end. For any other file, the browser asks each time whether it has changed.

If a proxy stands in front of your application, let the `ETag` and `Vary` headers through, and leave the compression as it is.

:::warning
Never let a proxy or a CDN cache the panel's pages. They hold one user's data, and the next visitor would see it. [Using a CDN](deployment.md#using-a-cdn) lists what it may keep.
:::

## Rendering on the server

By default, the browser draws the panel after its scripts arrive. You may draw the first page on the server instead, so that your team sees it sooner:

```go title="admin/panel.go"
SSR(ssr.Module())
```

The renderer's script for Node adds a few megabytes to your application, so it is in a package of its own. Import the one of your renderer:

| Renderer | Package |
|---|---|
| React | `halogenhq.dev/halogen/react/ssr` |
| Vue | `halogenhq.dev/halogen/vue/ssr` |
| Svelte | `halogenhq.dev/halogen/svelte/ssr` |

You also need Node 26 or later beside your application. Turn on server rendering in the environment:

```ini
INERTIA_SSR=true
```

With each release, write the script that Node runs, and restart Node:

```sh
./shop halogen:ssr
node bootstrap/ssr/app.js
```

Keep Node running with your process manager. It listens on `127.0.0.1:13714`, and `GET /health` tells you whether it is up. If it runs somewhere else, set its address in `INERTIA_SSR_URL`.

:::warning
Never open this port to the internet. Node receives everything your users see.
:::

The server draws only the first page of a visit. This works for the dashboard, your [pages with a form](../panels/custom-pages.md), the pages of a resource and the activity log. The browser still draws the login, the error pages, the pages you wrote as components and every custom component. If Node doesn't answer, the browser draws the whole page.

If your application already renders pages of its own, the command keeps your `app.js`. In it, pass each page whose name starts with `Halogen/` to `halogen.render(page)` from the `halogen.js` beside it. In Vite, use `output.entryFileNames` to keep the name `app.js`.

All panels that use this must share one renderer. If you wrote your own, it has to [bring a script for Node](../shared/renderer-contract.md#render-on-the-server).

## Available methods

These methods go on a table:

| Option | Method | Does |
|---|---|---|
| Count | `CountLimit`, `SimplePaginate` | Stop counting at a limit, or don't count. |
| Deep pages | `CursorPaginate` | Continue from the last record shown. |
| Search | `SearchMode` | Choose a search that uses an index. |
| Loading | `LazyLoaded` | Show the page before its records. |
| Selection | `MaxSelectableRecords` | Limit how many records a bulk action runs on. |

The first of these goes on a column, and the other two on a widget:

| Option | Method | Does |
|---|---|---|
| Column | `Lazy` | Load an expensive column after the rest. |
| Cache | `Cache` | Keep a widget's result for a while. |
| First page | `Eager` | Send a widget with the page. |

These go on a select, an export, a resource and the panel:

| Option | Method | Does |
|---|---|---|
| Options | `OptionsLimit`, `Preload` | Choose how many options load, or send them with the page. |
| Export | `MaxRows`, `Queued` | Choose when an export runs on the queue. |
| Whole records | `WithoutProjection` | Send every column of a record. |
| Server rendering | `SSR` | Draw the first page on the server. |
