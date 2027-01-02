<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\Dashboards\ShopDashboard;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Actions\PackingDashboard;
use Docs\Pages\Summary;
use Docs\Widgets;
use Docs\Widgets\Actions;
use Docs\Widgets\Added;
use Docs\Widgets\Columns;
use Docs\Widgets\Dashboards;
use Docs\Widgets\Filters;
use Docs\Widgets\Filters\Remembered;
use Docs\Widgets\Heading;
use Docs\Widgets\OnResources;
use Docs\Widgets\OnResources\Options;
use Docs\Widgets\Period;
use Docs\Widgets\Placed;
use Docs\Widgets\Tables;
use Docs\Widgets\Visible;
use Halogen\AssetModule;
use Halogen\Dashboard;
use Halogen\Testing\HalogenPage;
use Halogen\Testing\PanelTester;
use Halogen\Widgets\Context;
use Halogen\Widgets\NoFilters;
use Halogen\Widgets\Placement;
use Halogen\Widgets\Widget;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Str;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\from;
use function Pest\Laravel\get;

/** @return array<string, array{string, string}> Each sample's file and ID, by its ID. */
function widgetSamples(): array
{
    $samples = [];
    foreach (glob(dirname(__DIR__).'/docs/widgets/*.php') ?: [] as $file) {
        preg_match_all('/^    \'(\S+)\' =>/m', (string) file_get_contents($file), $regions);
        foreach ($regions[1] as $id) {
            $samples[$id] = [$file, $id];
        }
    }

    return $samples;
}

/**
 * Data without what the seed decides, which the scene froze on another day, and with its links from the site's root.
 *
 * @param  array<array-key, mixed>  $data
 * @return array<array-key, mixed>
 */
function withoutFigures(array $data): array
{
    foreach (Arr::dot($data) as $path => $value) {
        if (preg_match('/(^|\.)(value|comparison\.change|chart\.\d+|data\.\d+)$/', (string) $path) === 1 || preg_match('/^labels\.\d+$/', (string) $path) === 1 && preg_match('/^\d{4}-/', is_string($value) ? $value : '') === 1) {
            Arr::set($data, $path, null);
        } elseif (is_string($value) && str_ends_with((string) $path, '.url')) {
            Arr::set($data, $path, Str::after($value, 'http://localhost'));
        }
    }

    return $data;
}

/** @return array<array-key, mixed> */
function drawn(string $id): array
{
    $scene = decoded(json_decode((string) file_get_contents(scene($id))));

    return $scene['data']['preview'];
}

/**
 * Serves Shop with these dashboards, signed in as an admin.
 *
 * @param  list<class-string<Dashboard<*>>>  $dashboards
 * @param  list<class-string<Widget<NoFilters>>|Placement<NoFilters>>  $widgets  Those that the panel adds to the home.
 * @param  list<class-string<\Halogen\Resource<*>>>  $resources  In the place of Shop's of the same models.
 */
function serveDashboards(TestCase $test, array $dashboards, array $widgets = [], array $resources = []): PanelTester
{
    $models = array_map(fn (string $resource): string => (new $resource)->model(), $resources);
    $shop = [OrderResource::class, CustomerResource::class, ProductResource::class, CategoryResource::class, OrderItemResource::class, TagResource::class];
    ServesPanel::serve(ServesPanel::panel()
        ->resources([...$resources, ...array_values(array_filter($shop, fn (string $resource): bool => ! in_array((new $resource)->model(), $models, true)))])
        ->pages($dashboards)
        ->widgets($widgets)
        ->assetModules([AssetModule::make('/build/halogen-extensions/extensions.js')->components(['PackingLine'])]));
    ServesPanel::signIn(Role::Admin);

    return $test->panel();
}

/** @return array<array-key, mixed> */
function stats(mixed $data): array
{
    return array_column(data_get($data, 'stats'), 'value', 'label');
}

