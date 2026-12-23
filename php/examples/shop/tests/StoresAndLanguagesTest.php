<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\ProductResource;
use App\Admin\ProductTranslations;
use App\Admin\TagResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Coupon;
use App\Models\Order;
use App\Models\Product;
use App\Models\Store;
use App\Models\Subscription;
use App\Models\Supplier;
use Docs\Languages;
use Docs\Panels;
use Docs\Policies\StorePolicy;
use Docs\Tenancy;
use Docs\Tenancy\Billing;
use Docs\Tenancy\Snippets;
use Halogen\Http\PanelRoutes;
use Halogen\Panel;
use Halogen\Panels as PanelRegistry;
use Illuminate\Contracts\Console\Kernel;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Context;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Route;
use Illuminate\Testing\PendingCommand;
use Tests\ServesPanel;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\artisan;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\withHeader;

// What the form of an order chooses from, and what that chooses from.
const OTHERS = [CustomerResource::class, OrderItemResource::class, ProductResource::class, CategoryResource::class, TagResource::class];

/** @param Closure(): Panel $panel */
function built(Closure $panel): Panel
{
    return $panel();
}

/** Serves a panel of the two stores to an admin, who opens both. */
function serveStores(Panel $panel): Tenancy\User
{
    config(['auth.providers.users.model' => Tenancy\User::class]);
    foreach (['view-panel', 'refreshStorefront', 'create-store', 'update-store'] as $ability) {
        Gate::define($ability, fn (Tenancy\User $user): bool => $user->role === Role::Admin);
    }
    foreach ([Coupon::class, Supplier::class] as $model) {
        Gate::policy($model, StorePolicy::class);
    }
    ServesPanel::serve($panel);
    foreach (['Home', 'Audio'] as $name) {
        Store::query()->forceCreate(['name' => $name, 'slug' => strtolower($name)]);
    }
    $admin = Tenancy\User::query()->findOrFail(member(Role::Admin)->id);
    actingAs($admin);

    return $admin;
}

it('serves the panels with stores', function (Closure $panel, string $home) {
    serveStores(built($panel));

    get($home)->assertOk();
})->with([
    'prefix' => [fn (): Panel => Snippets::prefixed(), '/admin/store/audio'],
    'middleware' => [fn (): Panel => Snippets::logged(), '/admin/audio'],
    'links' => [fn (): Panel => Snippets::links(), '/admin/audio'],
    'action' => [fn (): Panel => Snippets::runs(), '/admin/audio'],
    'one store' => [fn (): Panel => Snippets::single(), '/admin/audio'],
    'no menu' => [fn (): Panel => Snippets::bare(), '/admin/audio'],
    'pages' => [fn (): Panel => Snippets::pages(), '/admin/audio/store'],
    'domain' => [fn (): Panel => Snippets::hosts(), 'http://audio.shop.example.com/admin'],
    'billing' => [fn (): Panel => Snippets::billed(), '/admin/audio'],
]);

it('opens a store and edits it', function () {
    $admin = serveStores(Snippets::pages());

    patchJson('/admin/new', ['name' => 'Garden', 'slug' => 'login'])->assertJsonValidationErrors('slug');
    patchJson('/admin/new', ['name' => 'Garden', 'slug' => 'audio'])->assertJsonValidationErrors('slug');
    patchJson('/admin/new', ['name' => 'Garden', 'slug' => 'garden'])->assertRedirect('/admin/garden');
    patchJson('/admin/garden/store', ['name' => 'Garden & Yard'])->assertRedirect();
    expect($admin->stores()->pluck('name')->all())->toBe(['Garden & Yard'])
        ->and(Store::query()->where('slug', 'audio')->sole()->name)->toBe('Audio');
});

