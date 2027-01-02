# Dashboards

Arrange widgets on your panel's home page and on pages of their own, with shared filters and actions.

## Introduction

A dashboard is a page of [widgets](index.md). Most panels have one as their home page, which your team sees after they sign in. This one shows the shop's figures above two charts:

```php title="app/Admin/Dashboards/ShopDashboard.php" preview="A dashboard with four stat cards above an area chart of revenue per week beside a doughnut of orders by status."
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use Halogen\Attributes\Slug;
use Halogen\Dashboard;

#[Slug('')]
final class ShopDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [
            ShopOverview::make()->eager(),
            RevenuePerWeek::class,
            OrdersByStatus::class,
        ];
    }
}
```

A dashboard is a class that extends `Dashboard`. Its `widgets` method returns the widgets, and they appear in that order. An empty slug makes the dashboard the home page.

You may write a home page with a command. It also writes a widget that counts the records of your panel's first resources, so that the page isn't empty:

```sh
php artisan make:halogen-dashboard Shop --home
```

The page is headed "Dashboard", unless you set another `title`. Its item is always the first one in the menu. The item has the same name as the page. To give it a shorter one, use `navigationLabel`.

## Adding another dashboard

A panel may have as many dashboards as you need. Each of the others has a slug, which becomes its address, and a title. Halogen takes both from the name of the class. The same command writes one if you leave out `--home`. In this example, the reports are at `/admin/reports`, and only admins may open them:

```php title="app/Admin/Dashboards/ReportsDashboard.php"
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use Halogen\Attributes\Navigation;
use Halogen\Dashboard;
use Halogen\Schema\Icon;

#[Navigation(icon: Icon::ChartLine, group: 'Sales', sort: 3)]
final class ReportsDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'view-revenue';
    }

    public function navigationLabel(): string
    {
        return 'Sales reports';
    }

    public function widgets(): array
    {
        return [RevenuePerWeek::class, OrdersByStatus::class];
    }
}
```

Your panel finds the dashboards in `app/Admin/Dashboards`. If yours is somewhere else, register it on the panel:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Dashboards\ReportsDashboard;
use App\Admin\Dashboards\ShopDashboard;

->pages([ShopDashboard::class, ReportsDashboard::class]);
```

To choose your own, add `#[Slug]` or a `title` method. A title may also be a label from your [translations](../panels/languages.md).

The `ability` method names the ability that a user needs to open the dashboard. To check a policy, name its model in `abilityModel`. Other users get no link in the menu, and the address answers with a 403 page.

### Changing the menu item

A dashboard with a slug gets its own item in the menu, named after its title. You may change this item, as the reports above do:

