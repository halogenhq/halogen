# Performance

Find what makes a page slow, keep large tables fast and show the first page sooner.

## Introduction

A list of thousands of records is fast without any settings. As a table grows, a few parts of its list become slow, most often the count, the search and the order.

This list of orders doesn't count its records, and the latest orders come first. Only the order number is searched:

```php title="app/Admin/OrderResource.php"
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
            TextColumn::make($order->placed_at)->dateTime()->sortable(),
        ])
            ->defaultSort($order->placed_at, SortDirection::Descending)
            ->simplePaginate();
    }
}
```

The sections below explain each part, and the indexes your database needs for it.

## Finding what is slow

Measure before you change anything. Use a copy of your real data, and log in as somebody who sees most of it. Look at the first visit to a page and at a change of filter separately, since they do different work.

To see where a request spends its time, open it in [a tool such as Telescope](health-checks.md#observability). It shows the permission checks and the queries. Run `php artisan optimize` first, or you also measure the [work that the cache saves](#caching-the-panels-files).

If a page runs more queries when it shows more rows, it has an N+1 query. Look for:

- A policy that reads the database for each record.
- A column or a value of your own that [loads a related record](#loading-related-records) for each row.

A [navigation badge](../panels/navigation.md) that counts records runs its query on every page. Also look at the size of the response in your browser. A select that loads all its options with the page makes every visit heavier.

You may compare your numbers with [the benchmark of our demo application](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/README.md#running-the-benchmark), which you can run on your own machine.

### Loading related records

A [relationship column](../tables/relationship-columns.md) loads the related records of the whole page in one query. Counts and sums are part of the list's own query.

A function of your own is different, since Halogen can't see what it reads. If it uses a related record, load that record with the list. Add it to the query in the resource's `query` method, as in `$query->with('customer')`.

To find what you missed, call Laravel's `Model::shouldBeStrict` while you develop. It reports each related record that loads by itself. Halogen's own pages work with it.

### Keeping the database near the server

Run your application and its database in the same region, and in the same zone if you can. A page of the panel sends ten or more queries, most of them one after another, so it waits for the network that many times. In our demo application in Go, a list sends 17 queries and takes 10 ms. With a delay of 1 ms added to each query it takes 34 ms, and with 5 ms it takes 109 ms. An edit page goes from 7 to 77 ms, and a dashboard from 8 to 65 ms.

## Speeding up large tables

### Adding indexes

An index lets the database find rows without reading the whole table. Add one for the order of your list, and one for each filter your team uses with that order:

```php title="database/migrations/0001_01_01_000006_create_orders_table.php"
$table->index('placed_at');
$table->index(['status', 'placed_at']);
```

The index on `placed_at` serves the whole list. The one on `status` and then `placed_at` serves a tab such as **Pending**.

Halogen always sorts by the record's key last, so that records with equal values keep one order. For a large table, end the index of your default order with the key as well, such as `(placed_at, id)`. If the list belongs to one tenant or one parent record, put that column first, as in `(store_id, placed_at, id)`. If a column of the order may be empty, take the index from [this table](../reference/databases.md#adding-an-index-for-a-column-that-may-be-empty), or the database can't use it.

Once a table reaches 100,000 rows, the [health checks](health-checks.md#large-tables) tell you when a column that your list sorts by, or that holds the key of a related record, has no index.

### Adding an index while people work

On PostgreSQL, nobody can save to a table while it builds an index, which takes a while on a large table. To keep the writes going, add the index with `online`, in a migration of its own:

```php title="database/migrations/2026_12_10_020000_index_orders_by_member.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public $withinTransaction = false;

    public function up(): void
    {
        Schema::table('orders', function (Blueprint $table): void {
            $table->index(['user_id', 'placed_at'])->online();
        });
    }
};
```

PostgreSQL can't build this index in a transaction, so the migration sets `$withinTransaction` to `false`. If the build fails, it leaves an invalid index behind. Drop that index before you run the migration again. Other databases ignore `online`.

### Counting less

To show the total and the last page, the database counts every record that matches.

If your team doesn't need an exact total, stop the count early using `countLimit`. A longer list then shows `10,000+` and has no last page, while a shorter one keeps its exact total. The counts on your tabs stop there too.

You may also [leave out the count](../tables/sorting-and-pagination.md#skipping-the-count) using `simplePaginate`, as in the first example. The list then has no total, and only buttons to the next and the previous page. You can't combine it with a count limit.

### Reading far into a list

With page numbers, the database reads past every earlier record to reach a page. If your team goes hundreds of pages deep, use `cursorPaginate` to continue from the last record instead:

```php title="app/Admin/OrderResource.php"
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

$byCursor = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->placed_at)->dateTime(),
])
    ->defaultSort($order->placed_at, SortDirection::Descending)
    ->cursorPaginate();
```

The list then has no total and no page numbers. This works only with [columns that can't be empty](../tables/sorting-and-pagination.md#keep-a-cursor-stable).

### Searching through an index

By default, a search reads every row. You may choose a search that can use an index with the `searchMode` method:

- [Trigram](../tables/searching.md#trigram) finds part of a number or an email address. It needs PostgreSQL with the `pg_trgm` and `unaccent` extensions, and an index on each column. On other databases, it searches like the default mode.
- [Full text](../tables/searching.md#fulltext) finds words. It needs one index over the columns you search. On SQLite, it searches like the default mode.

The mode alone makes nothing faster, so create the index in a migration too. The page on searching shows how. In a full-text search, a user who may not see a searched column gets the default mode.

If you run a search engine, [your table may use it](../tables/searching.md#engine) instead.

### Showing the page before its records

If a query stays slow, you may show the page first and load the records after it using `lazyLoaded`. The query takes as long as before, but your team sees the title and the filters at once:

```php title="app/Admin/CustomerResource.php"
$afterThePage = Table::make([
    TextColumn::make($customer->name)->searchable(),
    TextColumn::make($customer->country),
])->lazyLoaded();
```

You can't combine this with infinite scroll. A relation manager can't use it either, since it already loads its records when its tab opens.



## Loading less with each page

These settings also make a page lighter:

- An expensive column may [load after the rest](../tables/relationship-columns.md#lazy) using `lazy`.
- A relationship select loads 50 options at a time, [as your team searches](../forms/relationship-select.md#loading-the-options). Change this number with `optionsLimit`. If you call `preload`, the options come with the page.
- A bulk action runs on 1,000 records at most. You may [lower this](../tables/sorting-and-pagination.md#limiting-bulk-selection) with `maxSelectableRecords`.
- An [export](../resources/exporting.md#exporting-in-the-background) above 50,000 rows runs on the queue, if the panel has database notifications. Without them, your team has to narrow the list. Change the limit with `maxRows`, or queue every export with `queued`.

A page receives only the values it shows, the record's key and its title.

## Keeping the results of a widget

A dashboard adds up its numbers each time somebody opens it. You may keep a [widget's](../widgets/index.md) result for a while using `cache`:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;

public function widgets(): array
{
    return [
        ShopOverview::make()->eager(),
        RevenuePerWeek::make()->cache(fresh: 600, stale: 3600),
        OrdersByStatus::make(),
    ];
}
```

For ten minutes, the revenue comes from the cache. For the rest of the hour, the old result still shows at once while a fresh one is prepared. Each user has a result of their own.

Widgets load after the page by default. If one is quick to read, send it with the page using `eager`.

## Caching the panel's files

PHP builds your application again for each request, and your panel with it. In production, `php artisan optimize` caches the parts that stay the same until the next release, such as the list of resources and pages that the panel [discovers](../panels/index.md#adding-pages-to-a-panel). Run it [in each release](deployment.md#building-the-application). To cache the panel alone, use `php artisan halogen:cache`. To delete that cache, use `php artisan halogen:clear`.

Turn on [OPcache](https://www.php.net/manual/en/book.opcache.php) too, so that PHP doesn't read its files again for each request.

[Laravel Octane](https://laravel.com/docs/octane) goes further and keeps your application in memory between requests. The panel runs on it without a change. Since a worker lives through many requests, memory can build up before PHP clears it. Two settings of Octane limit this:

- The `CollectGarbage` listener makes PHP clear that memory once the worker uses more megabytes than the `garbage` option allows, which is 50 by default. Octane's `config/octane.php` lists it under `OperationReleased` as a comment, so uncomment it to turn it on.
- Octane restarts a worker after 500 requests. To change this number, use `php artisan octane:start --max-requests=250`.

With the [right headers](deployment.md#using-a-cdn), browsers keep the panel's scripts and fonts for a year. This applies to a file whose address changes with its content, through its name or an `id` at the end. For any other file, the browser asks each time whether it has changed.

If a proxy stands in front of your application, let the `ETag` and `Vary` headers through, and leave the compression as it is. Halogen compresses its pages itself, unless PHP's `zlib.output_compression` is on.

:::warning
Never let a proxy or a CDN cache the panel's pages. They hold one user's data, and the next visitor would see it. [Using a CDN](deployment.md#using-a-cdn) lists what it may keep.
:::

## Rendering on the server

By default, the browser draws the panel after its scripts arrive. You may draw the first page on the server instead, so that your team sees it sooner:

```php title="app/Providers/AdminPanelProvider.php"
->ssr();
```

You also need Node 26 or later beside your application. With each release, write the script that Node runs, and restart Node:

```sh
php artisan halogen:ssr
php artisan inertia:start-ssr
```

Keep the second command running with your process manager. Node listens on `127.0.0.1:13714`, and `php artisan inertia:check-ssr` tells you whether it is up. If it runs somewhere else, set its address in `INERTIA_SSR_URL`.

The first command writes to `bootstrap/ssr`. Add this directory to your `.gitignore`.

A page waits for Node before it reaches the browser. Set `INERTIA_SSR_TIMEOUT` to the number of seconds after which the browser should draw the page instead. To turn server rendering off in one environment, set `INERTIA_SSR_ENABLED` to `false`.

While Vite's development server runs, the browser draws the panel.

:::warning
Never open this port to the internet. Node receives everything your users see.
:::

The server draws only the first page of a visit. This works for the dashboard, your [pages with a form](../panels/custom-pages.md), the pages of a resource and the activity log. The browser still draws the login, the error pages, the pages you wrote as components and every custom component. If Node doesn't answer, the browser draws the whole page.

If your application already renders pages of its own, the command keeps your script, such as `bootstrap/ssr/ssr.js`. In it, pass each page whose name starts with `Halogen/` to `halogen.render(page)` from the `halogen.js` beside it. Build your script first, because Vite empties the folder.

All panels that use this must share one renderer. If you wrote your own, it has to [bring a script for Node](../shared/renderer-contract.md#render-on-the-server).

## Available methods

These methods go on a table:

| Option | Method | Does |
|---|---|---|
| Count | `countLimit`, `simplePaginate` | Stop counting at a limit, or don't count. |
| Deep pages | `cursorPaginate` | Continue from the last record shown. |
| Search | `searchMode` | Choose a search that uses an index. |
| Loading | `lazyLoaded` | Show the page before its records. |
| Selection | `maxSelectableRecords` | Limit how many records a bulk action runs on. |

The first of these goes on a column, and the other two on a widget:

| Option | Method | Does |
|---|---|---|
| Column | `lazy` | Load an expensive column after the rest. |
| Cache | `cache` | Keep a widget's result for a while. |
| First page | `eager` | Send a widget with the page. |

These go on a select, an export, a resource and the panel:

| Option | Method | Does |
|---|---|---|
| Options | `optionsLimit`, `preload` | Choose how many options load, or send them with the page. |
| Export | `maxRows`, `queued` | Choose when an export runs on the queue. |

| Server rendering | `ssr` | Draw the first page on the server. |