it('closes the panel until a store pays, but for the categories', function () {
    Gate::before(fn (): bool => true);
    serveStores(Snippets::closed()->resources([Billing\CategoryResource::class, Tenancy\SupplierResource::class]));
    get('/admin/audio/suppliers')->assertRedirect('/admin/audio/billing');
    getJson('/admin/audio/suppliers')->assertStatus(402);
    get('/admin/audio/categories')->assertOk();
    get('/admin/audio/billing')->assertRedirect('https://billing.example.com/portal/audio');

    Subscription::query()->forceCreate(['store_id' => Store::query()->where('slug', 'audio')->sole()->id, 'ends_at' => now()->addMonth()]);
    app()->forgetScopedInstances();
    get('/admin/audio/suppliers')->assertOk();
    get('/admin/home/suppliers')->assertRedirect('/admin/home/billing');
});

it('serves the billing page at another address', function () {
    serveStores(Snippets::billedAt());

    get('/admin/audio/subscription')->assertRedirect('https://billing.example.com/portal/audio');
});

it('counts the coupons of each store in a command', function () {
    Gate::before(fn (): bool => true);
    serveStores((new Tenancy\AdminPanelProvider(app()))->panel()->resources([Tenancy\CouponResource::class]));
    foreach (['home' => 1, 'audio' => 2] as $slug => $count) {
        foreach (range(1, $count) as $number) {
            Coupon::query()->forceCreate(['store_id' => Store::query()->where('slug', $slug)->sole()->id, 'code' => "SAVE{$number}", 'percent_off' => 10]);
        }
    }
    app(Kernel::class)->registerCommand(app(Tenancy\CouponCounts::class));

    $counted = artisan('coupons:count');
    assert($counted instanceof PendingCommand);
    $counted->expectsOutput('Home: 1')->expectsOutput('Audio: 2')->assertSuccessful();
});

it('labels the open store', function () {
    expect((new Tenancy\Labelled\Store)->currentTenantLabel())->toBe('Current store');
});

it('serves the panels of the page about panels', function (Closure $panel) {
    Gate::define('change-settings', fn (): bool => true);
    ServesPanel::serve(built($panel));
    actingAs(member(Role::Admin));

    get('/admin')->assertOk();
})->with([
    fn (): Panel => Panels\Snippets::timed(),
    fn (): Panel => Panels\Snippets::uncached(),
    fn (): Panel => Panels\Snippets::large(),
    fn (): Panel => Panels\Snippets::errorPages(),
    fn (): Panel => Panels\Snippets::refusal(),
]);

it('answers a route of the application for the users of the panel', function () {
    ServesPanel::serve(Panels\Snippets::counted());
    get('/admin/pending-orders')->assertRedirect('/admin/login');
    actingAs(member(Role::Admin));
    expect(get('/admin/pending-orders')->assertOk()->json())->toBe(Order::query()->where('status', OrderStatus::Pending)->count());
});

it('runs code with the panel that booted', function () {
    ServesPanel::serve(Panels\Snippets::announced());
    actingAs(member(Role::Admin));
    get('/admin')->assertOk();
    expect(Context::get('panel_path'))->toBe('admin');
});

it('opens a panel on its own host, on its first page and on another address', function () {
    actingAs(member(Role::Admin));
    ServesPanel::serve(Panels\Snippets::ownHost());
    get('http://warehouse.example.com/')->assertOk();
    get('/warehouse')->assertNotFound();

    ServesPanel::serve(Panels\Snippets::elsewhere());
    get('/admin')->assertRedirect('https://shop.example.com');

    ServesPanel::serve(Languages\Snippets::orders()->resources(OTHERS)->contentLocale('en', 'English')->translationDriver(ProductTranslations::class));
    get('/admin')->assertRedirect('/admin/orders');
});

it('times each request and keeps the pages of the team out of the browser', function () {
    ServesPanel::serve(Panels\Snippets::timed());
    expect(get('/admin/login')->headers->get('Server-Timing'))->toStartWith('app;dur=');

    ServesPanel::serve(Panels\Snippets::uncached());
    expect(get('/admin/login')->headers->get('Cache-Control'))->toContain('no-cache', 'private');
    actingAs(member(Role::Admin));
    expect(get('/admin')->headers->get('Cache-Control'))->toContain('no-store');
});

