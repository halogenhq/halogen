<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\Product;
use App\Models\Setting;
use App\Models\User;
use Docs\CustomPages\AdminPanelProvider;
use Docs\CustomPages\Header;
use Docs\CustomPages\Placement;
use Docs\CustomPages\Query;
use Docs\CustomPages\Receiving\ReceiveStockPage;
use Docs\CustomPages\Redirect;
use Docs\CustomPages\Report;
use Docs\CustomPages\Settings;
use Docs\CustomPages\Store;
use Docs\CustomPages\Texts;
use Docs\CustomPages\Value;
use Docs\CustomPages\Version;
use Docs\CustomPages\Widgets;
use Docs\Policies\OrderPolicy;
use Halogen\AssetModule;
use Halogen\PanelPage;
use Illuminate\Auth\Middleware\Authenticate;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Route;
use Inertia\Testing\AssertableInertia;
use Tests\ServesPanel;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

/** @param class-string<PanelPage> ...$pages */
function open(string ...$pages): void
{
    ServesPanel::serve(ServesPanel::panel()->resources([ProductResource::class, CategoryResource::class, TagResource::class])->pages(array_values($pages))
        ->assetModules([AssetModule::make('/build/halogen-extensions/extensions.js')->pages(['SalesYear', 'ScanToShip'])]));
}

beforeEach(function () {
    $public = storage_path('framework/testing/public');
    File::ensureDirectoryExists("{$public}/build/halogen-extensions");
    File::put("{$public}/build/halogen-extensions/extensions.js", '');
    app()->usePublicPath($public);
    app()->register(Settings\AppServiceProvider::class);
    Gate::define('clear-cache', fn (User $user): bool => $user->isAdmin());
    Gate::policy(Order::class, OrderPolicy::class);
});

it('draws the settings that the preview shows', function () {
    open(Settings\SettingsPage::class);
    ServesPanel::signIn(Role::Admin);
    $page = get('/admin/settings')->assertOk();
    $scene = decoded(json_decode((string) file_get_contents(scene('panels/pages/1'))));

    expect(decoded($page->inertiaProps('page.form')))->toEqual($scene['form'])
        ->and($page->inertiaProps('record'))->toEqual($scene['record']);
});

it('saves the settings for an admin, and shows them to the staff', function () {
    open(Settings\SettingsPage::class);
    ServesPanel::signIn(Role::Admin);
    from('/admin/settings')->patch('/admin/settings', ['store_name' => 'Corner Shop', 'support_email' => 'help@example.com', 'free_shipping_threshold' => ''])
        ->assertRedirect('/admin/settings')->assertInertiaFlash('toasts.0.title', 'Saved');
    expect(Setting::current()->only(['store_name', 'support_email', 'free_shipping_threshold']))->toBe(['store_name' => 'Corner Shop', 'support_email' => 'help@example.com', 'free_shipping_threshold' => null]);

    ServesPanel::signIn(Role::Staff);
    expect(get('/admin/settings')->assertOk()->inertiaProps('page.submitDenial'))->toBe("Only an admin changes the store's settings.");
    from('/admin/settings')->patch('/admin/settings', ['store_name' => 'Mine'])->assertForbidden();
});

it('receives a product whose SKU no other has', function () {
    open(ReceiveStockPage::class);
    ServesPanel::signIn(Role::Admin);
    $product = Product::query()->firstOrFail();
    $arrival = ['name' => 'Reading lamp', 'sku' => $product->sku, 'category_id' => $product->category_id, 'price' => '35.00'];

    from('/admin/receive-stock')->patch('/admin/receive-stock', $arrival)->assertInvalid('sku');
    from('/admin/receive-stock')->patch('/admin/receive-stock', [...$arrival, 'sku' => 'LAMP-77'])->assertValid()->assertInertiaFlash('toasts.0.title', 'Product received.');
    expect(Product::query()->where('sku', 'LAMP-77')->value('slug'))->toBe('reading-lamp');
});

it('leads to the products once it received one', function () {
    ServesPanel::serve(ServesPanel::panel()->resources([ProductResource::class, CategoryResource::class, TagResource::class])->pages([Redirect\ReceiveStockPage::class]));
    ServesPanel::signIn(Role::Admin);
    $arrival = ['name' => 'Reading lamp', 'sku' => 'LAMP-77', 'category_id' => Product::query()->firstOrFail()->category_id, 'price' => '35.00'];

    from('/admin/receive-stock')->patch('/admin/receive-stock', $arrival)->assertValid()->assertRedirect('/admin/products');
});

it('notices the save of another admin', function (string $page) {
    /** @var class-string<PanelPage> $page */
    open($page);
    ServesPanel::signIn(Role::Admin);
    $version = get('/admin/settings')->assertOk()->inertiaProps('record.$version');
    Setting::current()->forceFill(['store_name' => 'Theirs', 'updated_at' => now()->addMinute()])->save();

    from('/admin/settings')->patch('/admin/settings', ['store_name' => 'Mine', 'support_email' => 'me@example.com'], ['If-Match' => $version])
        ->assertInertiaFlash('conflict.theirs.store_name', 'Theirs');
    expect(Setting::current()->store_name)->toBe('Theirs');
})->with([Version\SettingsPage::class, Store\SettingsPage::class]);