beforeEach(function () {
    $public = storage_path('framework/testing/public');
    File::ensureDirectoryExists("{$public}/build/halogen-extensions");
    File::put("{$public}/build/halogen-extensions/extensions.js", '');
    app()->usePublicPath($public);
    app()->register(Widgets\AppServiceProvider::class);
});

it('draws what the preview shows', function (string $file, string $id) {
    ServesPanel::signIn(Role::Admin);
    get('/admin/orders');
    $samples = require $file;
    // The preview brings the drawings of its icons itself.
    $data = Arr::except(decoded($samples[$id]()->toSchema()), 'iconNodes');

    expect($data)->not->toBe([]);
    if (file_exists(scene($id))) {
        expect(withoutFigures($data))->toEqual(withoutFigures(drawn($id)));
    }
})->with(widgetSamples(...));

it('writes the figures of the preview that need no record', function (string $file, string $id) {
    get('/admin/login');
    $samples = require $file;

    expect(Arr::except(decoded($samples[$id]()->toSchema()), 'iconNodes'))->toEqual(drawn($id));
})->with(fn (): array => array_filter(
    widgetSamples(),
    fn (string $id): bool => file_exists(scene($id)) && preg_match('/(stats\/(5|6|7|8|ranges|targets)|charts\/(6|7))$/', $id) !== 1,
    ARRAY_FILTER_USE_KEY,
));

it('draws the widgets that the previews show', function (string $widget, string $id) {
    /** @var TestCase $this */
    /** @var class-string<Widget<NoFilters>> $widget */
    member(Role::Admin)->forceFill(['name' => 'Olivia Brooks'])->save();
    $data = serveDashboards($this, [Placed\EmptyDashboard::class], [$widget])->widgetData($widget);
    $scene = decoded(json_decode((string) file_get_contents(scene($id))));
    $shown = array_column($this->panel()->get()->prop('dashboard.widgets'), null, 'name')[HalogenPage::nameOf($widget)];

    expect(withoutFigures(Arr::except(decoded($data), 'iconNodes')))->toEqual(withoutFigures(drawn($id)))
        ->and(Arr::only(decoded($shown), ['component', 'heading', 'description']))->toEqual(Arr::except($scene['widgets'][0], 'name'));
})->with([
    [Widgets\OrdersToShip::class, 'widgets/index/write-a-widget-2'],
    [Heading\OrdersToShip::class, 'widgets/index/write-a-widget-3'],
    [RevenuePerWeek::class, 'widgets/charts/1'],
    [OrdersByStatus::class, 'widgets/charts/3'],
    [Widgets\UnitsByProduct::class, 'widgets/charts/8'],
    [Widgets\Revenue::class, 'widgets/charts/12'],
    [OnResources\StockLevels::class, 'widgets/dashboards/widgets-1'],
]);

it('lays the dashboard out as its preview does', function (string $dashboard, string $id, string $path) {
    /** @var TestCase $this */
    /** @var class-string<Dashboard<*>> $dashboard */
    $page = serveDashboards($this, [$dashboard])->get($path);
    $scene = decoded(json_decode((string) file_get_contents(scene($id))));

    expect(decoded($page->prop('dashboard')))->toMatchArray($scene['dashboard']);
})->with([
    [ShopDashboard::class, 'widgets/dashboards/1', ''],
    [Columns\ShopDashboard::class, 'widgets/dashboards/2', ''],
    [Filters\ReportsDashboard::class, 'widgets/dashboards/5', 'reports'],
    [Remembered\ReportsDashboard::class, 'widgets/dashboards/filters-in-modal', 'reports'],
]);

it('shows the revenue to an admin alone', function () {
    /** @var TestCase $this */
    serveDashboards($this, [Visible\ShopDashboard::class])->get()->assertWidgetVisible(ShopOverview::class);

    ServesPanel::signIn(Role::Staff);
    $this->panel()->get()
        ->assertWidgetHidden(ShopOverview::class)
        ->assertWidgetHidden(RevenuePerWeek::class)
        ->assertWidgetVisible(OrdersByStatus::class);
});

