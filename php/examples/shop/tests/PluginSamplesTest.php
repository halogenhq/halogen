<?php

declare(strict_types=1);

use Acme\Announcements\Announcement;
use Acme\Announcements\CheckUser;
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\Dashboards\ShopDashboard;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\Plugins\StockAlerts;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\Product;
use App\Models\Store;
use App\Models\User;
use Docs\Navigation\Cluster\CatalogCluster;
use Docs\Plugins\Added;
use Docs\Plugins\Boot;
use Docs\Plugins\Calling\LowStockNotice;
use Docs\Plugins\Configured;
use Docs\Plugins\Generated;
use Docs\Plugins\Links;
use Docs\Plugins\Lists;
use Docs\Plugins\Placement\TagManager;
use Docs\Plugins\Reading;
use Docs\Plugins\Services\Package\MaintenanceBannerServiceProvider;
use Docs\Plugins\Snippets;
use Docs\Plugins\Status\StatusLink;
use Docs\Plugins\Supplier\SupplierCatalog;
use Docs\Plugins\Targets;
use Docs\Plugins\Widgets;
use Docs\Plugins\Writing\ArchiveProduct;
use Docs\RelatedValues\ReorderedProductResource;
use Halogen\Network\AddressRefused;
use Halogen\PanelInfo;
use Halogen\PanelProvider;
use Illuminate\Container\Attributes\CurrentUser;
use Illuminate\Routing\Router;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Schema;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

// The samples of docs/plugins, beside those that tests/Samples shows.

/** @return array<array-key, mixed> By their labels, each item of the sidebar with its group. */
function sidebarItems(Role $role = Role::Admin): array
{
    ServesPanel::signIn($role);
    $items = [];
    foreach (decoded(get('/admin')->assertOk()->inertiaProps('panel.navigation')) as $group) {
        foreach (Arr::wrap(data_get($group, 'items')) as $item) {
            $label = data_get($item, 'label');
            $items[$label] = data_get($group, 'label') ?? '';
        }
    }

    return $items;
}

/** @return list<array<array-key, mixed>> */
function hooksOf(Role $role): array
{
    ServesPanel::signIn($role);

    /** @var list<array<array-key, mixed>> */
    return decoded(get('/admin')->assertOk()->inertiaProps('panel.renderHooks') ?? []);
}

it('shows the notice where the panel wants it, to those who keep the catalog', function (string $provider, string $place) {
    /** @var class-string<PanelProvider> $provider */
    ServesPanel::serve($provider);

    expect(array_column(hooksOf(Role::Admin), 'hook', 'component'))->toBe(['StockAlertsNotice' => $place])
        ->and(hooksOf(Role::Staff))->toBe([]);
})->with([[Added\AdminPanelProvider::class, 'sidebarNavEnd'], [Configured\AdminPanelProvider::class, 'sidebarNavStart']]);

it('shows the element that the command writes, and serves its files', function () {
    ServesPanel::serve(ServesPanel::panel()->plugins([Generated\StockAlerts::make()]));
    TestCase::assertPanelBoots();

    expect(array_column(hooksOf(Role::Staff), 'component'))->toBe(['StockAlertsNotice']);
    get('/vendor/stock-alerts/stock-alerts.js')->assertOk();
});

it('refuses to start with a limit that no product is under, or in a panel with tenants', function () {
    config(['stock-alerts.threshold' => 0]);
    expect(fn () => ServesPanel::serve(Added\AdminPanelProvider::class))->toThrow(InvalidArgumentException::class, 'at least 1')
        ->and(fn () => ServesPanel::serve(ServesPanel::panel()->plugins([Boot\StockAlerts::make()])))->toThrow(LogicException::class, 'at least 1');

    config(['stock-alerts.threshold' => 10]);
    $panel = ServesPanel::panel()->plugins([Boot\StockAlerts::make()]);
    ServesPanel::serve($panel);
    $boot = $panel->definition()->extensions->boot[0];
    expect(fn () => $boot(new PanelInfo('stores', 'stores', 'web', Store::class, [], [])))->toThrow(LogicException::class, 'every store');
});

it('files the links of a plugin where the panel says', function () {
    ServesPanel::serve(Links\AdminPanelProvider::class);
    expect(sidebarItems())->toHaveKey('Storefront', 'Catalog');

    ServesPanel::serve(ServesPanel::panel()->plugins([TagManager::make()->navigationGroup('Catalog')]));
    expect(sidebarItems())->toMatchArray(['Tags' => 'Catalog', 'Tag guide' => 'Catalog']);

    ServesPanel::serve(ServesPanel::panel()->plugins([TagManager::make()->cluster(CatalogCluster::class)]));
    expect(sidebarItems())->toHaveKey('Tag guide', '')->toHaveKey('Catalog');
    get('/admin/catalog/tags')->assertOk();

    ServesPanel::serve(ServesPanel::panel()->plugins([StatusLink::make(), SupplierCatalog::make()]));
    expect(sidebarItems())->toMatchArray(['Status' => '', 'Supplier catalog' => 'Catalog']);
    expect((string) get('/admin')->headers->get('Content-Security-Policy'))->toContain('https://images.supplier.example');
});

it('gives a route the plugin of the open panel', function () {
    ServesPanel::serve(ServesPanel::panel()->plugins([Reading\CatalogLinks::make()->navigationGroup('Catalog')]));
    ServesPanel::signIn(Role::Staff);

    get('/admin/catalog-links/group')->assertOk()->assertContent('Catalog');
});