it('keeps the key that the form leaves blank, and never sends it', function () {
    open(Store\SettingsPage::class);
    ServesPanel::signIn(Role::Admin);
    $save = fn (string $key) => from('/admin/settings')->patch('/admin/settings', ['store_name' => 'Shop', 'support_email' => 'support@example.com', 'payment_gateway_key' => $key], ['If-Match' => '*'])->assertValid();
    $save('sk_live_1');
    $save('');

    expect(Setting::current()->payment_gateway_key)->toBe('sk_live_1')
        ->and(get('/admin/settings')->assertOk()->getContent())->not->toContain('sk_live_1');
});

it('clears the cache for an admin', function () {
    open(Header\SettingsPage::class);
    Cache::put('rate', 1);
    ServesPanel::signIn(Role::Staff);
    from('/admin/settings')->post('/admin/settings/actions/clear-cache')->assertForbidden();
    ServesPanel::signIn(Role::Admin);
    from('/admin/settings')->post('/admin/settings/actions/clear-cache')->assertInertiaFlash('toasts.0.title', 'The cache was cleared.');
    expect(Cache::get('rate'))->toBeNull();
});

it('names the page after the store', function () {
    open(Texts\SettingsPage::class);
    ServesPanel::signIn(Role::Admin);
    $admin = get('/admin/settings')->assertOk();
    expect($admin->inertiaProps('page.title'))->toBe('Shop settings')->and($admin->inertiaProps('page.submitLabel'))->toBe('Save the settings');

    ServesPanel::signIn(Role::Staff);
    expect(get('/admin/settings')->inertiaProps('page.subheading'))->toBe('Ask an admin to change these.');
});

it('moves the page to its own address', function () {
    open(Placement\SettingsPage::class);
    ServesPanel::signIn(Role::Admin);
    $page = get('/admin/store')->assertOk();
    expect($page->inertiaProps('page.title'))->toBe('Store settings')->and($page->inertiaProps('page.maxContentWidth'))->toBe('3xl');
});

it('shows figures around the settings, and the products to reorder', function () {
    ServesPanel::serve(ServesPanel::panel()->resources([ProductResource::class, CategoryResource::class, TagResource::class])->pages([Widgets\SettingsPage::class, Report\LowStockPage::class]));
    ServesPanel::signIn(Role::Staff);
    $settings = get('/admin/settings')->assertOk();
    expect($settings->inertiaProps('headerWidgets.0.name'))->toBe('shop-overview')
        ->and($settings->inertiaProps('footerWidgets.0.name'))->toBe('orders-by-status');

    Product::query()->update(['stock' => 50]);
    Product::query()->firstOrFail()->forceFill(['stock' => 3])->save();
    get('/admin/low-stock')->assertOk()->assertInertia(fn (AssertableInertia $page) => $page
        ->where('footerWidgets.0.heading', 'Products to reorder'));
});

it('ships what the packer scans', function () {
    ServesPanel::serve(AdminPanelProvider::class);
    ServesPanel::signIn(Role::Staff);
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $page = get('/admin/scan-to-ship')->assertOk();
    $url = $page->inertiaProps('props.shipUrl');

    expect($url)->toEndWith('/admin/scan-to-ship/ship');
    postJson($url, ['number' => ''])->assertUnprocessable();
    postJson($url, ['number' => 'none'])->assertNotFound();
    postJson($url, ['number' => $order->number])->assertOk()->assertExactJson(['message' => "Order #{$order->number} shipped."]);
    postJson($url, ['number' => $order->number])->assertForbidden();
    expect(get('/admin/scan-to-ship')->inertiaProps('props.shipped.0'))->toBe(['number' => $order->number, 'shippingCountry' => $order->shipping_country]);
});

it('reads how far back the list goes from the address', function () {
    open(Query\ScanToShipPage::class);
    ServesPanel::signIn(Role::Staff);
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()->subHours(20)])->save();
    $numbers = fn (string $query): array => array_column(get("/admin/scan-to-ship{$query}")->assertOk()->inertiaProps('props.shipped'), 'number');

    expect($numbers(''))->not->toContain($order->number)->and($numbers('?hours=24'))->toContain($order->number);
});

it('counts the orders of the year in the address, which the dashboard links to', function () {
    open(Value\SalesYearPage::class, Value\SalesDashboard::class);
    ServesPanel::signIn(Role::Staff);
    $year = now()->year;

    $link = get('/admin/sales')->assertOk()->inertiaProps('actionStates.this-year-s-sales.url');
    assert(is_string($link));
    expect($link)->toEndWith("/admin/sales/{$year}");
    expect(get($link)->assertOk()->inertiaProps('props'))->toBe(['year' => $year, 'orders' => Order::query()->whereYear('placed_at', $year)->count()]);
    foreach (['1999', (string) ($year + 1), 'last'] as $missing) {
        get("/admin/sales/{$missing}")->assertNotFound();
    }
});

it('opens a page of HTML beside the panel for who logged in to the panel', function () {
    ServesPanel::serve(ServesPanel::panel());
    Route::middleware('web')->group(base_path('docs/routes/web.php'));
    Authenticate::redirectUsing(fn (): string => route('halogen.admin.login'));
    $staff = member(Role::Staff);

    get('/packing-board')->assertRedirect('/admin/login');
    post('/admin/login', ['email' => $staff->email, 'password' => 'password'])->assertRedirect();
    get('/packing-board')->assertOk()->assertSee('Packing board')->assertHeaderMissing('Content-Security-Policy');
});