it('places a widget with its options', function (string $dashboard, array $options) {
    /** @var TestCase $this */
    /** @var class-string<Dashboard<*>> $dashboard */
    expect(decoded(serveDashboards($this, [$dashboard])->get()->prop('dashboard.widgets.0')))->toMatchArray($options);
})->with([
    [Placed\TallDashboard::class, ['placeholderHeight' => 400]],
    [Placed\PolledDashboard::class, ['pollingInterval' => 60_000]],
    [Placed\WideDashboard::class, ['columnSpan' => ['default' => 4, '4xl' => 3]]],
]);

it('keeps the figures of a cached widget', function () {
    /** @var TestCase $this */
    $panel = serveDashboards($this, [Placed\CachedDashboard::class]);
    $before = $panel->widgetData(RevenuePerWeek::class);
    Order::query()->update(['total' => 1]);

    expect($panel->widgetData(RevenuePerWeek::class))->toEqual($before);
    Cache::flush();
    expect($panel->widgetData(RevenuePerWeek::class))->not->toEqual($before);
});

it('keeps the name that the address had', function () {
    expect((new Widgets\ShippingQueue)->name())->toBe((new Widgets\OrdersToShip)->name());
});

it('hands the packing line its counts', function () {
    /** @var TestCase $this */
    $panel = serveDashboards($this, [Placed\EmptyDashboard::class], [Widgets\PackingLine::class]);

    expect($panel->widgetData(Widgets\PackingLine::class))->toEqual([
        'pending' => Order::query()->where('status', OrderStatus::Pending)->count(),
        'processing' => Order::query()->where('status', OrderStatus::Processing)->count(),
    ])->and($panel->get()->prop('dashboard.widgets.0.component'))->toBe('PackingLine')
        ->and($panel->get()->prop('dashboard.widgets.0.whenVisible'))->toBeTrue();
});

it('opens the reports for an admin alone', function () {
    ServesPanel::serve(Dashboards\AdminPanelProvider::class);
    ServesPanel::signIn(Role::Admin);
    $home = get('/admin')->assertOk();
    get('/admin/reports')->assertOk();
    expect(json_encode($home->inertiaProps('panel.navigation')))->toContain('Sales reports', 'chart-line');

    ServesPanel::signIn(Role::Staff);
    get('/admin/reports')->assertForbidden();
    expect(json_encode(get('/admin')->assertOk()->inertiaProps('panel.navigation')))->not->toContain('Sales reports');
});

it('answers the filters of the address', function () {
    /** @var TestCase $this */
    $panel = serveDashboards($this, [Filters\ReportsDashboard::class]);
    $category = Category::query()->whereHas('products')->firstOrFail();
    $active = Product::query()->where('status', ProductStatus::Active);

    expect($panel->widgetData(Filters\DailyRevenue::class, 'reports')['labels'])->toHaveCount(30)
        ->and($panel->widgetData(Filters\DailyRevenue::class, 'reports?filters[from]=2026-12-01&filters[to]=2026-12-03')['labels'])->toBe(['2026-12-01', '2026-12-02', '2026-12-03'])
        ->and(stats($panel->widgetData(Filters\StockLevels::class, 'reports'))['Active products'])->toBe($active->count())
        ->and(stats($panel->widgetData(Filters\StockLevels::class, "reports?filters[category_id]={$category->id}"))['Active products'])->toBe($active->clone()->where('category_id', $category->id)->count());
});