it('lists the pending orders that the resource leaves the user', function () {
    ServesPanel::serve(ServesPanel::panel()->resources([OrderResource::class, CustomerResource::class, ProductResource::class, CategoryResource::class, OrderItemResource::class, TagResource::class])
        ->authenticatedRoutes(fn (Router $router) => $router->get('waiting', Reading\PendingOrders::class)));
    ServesPanel::signIn(Role::Staff);

    expect(get('/admin/waiting')->assertOk()->json())->toEqualCanonicalizing(Order::query()->where('status', OrderStatus::Pending)->pluck('number')->all());
});

it('archives a product as the user who may', function () {
    ServesPanel::serve(ServesPanel::panel()->resources([ProductResource::class, CategoryResource::class, OrderResource::class, CustomerResource::class, OrderItemResource::class, TagResource::class])
        ->authenticatedRoutes(fn (Router $router) => $router->post('archive/{product}', function (ArchiveProduct $archive, #[CurrentUser] User $user, Product $product) {
            $archive($user, $product);

            return response()->noContent();
        })));
    $product = Product::query()->where('status', ProductStatus::Active)->firstOrFail();

    ServesPanel::signIn(Role::Staff);
    post("/admin/archive/{$product->slug}")->assertForbidden();
    expect($product->refresh()->status)->toBe(ProductStatus::Active);
    ServesPanel::signIn(Role::Admin);
    post("/admin/archive/{$product->slug}")->assertNoContent();
    expect($product->refresh()->status)->toBe(ProductStatus::Archived);
});

it('sends a notice to a public address alone', function () {
    Http::preventStrayRequests();

    expect(fn () => app(LowStockNotice::class)->send('https://192.168.0.10/notices', 'TEA-1'))->toThrow(AddressRefused::class);
    Http::assertNothingSent();
});

it('adds the settings, the migrations and the texts of a package', function () {
    app()->register(MaintenanceBannerServiceProvider::class);

    expect(config('maintenance-banner.message'))->toBe('')
        ->and(__('Planned maintenance', locale: 'vi'))->toBe('Bảo trì theo lịch');
    Artisan::call('migrate');
    expect(Schema::hasTable('banner_messages'))->toBeTrue();
});

it('counts what sold out on the dashboard, unless it leaves the widget out', function () {
    /** @var TestCase $this */
    Product::query()->update(['status' => ProductStatus::Active, 'stock' => 50]);
    Product::query()->oldest('id')->limit(3)->update(['stock' => 0]);
    ServesPanel::serve(ServesPanel::panel()->pages([ShopDashboard::class])->plugins([Widgets\StockAlerts::make()]));
    ServesPanel::signIn(Role::Admin);
    $scene = json_decode((string) file_get_contents(scene('extending/build-a-plugin/reference-9')), associative: true);
    expect($this->panel()->widgetData(Widgets\OutOfStock::class))->toEqual($scene['data']['preview']);

    ServesPanel::serve(ServesPanel::panel()->pages([Widgets\ShopDashboard::class])->plugins([Widgets\StockAlerts::make()]));
    expect(array_column(decoded(get('/admin')->assertOk()->inertiaProps('dashboard.widgets')), 'name'))->toBe(['shop-overview', 'revenue-per-week', 'orders-by-status']);
});

it('counts by the reorder point of a product before the setting', function () {
    Product::query()->update(['status' => ProductStatus::Active, 'stock' => 40]);
    [$scarce, $popular] = Product::query()->oldest('id')->limit(2)->pluck('id')->all();
    Product::query()->whereKey($scarce)->update(['stock' => 8]);
    DB::table('stock_alert_reorder_points')->insert([['product_id' => $scarce, 'reorder_below' => 5], ['product_id' => $popular, 'reorder_below' => 50]]);

    expect(StockAlerts::lowOnStock()->pluck('id')->all())->toBe([$popular]);
});

it('marks what sold out in the list of the products alone', function () {
    Product::query()->update(['stock' => 40]);
    $soldOut = Product::query()->orderBy('name')->firstOrFail();
    $soldOut->forceFill(['stock' => 0])->save();
    ServesPanel::serve(ServesPanel::panel()->resources([TagResource::class, ReorderedProductResource::class])->plugins([Lists\StockAlerts::make()]));
    ServesPanel::signIn(Role::Admin);

    $page = get('/admin/products?per_page=100')->assertOk();
    $states = get('/admin/products?per_page=100', ['X-Inertia' => 'true', 'X-Inertia-Version' => $page->inertiaPage()['version'], 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'lazyStates']);
    expect(array_keys(array_filter($states->json('props.lazyStates'), fn (mixed $values): bool => data_get($values, 'sold_out') !== null)))->toBe([$soldOut->slug])
        ->and(array_column(decoded(get('/admin/tags')->assertOk()->inertiaProps('resource.table.columns')), 'name'))->not->toContain('sold_out');
});

it('publishes as the user of the directory\'s check', function () {
    actingAs(new CheckUser);

    expect(Gate::allows('create', Announcement::class))->toBeTrue();
});

it('answers a guest at the public route', function () {
    ServesPanel::serve(Snippets::publicRoute());

    get('/admin/stock-alerts/status')->assertOk()->assertContent('ok');
});

it('loads the module that is written for the renderer', function () {
    expect(Snippets::module()->stylesheets)->toBe(['/vendor/stock-alerts/stock-alerts.css']);
    ServesPanel::serve(ServesPanel::panel()->plugins([Targets\StockAlerts::make()]));
    TestCase::assertPluginConforms('stock-alerts');
    ServesPanel::signIn(Role::Admin);

    $props = (string) json_encode(get('/admin')->assertOk()->inertiaProps(), JSON_UNESCAPED_SLASHES);
    expect($props)->toContain('/vendor/stock-alerts/react/stock-alerts.js')
        ->and($props)->not->toContain('/vendor/stock-alerts/stock-alerts.js');
});