it('links to the warehouse', function () {
    Gate::define('open-warehouse', fn (): bool => true);
    ServesPanel::serve(Panels\Snippets::linked()->resources(OTHERS)->contentLocale('en', 'English')->translationDriver(ProductTranslations::class));
    (new Panels\WarehousePanelProvider(app()))->boot(app(PanelRegistry::class), app(PanelRoutes::class));
    Route::getRoutes()->refreshNameLookups();
    actingAs(member(Role::Admin));

    expect(json_encode(get('/admin')->assertOk()->inertiaProps('panel.navigation'), JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR))->toContain('Packing table', '/warehouse/orders');
});

it('tells the packer where the parcel goes', function () {
    $order = Order::query()->firstOrFail();
    expect(Panels\MarkAsShipped::message($order))->toBe("Order #{$order->number} shipped.");
});

it('shares the settings page under another name', function () {
    ServesPanel::serve(Panels\Snippets::rates());
    actingAs(member(Role::Admin));

    expect(get('/warehouse/rates')->assertOk()->inertiaProps('panel.navigation.0.items.0.label'))->toBe('Rates');
});

it('serves the panels of the page about languages', function (Closure $panel, string $locale) {
    ServesPanel::serve(built($panel));
    actingAs(member(Role::Admin));

    expect(get('/admin')->assertOk()->inertiaProps('panel.locale'))->toBe($locale);
})->with([
    [fn (): Panel => Languages\Snippets::vietnamese(), 'vi'],
    [fn (): Panel => Languages\Snippets::spanish(), 'es'],
    [fn (): Panel => Languages\Snippets::columns(), 'es'],
    [fn (): Panel => Languages\Snippets::menu(), 'en'],
    [fn (): Panel => Languages\Snippets::arabic(), 'ar'],
    [fn (): Panel => Languages\Snippets::reworded(), 'en'],
    [fn (): Panel => Languages\Snippets::choice(), 'en'],
    [fn (): Panel => Languages\Snippets::newYork(), 'en'],
    [fn (): Panel => Languages\Snippets::zones(), 'en'],
    [fn (): Panel => Languages\Snippets::spain(), 'en'],
    [fn (): Panel => Languages\Snippets::browser(), 'en'],
]);

it('keeps the chosen language with the user', function () {
    ServesPanel::serve(Languages\Snippets::choice());
    $admin = member(Role::Admin);
    actingAs($admin);
    from('/admin')->put('/admin/locale', ['locale' => 'es'])->assertRedirect('/admin');

    expect($admin->refresh()->locale)->toBe('es')->and(get('/admin')->inertiaProps('panel.locale'))->toBe('es');
});

it('follows the browser where the user has no language', function () {
    ServesPanel::serve(Languages\Snippets::request());
    actingAs(member(Role::Admin));

    expect(withHeader('Accept-Language', 'es-ES,es;q=0.9')->get('/admin')->inertiaProps('panel.locale'))->toBe('es');
    ServesPanel::serve(Languages\Snippets::browser());
    expect(withHeader('Accept-Language', 'es-ES,es;q=0.9')->get('/admin')->inertiaProps('panel.formattingLocale'))->toBe('es-ES');
});

it('writes a text with a value and a day in the zone of the panel', function () {
    $product = Product::query()->firstOrFail();
    expect(Languages\Texts::labels($product, 1))->toBe(["SKU {$product->sku}", '1 unit left'])
        ->and(Languages\Texts::lowStock(3))->toBe('3 units left')
        ->and(Languages\Texts::sku($product))->toBe("SKU {$product->sku}");

    ServesPanel::serve(Languages\Snippets::newYork());
    actingAs(member(Role::Admin))->get('/admin');
    expect(Languages\Texts::placedOn((new Order)->forceFill(['placed_at' => '2026-12-24 03:00:00'])))->toBe('Wednesday 23 December');
});

it('keeps the last page out of what the page asks by itself', function () {
    Route::middleware(['web', Panels\RememberLastPage::class])->get('/remembered', fn (Request $request) => $request->session()->get('last_page'));

    get('/remembered')->assertSee('/remembered');
    getJson('/remembered?poll=1')->assertDontSee('poll');
});