it('covers the period of the filter', function (string $query, int $days) {
    /** @var TestCase $this */
    $stat = data_get(serveDashboards($this, [Period\SalesDashboard::class])->widgetData(Period\SalesOverview::class, "sales{$query}"), 'stats.0');

    expect(data_get($stat, 'comparison.days'))->toBe($days)->and(data_get($stat, 'chart'))->toHaveCount($days);
})->with([['', 30], ['?filters[period]=week', 7], ['?filters[period]=quarter', 90]]);

it('cancels the orders that nobody paid for', function () {
    /** @var TestCase $this */
    $page = serveDashboards($this, [Actions\ReportsDashboard::class])->get('reports');
    $scene = decoded(json_decode((string) file_get_contents(scene('widgets/dashboards/8'))));
    expect(json_encode($page->props))->toContain((string) json_encode($scene['actions'][0]['modalDescription']));

    $order = Order::query()->firstOrFail();
    $order->forceFill(['status' => OrderStatus::Pending, 'placed_at' => now()->subDays(8)])->save();
    $count = Order::query()->where('status', OrderStatus::Pending)->where('placed_at', '<', now()->subDays(7))->count();
    from('/admin/reports')->post('/admin/reports/actions/cancel-unpaid-orders')->assertInertiaFlash('toasts.0.title', "{$count} orders cancelled.");
    expect($order->refresh()->status)->toBe(OrderStatus::Cancelled);

    ServesPanel::signIn(Role::Staff);
    from('/admin/reports')->post('/admin/reports/actions/cancel-unpaid-orders')->assertForbidden();
});

it('links to the packing guide from the header of a dashboard', function () {
    /** @var TestCase $this */
    $page = serveDashboards($this, [PackingDashboard::class])->get('packing');

    expect($page->prop('actionStates.packing-guide.url'))->toBe('https://example.com/packing');
});

it("adds the panel's widgets to the home", function () {
    /** @var TestCase $this */
    ServesPanel::serve(Added\AdminPanelProvider::class);
    ServesPanel::signIn(Role::Staff);
    $this->panel()->get()->assertWidgetVisible(Widgets\OrdersToPack::class)->assertWidgetHidden(OnResources\StockLevels::class);

    serveDashboards($this, [Added\ShopDashboard::class], [Widgets\OrdersToPack::class, OnResources\StockLevels::class])->get()
        ->assertWidgetVisible(Widgets\OrdersToPack::class)
        ->assertWidgetHidden(OnResources\StockLevels::class);
});

it('shows the stock over the products alone', function () {
    /** @var TestCase $this */
    $panel = serveDashboards($this, [], resources: [OnResources\ProductResource::class]);
    $product = Product::query()->firstOrFail();

    $panel->get('products')->assertWidgetVisible(OnResources\StockLevels::class);
    $panel->get("products/{$product->slug}/edit")->assertWidgetHidden(OnResources\StockLevels::class);
});

it('shows the stock to those who create products', function () {
    /** @var TestCase $this */
    $panel = serveDashboards($this, [], resources: [Options\ProductResource::class]);
    expect($panel->get('products')->prop('headerWidgets.0.pollingInterval'))->toBe(60_000);

    ServesPanel::signIn(Role::Staff);
    $this->panel()->get('products')->assertWidgetHidden(OnResources\StockLevels::class);
});

it('counts the orders of the customer whose page it is on', function () {
    /** @var TestCase $this */
    $customer = Customer::query()->whereHas('orders')->firstOrFail();
    $orders = Order::query()->whereBelongsTo($customer)->whereNot('status', OrderStatus::Cancelled);

    $panel = serveDashboards($this, [], resources: [OnResources\CustomerResource::class]);

    expect(stats($panel->widgetData(OnResources\CustomerOrders::class, "customers/{$customer->id}/edit")))
        ->toBe(['Orders' => $orders->count(), 'Spent' => number_format((float) $orders->sum('total'), 2, '.', '')]);
});