- `navigationLabel` sets another name for the item.
- The `icon` of `#[Navigation]` sets its icon.
- Its `group` puts it in a [group](../panels/navigation.md#declare-navigation-groups).
- Its `sort` sets its position, lowest first.

To leave the item out, return `false` from `hasNavigation`. The page keeps its address, so you may still link to it.

To build that link, call `ReportsDashboard::url()`. You may also show a different icon while the page is open using `navigationActiveIcon`, or place the item under another one using `navigationParentItem`.

If the dashboard belongs with other pages, you may add it to a [cluster](../panels/navigation.md#clusters) using `cluster`. Its address and its menu item then move into the cluster, so leave the group out. The home page can't be in a cluster.

### Opening another page first

You don't need a home dashboard. If your team starts with the orders, you may send them there instead:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\OrderResource;

->resources([OrderResource::class])
->homeUrlUsing(fn (): string => OrderResource::indexUrl());
```

`homeUrlUsing` receives the user, so different people may start on different pages. In a panel with tenants, the address belongs to the current tenant.

If the address is fixed, such as another website, pass it to `homeUrl`. A panel can't have both a home dashboard and a home address.

### The page you get without a dashboard

If a panel has neither a home dashboard nor a home address, Halogen draws the first page itself. It follows what the panel has and what the user may open:

- **Recently opened** lists up to five records that the user opened last in this browser, with the time. A record shows only while its resource is in the menu. Each panel has its own list, and so does each tenant.
- Each page of the menu has a card, under its group and in the menu's order. A card also has a **New** button if the user may create a record there.

The page counts no records, so it costs no query of its own.

While a panel has no resource and no page of its own, the page shows the commands that write the first one and a dashboard, and the file that decides who can log in. The guide appears in every environment, and goes away once you register a resource or a page. The profile and a tenant's own pages don't count.

If a policy hides a resource from you, its card is missing. In debug mode, the page names each such resource and the policy's method to check. It doesn't name a resource that you left out of the menu, or any resource if you [build the menu yourself](../panels/navigation.md#building-the-menu-for-each-user). Without debug mode, the server sends neither.

## Arranging the widgets

Stats and tables take the whole row. Charts and custom widgets share a row: two from `42rem`, and up to three from `64rem`. Halogen divides them so that every row is full. Of five charts, two share the first row and three the second, and four make two rows of two. The widths are those of the page beside the sidebar, not of the window.

You may set the number of columns yourself using the `columns` method, and the width of a widget using `columnSpan`. In this example, the revenue takes two of three columns:

```php title="app/Admin/Dashboards/ShopDashboard.php" preview="A dashboard whose revenue chart is twice as wide as the doughnut of orders by status beside it."
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use Halogen\Attributes\Slug;
use Halogen\Dashboard;

#[Slug('')]
final class ShopDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function columns(): array
    {
        return ['default' => 1, 'lg' => 3];
    }

    public function widgets(): array
    {
        return [
            RevenuePerWeek::make()->columnSpan(2),
            OrdersByStatus::class,
        ];
    }
}
```

Return a number from `columns`, such as `3`, for the most columns that the grid may have. Halogen uses fewer when they don't fit, because each column stays at least 14rem wide.

With a number of your own, each widget keeps its column, and only a widget alone in its row fills it.

For exact control, give a number for each size, as in this example, which has one column until there is room for three. The sizes measure the grid itself, not the screen.

### Changing the width with the screen

You may do the same with the width of a widget, by passing the sizes to `columnSpan`. In this example, the grid has four columns. The revenue takes the whole row until the grid is wide, then three columns. The order statuses don't appear on small screens at all:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use Halogen\Schema\ContainerSize;

public function columns(): int
{
    return 4;
}

public function widgets(): array
{
    return [
        RevenuePerWeek::make()->columnSpan(['default' => 4, '4xl' => 3]),
        OrdersByStatus::make()->visibleFrom(ContainerSize::Md),
    ];
}
```

:::warning
The `visibleFrom` method only hides the widget from view, and stats and tables still load their data. To keep figures from a user, use `visibleFor` instead.
:::

To take the whole row at every size, use the `columnSpanFull` method.

## Sharing filters between widgets

If several widgets answer the same question, you may put one set of filters above them. First, write a class for the values. In this example, the team may choose the days and a category. Without a choice, the days end today in the user's [time zone](../panels/languages.md#time-zones):

```php title="app/Admin/Dashboards/ReportFilters.php"
use Carbon\CarbonImmutable;
use Halogen\Action\Input;
use Halogen\I18n\Timezone;

final readonly class ReportFilters implements Input
{
    public function __construct(
        public ?CarbonImmutable $from = null,
        public ?CarbonImmutable $to = null,
        public ?int $category_id = null,
    ) {}

    /** @return array{CarbonImmutable, CarbonImmutable} */
    public function days(): array
    {
        $to = $this->to ?? CarbonImmutable::today(Timezone::current());
        $from = $this->from ?? $to->subDays(29);

        return [$from->min($to), $to];
    }
}
```

Then, name the class in `$filters`, and build the form in the `filtersForm` method of the dashboard:

```php title="app/Admin/Dashboards/ReportsDashboard.php" preview="A Reports dashboard with a Days range and a Category select above a bar chart of revenue per day and two stat cards."
use App\Admin\Widgets\DailyRevenue;
use App\Admin\Widgets\StockLevels;
use App\Models\Product;
use Halogen\Dashboard;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateRangePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;

/** @extends Dashboard<ReportFilters> */
class ReportsDashboard extends Dashboard
{
    protected string $filters = ReportFilters::class;

    public function ability(): string
    {
        return 'view-revenue';
    }

    public function filtersForm(Columns $filters): Form
    {
        $product = new Columns(Product::class);

        return Form::make([
            DateRangePicker::make($filters->from, $filters->to)->label('Days')->withoutTime(),
            Select::relationship($product->category->name)
                ->label('Category')
                ->nullable()
                ->placeholder('Every category'),
        ])->columns(2);
    }

    public function widgets(): array
    {
        return [DailyRevenue::class, StockLevels::class];
    }
}
```

You may use the same [fields](../forms/index.md) as in any other form. The category select reads another model, so register the resource of that model on the panel.

Finally, read the values in each widget:

```php title="app/Admin/Widgets/DailyRevenue.php"
use App\Admin\Dashboards\ReportFilters;
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Interval;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Trend;

/** @extends ChartWidget<ReportFilters> */
final class DailyRevenue extends ChartWidget
{
    public function heading(Context $context): string
    {
        return 'Revenue per day';
    }

    public function content(Context $context): Chart
    {
        [$from, $to] = $context->filters->days();
        $order = new Columns(Order::class);
        $paid = $context->scope(Order::query())->whereNot('status', OrderStatus::Cancelled);
        $days = Trend::of($paid, $order->placed_at)->per(Interval::Day)->between($from, $to)->sum($order->total);

        return Chart::bar()->trend('Revenue', $days);
    }
}
```

The other widget reads the category. If the user hasn't chosen one, it counts every product:

```php title="app/Admin/Widgets/StockLevels.php"
$products = $context->scope(Product::query());

if ($context->filters->category_id !== null) {
    $products->where('category_id', $context->filters->category_id);
}
```

Each widget on this dashboard names the filters in its `@extends` tag, so your editor and PHPStan know the type of `$context->filters`.

When the user presses **Apply**, the widgets reload and the values go into the address, such as `filters[from]=2026-11-01`. Your team may share that link. If a value isn't valid, the field shows an error, and the widgets use their defaults.

Some features of a form need a record, so they don't work in filters. The panel shows an error while `APP_DEBUG` is on if a filter has:

- a `unique` rule
- a server function that runs when a field changes
- a form action
- a select that creates or edits options, or opens a table
- a condition that depends on itself, such as two fields that hide each other

File uploads don't work in filters either.

### Choosing a period

Instead of two dates, you may offer a few periods in a select, such as the last 7 or 30 days. The address holds the name of the period, so a saved link always covers the days up to today. First, write an enum for the periods, and turn the choice into a first and a last day:

```php title="app/Admin/Dashboards/Period.php"
use Halogen\HasLabel;

enum Period: string implements HasLabel
{
    case Week = 'week';
    case Month = 'month';
    case Quarter = 'quarter';

    public function label(): string
    {
        return match ($this) {
            self::Week => 'Last 7 days',
            self::Month => 'Last 30 days',
            self::Quarter => 'Last 90 days',
        };
    }

    public function days(): int
    {
        return match ($this) {
            self::Week => 7,
            self::Month => 30,
            self::Quarter => 90,
        };
    }
}
```

```php title="app/Admin/Dashboards/SalesFilters.php"
use Carbon\CarbonImmutable;
use Halogen\Action\Input;
use Halogen\I18n\Timezone;

final readonly class SalesFilters implements Input
{
    public function __construct(public ?Period $period = null) {}

    /** @return array{CarbonImmutable, CarbonImmutable} The first and the last day of the period: the last 30 days, unless set. */
    public function days(): array
    {
        $today = CarbonImmutable::today(Timezone::current());
        $days = ($this->period ?? Period::Month)->days();

        return [$today->subDays($days - 1), $today];
    }
}
```

Then, show the periods in a select:

```php title="app/Admin/Dashboards/SalesDashboard.php"
use App\Admin\Widgets\SalesOverview;
use Halogen\Dashboard;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;

/** @extends Dashboard<SalesFilters> */
final class SalesDashboard extends Dashboard
{
    protected string $filters = SalesFilters::class;

    public function ability(): string
    {
        return 'view-revenue';
    }

    public function filtersForm(Columns $filters): Form
    {
        return Form::make([
            Select::enum($filters->period)->label('Period')->nullable()->placeholder('Last 30 days'),
        ]);
    }

    public function widgets(): array
    {
        return [SalesOverview::class];
    }
}
```

Finally, give the same two days to each figure. In this example, the [stat](stats.md#given-days) counts the orders of the period and compares them with as many days before, and the line shows each day:

```php title="app/Admin/Widgets/SalesOverview.php"
use App\Admin\Dashboards\SalesFilters;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Interval;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Halogen\Widgets\Trend;

/** @extends StatsOverviewWidget<SalesFilters> */
final class SalesOverview extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        [$from, $to] = $context->filters->days();
        $orders = $context->scope(Order::query());
        $placed = (new Columns(Order::class))->placed_at;
        $days = Trend::of($orders, $placed)->per(Interval::Day)->between($from, $to)->count();

        return StatsOverview::make([
            Stat::count('Orders', $orders)->compareBetween($placed, $from, $to)->chart($days),
        ]);
    }
}
```

### Moving the filters into a dialog

If you have many filters, you may put them behind a **Filters** button by returning `true` from `hasFiltersInModal`. To remember what each user chose, return `true` from `shouldPersistFilters`. Both are off by default:

```php title="app/Admin/Dashboards/ReportsDashboard.php" preview="A Reports dashboard with a Filters button in its header instead of the filter fields."
public function hasFiltersInModal(): bool
{
    return true;
}

public function shouldPersistFilters(): bool
{
    return true;
}
```

The button shows how many filters are set. On a phone, the filters are always behind this button.

If you remember the filters, a user who comes back sees their last choice. It's kept in their browser, for each tenant. Filters in the address always win.

## Adding buttons to the header

A dashboard may have [actions](../actions/index.md) in its header. For example, an admin may cancel the orders that nobody paid for:

```php title="app/Admin/Actions/CancelUnpaidOrders.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\PageAction;
use Halogen\Schema\Icon;

final class CancelUnpaidOrders extends PageAction
{
    public function ability(): string
    {
        return 'view-revenue';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label('Cancel unpaid orders')
            ->icon(Icon::CircleX)
            ->requiresConfirmation()
            ->modalDescription('Orders still pending after 7 days are cancelled.');
    }

    public function handle(): ActionResult
    {
        $count = Order::query()
            ->where('status', OrderStatus::Pending)
            ->where('placed_at', '<', now()->subDays(7))
            ->update(['status' => OrderStatus::Cancelled]);

        return ActionResult::success("{$count} orders cancelled.");
    }
}
```

:::warning
This action changes every order that matches, not only the ones the user may list. If your users have different [scopes](../users/authorization.md#scoping), apply the scope to the query before you update it.
:::

Then, add the action in the `headerActions` method:

```php title="app/Admin/Dashboards/ReportsDashboard.php" preview="A Reports page with a Cancel unpaid orders button in its header, and a dialog that asks the user to confirm."
use App\Admin\Actions\CancelUnpaidOrders;

public function headerActions(): array
{
    return [CancelUnpaidOrders::class];
}
```

The user confirms before the action runs, because it calls `requiresConfirmation`. Halogen also checks that they may open the dashboard and run the action.

## Adding widgets from the panel

Sometimes a widget comes from outside the dashboard, such as from a [plugin](../plugins/index.md). You may add it to the panel using its `widgets` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Widgets\OrdersToPack;
use App\Admin\Widgets\StockLevels;

return $panel->widgets([
    OrdersToPack::class,
    StockLevels::make()->visibleFor('view-revenue'),
]);
```

These widgets appear on the home dashboard, after its own. If the dashboard already has the same widget, the panel's is left out. They can't read filters. A panel without a home dashboard doesn't show a plugin's widgets anywhere, and doesn't start if you add one yourself.

If you don't want one of them, you may leave it out of your dashboard using the `withoutPanelWidgets` method:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use App\Admin\Widgets\ShopOverview;

public function widgets(): array
{
    return [ShopOverview::class];
}

public function withoutPanelWidgets(): array
{
    return [StockLevels::class];
}
```

## Letting users arrange the dashboard

You may let each user arrange a dashboard for themselves. The header then has a **Customize** button, which lets the user drag the widgets into another order, change how wide each one is, remove the ones they don't need and add them back. Each change is saved at once. **Reset** brings back the dashboard that you declared.

With a keyboard or on a phone, the menu of each widget has the same choices.

The layout belongs to one user and one dashboard, so nobody else's page changes. In a panel with tenants, each tenant has its own. A widget that a policy hides from the user appears neither on the page nor among those to add.

Halogen keeps the layouts in your database. The installer writes a panel that keeps them, and the migration when you pass `--dashboard-layouts`:

```sh
php artisan halogen:install --dashboard-layouts
php artisan migrate
```

If you have a panel already, publish the migration alone:

```sh
php artisan vendor:publish --tag=halogen-dashboard-layouts-migrations
```

Then turn the layouts on for your panel using `dashboardLayouts`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Dashboards\ShopDashboard;

->pages([ShopDashboard::class])
->dashboardLayouts();
```

If you add a widget to your code later, it appears in the place where you declare it, for the users who have a layout too. If you rename one, its place and its width are lost.

### Offering a widget without showing it

Some widgets matter to a few people only. Use the `hiddenByDefault` method to leave one out until a user adds it:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;

public function widgets(): array
{
    return [
        ShopOverview::class,
        RevenuePerWeek::class,
        OrdersByStatus::make()->hiddenByDefault(),
    ];
}
```

The page loads no data for a widget that it leaves out. The panel reports an error if nobody could add the widget, such as on a resource's page.

### Keeping a dashboard the same for everyone

If your team reads a dashboard together, everyone should see the same page. Return `false` from `hasLayouts` on it:

```php title="app/Admin/Dashboards/ReportsDashboard.php"
public function hasLayouts(): bool
{
    return false;
}
```

## Widgets on resource pages

You may also show widgets on the pages of a [resource](../resources/index.md). The `headerWidgets` method puts them above the content, and `footerWidgets` puts them below. In this example, the list of products starts with the stock levels:

```php title="app/Admin/ProductResource.php"
use App\Admin\Widgets\StockLevels;
use App\Models\Product;
use Halogen\Action\Page;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function headerWidgets(): array
    {
        return [StockLevels::make()->on(Page::Index)];
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->sortable()->searchable(),
        ]);
    }
}
```

```php title="app/Admin/Widgets/StockLevels.php" preview="Three stat cards, Active products showing 15, Low on stock showing 1 with Below 10 units, and Sold out showing 0."
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class StockLevels extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $active = $context->scope(Product::query())->where('status', ProductStatus::Active);

        return StatsOverview::make([
            Stat::count('Active products', $active),
            Stat::count('Low on stock', $active->clone()->whereBetween('stock', [1, 9]))
                ->description('Below 10 units')
                ->icon(Icon::TriangleExclamationPoint)
                ->color(Color::Warning),
            Stat::count('Sold out', $active->clone()->where('stock', '<=', 0))->color(Color::Danger),
        ]);
    }
}
```

By default, a widget appears on the list, the edit page and the view page. The `on` method limits it to the pages you name. You may pass several pages. The same widget can't be both above and below the content of one page.

Above a list, the charts are lower than on a dashboard, and a button hides the widgets to bring the records closer. The browser remembers each user's choice. Until someone chooses, the widgets show on a wide screen and wait behind the button on a phone.

### Showing figures for one record

On the edit and view pages, `$context->record()` returns the record. Pass it the class of the model. In this example, a widget shows what one customer has ordered:

```php title="app/Admin/Widgets/CustomerOrders.php"
use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class CustomerOrders extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $customer = $context->record(Customer::class);
        $paid = $context->scope(Order::query())
            ->whereBelongsTo($customer)
            ->whereNot('status', OrderStatus::Cancelled);

        return StatsOverview::make([
            Stat::count('Orders', $paid),
            Stat::sum('Spent', $paid, (new Columns(Order::class))->total)->money('USD'),
        ]);
    }
}
```

```php title="app/Admin/CustomerResource.php"
use App\Admin\Widgets\CustomerOrders;
use App\Models\Customer;
use Halogen\Action\Page;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function footerWidgets(): array
    {
        return [CustomerOrders::make()->on(Page::Edit, Page::View)];
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->sortable()->searchable(),
        ]);
    }
}
```

### Following the list

A widget above a list doesn't follow the search or the tab by itself. It reloads each time they change, and `tableQuery` tells you what the user chose. In this example, the total follows the **Pending** tab:

```php title="app/Admin/Widgets/OrderValue.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class OrderValue extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $orders = $context->scope(Order::query());

        if ($context->tableQuery()?->tab === 'pending') {
            $orders->where('status', OrderStatus::Pending);
        }

        return StatsOverview::make([
            Stat::sum('Order value', $orders, (new Columns(Order::class))->total)->money('USD'),
        ]);
    }
}
```

You also receive the search, the filters and the sort. On a [nested resource](../resources/nested-resources.md), the scope already keeps to the records of the parent.

If a widget may be on several pages, `$context->page` tells you which one it is on. On a dashboard, it is `null`.

### Setting options on a resource

The [options of a widget](index.md#available-methods) work here too. In this example, users who may create products see the stock levels, which reload every minute:

```php title="app/Admin/ProductResource.php"
public function headerWidgets(): array
{
    return [StockLevels::make()->on(Page::Index)->visibleFor('create')->poll(60)];
}
```

## Table widgets

If your team has to act on the records, show them in a table. A table widget uses the table of a resource, so you don't declare the columns again. You create one by extending `TableWidget` and naming the resource in `$resource`. In this example, the team packs the oldest orders first:

```php title="app/Admin/Widgets/OrdersToPack.php" preview="A table headed To pack with six processing orders, oldest first, each with a Mark as shipped button and a menu."
use App\Admin\OrderResource;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;

/** @extends TableWidget<Order> */
final class OrdersToPack extends TableWidget
{
    protected string $resource = OrderResource::class;

    public function heading(Context $context): string
    {
        return 'To pack';
    }

    public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
    {
        return $table->tab('processing')->defaultSort($order->placed_at)->recordActions();
    }
}
```

The table keeps the scope of its resource, and only appears for users who may list the records.

The `recordActions` method adds the actions of each row. Without it, the table is for reading only. The buttons above the list, the bulk actions and the inline editing of cells don't come along.

**Open the list** above the table leads to the resource's list, with the tab, the search, the sort and the filters that the widget shows. It isn't there if the list can't show the same records, because the widget [changes the query](#choosing-the-records) or the resource has no list of its own.

Clicking a row opens the record's edit page, or its view page if the user may only view it. If the resource's table [sends its rows to another address](../tables/layout.md#choosing-what-a-click-does), the widget does the same.

After an action runs, the widget reloads and stays on the same page, sort and search. The badges in the menu are updated too.

To show the records by date instead, [put the resource's calendar on the dashboard](../tables/calendar.md#putting-a-calendar-on-a-dashboard).

### Choosing the columns

A widget often has less room than the list. The `columns` method chooses the columns, in the order you want them:

```php title="app/Admin/Widgets/RecentOrders.php" preview="A table of orders with three columns, the order number, the total and the date."
public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
{
    return $table->columns(['number', 'total', 'placed_at']);
}
```

### Choosing the records

To show only some of the records, change the query using the `queryUsing` method. The user can't leave this selection. It needs a model, so a resource on a [custom data source](../resources/custom-data-sources.md) uses a filter instead:

```php title="app/Admin/Widgets/LargeOrders.php"
use Illuminate\Database\Eloquent\Builder;

public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
{
    return $table->queryUsing(fn (Builder $orders): Builder => $orders->where('total', '>=', 500));
}
```

If the selection is only a starting point, open one of the [tabs](../tables/tabs-and-saved-views.md) of the list instead, using the `tab` method:

```php title="app/Admin/Widgets/PendingOrders.php"
public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
{
    return $table->tab('pending');
}
```

Or, set a [filter](../tables/filters.md) using `filter`, which takes its name and a value:

```php title="app/Admin/Widgets/ArchivedProducts.php"
use App\Enums\ProductStatus;

public function content(Context $context, WidgetTable $table, Columns $product): WidgetTable
{
    return $table->filter($product->status, ProductStatus::Archived);
}
```

The user may choose another tab. When they change or clear a filter, all the filters that you set here are replaced.

### Sorting the records

The table starts with the sort of the list. You may choose another using the `defaultSort` method. The column must be sortable:

```php title="app/Admin/Widgets/LargestOrders.php"
use SortDirection;

public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
{
    return $table->defaultSort($order->total, SortDirection::Descending);
}
```

### Limiting the rows

You may set the number of rows on each page using the `perPage` method. A size that the resource doesn't offer joins the others, but it can't be larger than the table's [selection limit](../tables/sorting-and-pagination.md#limiting-bulk-selection):

```php title="app/Admin/Widgets/Orders.php"
public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
{
    return $table->perPage(10);
}
```

For a short list, such as the last five orders, use the `limit` method:

```php title="app/Admin/Widgets/LatestOrders.php" preview="A table headed Latest orders with the five newest orders and no pager."
public function heading(Context $context): string
{
    return 'Latest orders';
}

public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
{
    return $table->defaultSort($order->placed_at, SortDirection::Descending)->limit(5);
}
```

There is no pager below it. If the table has a summary, it still covers every matching record, not only the rows you see.

To keep the size of the page and only remove the pager, use the `withoutPagination` method:

```php title="app/Admin/Widgets/FirstOrders.php"
public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
{
    return $table->withoutPagination();
}
```

### Leaving out the search

A short list rarely needs a search. To remove the search box and the searches of the columns, use the `withoutSearch` method:

```php title="app/Admin/Widgets/LastOrders.php"
public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
{
    return $table->limit(5)->withoutSearch();
}
```

### Several tables on one page

Each table has its own search, sort, filters and page in the address, such as `orders-to-pack[page]=2`. Two tables on one dashboard don't change each other, and a shared link opens both as they were.

## Available methods

### Dashboard

These methods describe the page.

| Option | Method | Does |
|---|---|---|
| Registration | `Panel::pages` | Adds a dashboard to the panel. |
| Address | `#[Slug]`, `slug` | Sets the slug. An empty one is the home page. |
| Title | `title` | Names the page. |
| Widgets | `widgets` | Lists the widgets, in order. |
| Access | `ability`, `abilityModel` | Decides who may open the page. |

| Link | `url` | Returns the address of the page. |
| Menu name | `navigationLabel` | Sets another name in the menu. |
| Menu icon | `#[Navigation]`, `navigationIcon` | Sets the icon. |
| Open icon | `navigationActiveIcon` | Sets the icon while the page is open. |
| Menu group | `#[Navigation]`, `navigationGroup` | Puts the item in a group. |
| Menu parent | `navigationParentItem` | Places the item under another. |
| Menu position | `#[Navigation]`, `navigationSort` | Orders the item, lowest first. |
| No menu item | `hasNavigation` | Leaves the item out and keeps the page. |
| Cluster | `cluster` | Moves the page into a cluster. |
| Columns | `columns` | Sets the columns of the grid. |
| Filters | `$filters`, `filtersForm` | Adds a form that all widgets read. |
| Filters in a dialog | `hasFiltersInModal` | Moves the form behind a button. |
| Remembered filters | `shouldPersistFilters` | Restores the user's last filters. |
| Header | `headerActions` | Adds actions to the header. |
| Without a panel's widget | `withoutPanelWidgets` | Leaves out a widget that the panel adds. |
| Panel's widgets | `Panel::widgets` | Adds widgets to the home dashboard. |

| Layouts of the users | `Panel::dashboardLayouts` | Lets each user arrange the dashboards. |
| One layout for all | `hasLayouts` | Keeps the dashboard as you declared it. |
| Home address | `homeUrl`, `homeUrlUsing` | Opens another page first. |

### Placing a widget

These methods set where a widget goes and how wide it is.

| Option | Method | Does |
|---|---|---|
| Width | `columnSpan` | Sets the columns the widget takes. |
| Whole row | `columnSpanFull` | Takes the row at every size. |
| Left out | `hiddenByDefault` | Leaves the widget out until a user adds it. |
| Small screens | `visibleFrom` | Hides the widget until the grid is wide enough. |
| Resource pages | `headerWidgets`, `footerWidgets` | Shows widgets above or below the content. |
| Chosen pages | `on` | Limits the widget to some of the pages. |

### Table widget

These methods choose what a table widget shows.

| Option | Method | Does |
|---|---|---|
| Table | `TableWidget::$resource` | Shows the table of a resource. |
| Row actions | `recordActions` | Adds the actions of each row. |
| Columns | `columns` | Chooses the columns and their order. |
| Records | `queryUsing` | Narrows the records for good. |
| Tab | `tab` | Opens a tab to start with. |
| Filter | `filter` | Sets a filter to start with. |
| Sort | `defaultSort` | Sets the sort to start with. |
| Page size | `perPage` | Sets the rows on each page. |
| Limit | `limit` | Shows the first rows, without a pager. |
| No search | `withoutSearch` | Removes the search box and the searches of the columns. |
| No pager | `withoutPagination` | Shows the first page, without a pager. |