it('says why a customer has no figures', function () {
    get('/admin/login');
    $customer = Customer::query()->whereHas('orders')->firstOrFail();
    $spend = fn (): array => decoded((new Widgets\CustomerSpend)->content(new Context(subject: $customer))->toSchema());
    expect(array_keys(stats($spend())))->toBe(['Orders', 'Spent']);

    $customer->orders()->delete();
    expect($spend())->toMatchArray(['stats' => []])
        ->and(data_get($spend(), 'emptyState.action.url'))->toEndWith('/admin/orders/create');
});

it('follows the tab of the list', function () {
    /** @var TestCase $this */
    $panel = serveDashboards($this, [], resources: [OnResources\OrderResource::class]);
    $value = fn (string $path): string => (string) json_encode(stats($panel->widgetData(OnResources\OrderValue::class, $path)));

    expect($value('orders?tab=pending'))->toContain(number_format((float) Order::query()->where('status', OrderStatus::Pending)->sum('total'), 2, '.', ''))
        ->and($value('orders'))->not->toBe($value('orders?tab=pending'));
});

it('puts a chart over the orders and one below', function () {
    /** @var TestCase $this */
    $page = serveDashboards($this, [], resources: [Summary\OrderResource::class])->get('orders');

    expect($page->prop('headerWidgets.0.name'))->toBe('orders-by-status')
        ->and($page->prop('footerWidgets.0.name'))->toBe('revenue-per-week');
});

it('lists the records of the table', function (string $widget, string $column, array $values) {
    /** @var TestCase $this */
    /** @var class-string<Widget<NoFilters>> $widget */
    $data = decoded(serveDashboards($this, [Placed\EmptyDashboard::class], [$widget])->widgetData($widget));

    expect(collect((array) data_get($data, 'records.data'))->pluck($column)->unique()->all())->toBe($values);
})->with([
    [Widgets\OrdersToPack::class, 'status', ['processing']],
    [Tables\PendingOrders::class, 'status', ['pending']],
    [Tables\ArchivedProducts::class, 'status', ['archived']],
]);

it('sorts, narrows and limits the records of the table', function (string $widget, Closure $query, bool $isPaginated) {
    /** @var TestCase $this */
    /** @var class-string<Widget<NoFilters>> $widget */
    $data = decoded(serveDashboards($this, [Placed\EmptyDashboard::class], [$widget])->widgetData($widget));

    expect(data_get($data, 'records.data.*.number'))->toBe($query(Order::query())->orderByDesc('placed_at')->orderByDesc('id')->pluck('number')->all())
        ->and($data['paginated'])->toBe($isPaginated);
})->with([
    [Tables\LargeOrders::class, fn (Builder $orders) => $orders->where('total', '>=', 500)->limit(10), true],
    [Tables\LargestOrders::class, fn (Builder $orders) => $orders->orderByDesc('total')->limit(10), true],
    [Tables\Orders::class, fn (Builder $orders) => $orders->limit(10), true],
    [Tables\LatestOrders::class, fn (Builder $orders) => $orders->limit(5), false],
    [Tables\FirstOrders::class, fn (Builder $orders) => $orders->limit(10), false],
    [Tables\LastOrders::class, fn (Builder $orders) => $orders->limit(5), false],
]);

it('shows the columns of the preview, and the actions of each row', function () {
    /** @var TestCase $this */
    $panel = serveDashboards($this, [Placed\EmptyDashboard::class], [Tables\RecentOrders::class, Widgets\OrdersToPack::class]);
    $names = fn (array $data): mixed => data_get(decoded($data), 'resource.table.columns.*.name');

    $actions = fn (array $data): array => array_filter(data_get(decoded($data), 'recordActions'));

    expect($names($panel->widgetData(Tables\RecentOrders::class)))->toBe($names(drawn('widgets/dashboards/table-widgets-2')))
        ->and($actions($panel->widgetData(Tables\RecentOrders::class)))->toBe([])
        ->and($actions($panel->widgetData(Widgets\OrdersToPack::class)))->not->toBe([]);
});
