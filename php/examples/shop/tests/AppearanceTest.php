<?php

declare(strict_types=1);

use Acme\MaintenanceBanner\MaintenanceBanner;
use Acme\MaintenanceBanner\MaintenanceBannerServiceProvider;
use Acme\Svelte\Svelte;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Product;
use App\Models\Tag;
use App\Plugins\StockAlerts;
use App\Plugins\StockAlertsServiceProvider;
use Docs\Appearance\Dark;
use Docs\Appearance\Drawings;
use Docs\Appearance\Environment;
use Docs\Appearance\Fonts;
use Docs\Appearance\Icons;
use Docs\Appearance\Layout;
use Docs\Appearance\OrderResource;
use Docs\Appearance\Palette;
use Docs\Appearance\ProductResource;
use Docs\Appearance\Snippets;
use Docs\Appearance\Teal;
use Docs\Navigation\Cluster;
use Docs\Navigation\Snippets as Menus;
use Docs\Plugins\Added;
use Docs\Plugins\Configured;
use Docs\Plugins\Tagged;
use Docs\Themes\Compiled;
use Docs\Themes\Installed;
use Halogen\InvalidDeclarations;
use Halogen\Panel;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;
use Tests\Samples\Stepper;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\get;

it('dresses the panel as each sample says', function (Panel $panel, string $prop, mixed $value) {
    ServesPanel::serve($panel);

    expect(get('/admin/login')->assertOk()->inertiaProps("panel.{$prop}"))->toEqual($value);
})->with([
    [fn (): Panel => Snippets::name(), 'brandName', 'Shop'],
    [fn (): Panel => Snippets::logo(), 'brandLogoHeight', '1.75rem'],
    [fn (): Panel => Snippets::density(), 'density', 'compact'],
    [fn (): Panel => Snippets::lightOnly(), 'withoutThemeSwitcher', true],
    [fn (): Panel => Snippets::environment(), 'environment', ['label' => 'Testing', 'color' => 'info']],
    [fn (): Panel => Snippets::sidebarWidth(), 'sidebar', ['width' => '18rem', 'collapsedWidth' => '4rem']],
    [fn (): Panel => Snippets::fullyCollapsible(), 'sidebar', ['collapsible' => 'offcanvas']],
    [fn (): Panel => Snippets::breakpoint(), 'sidebar', ['breakpoint' => 'md']],
    [fn (): Panel => (new Environment\AdminPanelProvider(app()))->panel(), 'environment', ['label' => 'Testing', 'color' => 'info']],
    [fn (): Panel => (new Icons\AdminPanelProvider(app()))->panel(), 'icons', ['dashboardNavigationItem' => 'chart-no-axes-column', 'tablesSearchField' => 'text-search']],
    [fn (): Panel => (new Drawings\AdminPanelProvider(app()))->panel(), 'icons', ['dashboardNavigationItem' => 'custom:shop-icons-mark']],
    [fn (): Panel => (new Layout\AdminPanelProvider(app()))->panel(), 'maxContentWidth', '6xl'],
]);

it('writes the look in the page', function (Panel $panel, string ...$held) {
    Stepper::publish('build/halogen/theme.css');
    ServesPanel::serve($panel);

    get('/admin/login')->assertOk()->assertSee(array_values($held), escape: false);
})->with([
    [fn (): Panel => Snippets::primary(), '--primary'],
    [fn (): Panel => (new Palette\AdminPanelProvider(app()))->panel(), '--success'],
    [fn (): Panel => (new Teal\AdminPanelProvider(app()))->panel(), '--custom-teal:#0d9488'],
    [fn (): Panel => (new Fonts\AdminPanelProvider(app()))->panel(), 'href="/fonts/lexend.css"', 'href="/fonts/ibm-plex-mono.css"'],
    [fn (): Panel => (new Dark\AdminPanelProvider(app()))->panel(), 'data-appearance="dark"'],
    [fn (): Panel => Snippets::browserIcons(), 'href="/favicon.svg"', 'href="/apple-touch-icon.png"'],
    [fn (): Panel => Snippets::manifest(), '/admin/manifest.webmanifest', '#10110f'],
    [fn (): Panel => (new Compiled\AdminPanelProvider(app()))->panel(), '/build/halogen/theme.css'],
    [fn (): Panel => (new Installed\AdminPanelProvider(app()))->panel(), '/vendor/acme-halogen-soft-theme/theme.css'],
]);

it('draws the color of its own in the table, and refuses it on a panel without', function () {
    ServesPanel::serve((new Teal\AdminPanelProvider(app()))->panel()->resources([ProductResource::class]));
    ServesPanel::signIn(Role::Staff);
    expect(json_encode(get('/admin/products')->assertOk()->inertiaProps('resource.table.columns')))->toContain('custom:teal');

    expect(fn () => ServesPanel::serve(ServesPanel::panel()->resources([ProductResource::class])))->toThrow(Exception::class, 'teal');
});

it('gives the orders the whole window', function () {
    ServesPanel::serve(ServesPanel::panel()->resources([OrderResource::class]));
    ServesPanel::signIn(Role::Staff);

    expect(get('/admin/orders')->assertOk()->inertiaProps('resource.maxContentWidth'))->toBe('full');
});

it('names the files of a renderer', function () {
    expect((new Svelte)->bundle()->shared())->toMatchArray(['svelte' => 'runtime/svelte.js', '@halogenhq/core' => 'runtime/halogen-core.js']);
});

it('shows an admin how many products run low', function () {
    app()->register(StockAlertsServiceProvider::class);
    Product::query()->update(['status' => ProductStatus::Active, 'stock' => 50]);
    Product::query()->oldest('id')->limit(3)->update(['stock' => 9]);
    $widgets = function (Panel $panel, Role $role): array {
        ServesPanel::serve($panel);
        ServesPanel::signIn($role);

        return decoded(get('/admin')->assertOk()->inertiaProps('dashboard.widgets'));
    };

    $shown = $widgets((new Added\AdminPanelProvider(app()))->panel(), Role::Admin);
    expect(array_column($shown, 'name'))->toContain('low-stock-count')
        ->and(array_column($widgets((new Added\AdminPanelProvider(app()))->panel(), Role::Staff), 'name'))->not->toContain('low-stock-count')
        ->and(array_column($widgets((new Configured\AdminPanelProvider(app()))->panel(), Role::Admin), 'columnSpan', 'name')['low-stock-count'])->toBe(['default' => 1]);
});

it('places the page of a plugin in the cluster that the application names', function () {
    app()->register(StockAlertsServiceProvider::class);
    ServesPanel::serve(Menus::placed()->resources([Cluster\CategoryResource::class, Cluster\ProductResource::class]));
    ServesPanel::signIn(Role::Admin);

    expect(array_column(decoded(get('/admin/catalog/low-stock')->assertOk()->inertiaProps('subNavigation')), 'label'))->toContain('Low Stock');
    get('/admin/low-stock')->assertNotFound();
});

it('refuses a plugin that the panel has', function () {
    $panel = (new Added\AdminPanelProvider(app()))->panel()->plugins([StockAlerts::make()]);

    expect(fn () => $panel->definition())->toThrow(InvalidDeclarations::class, '[stock-alerts] is added twice');
});

it('shows the message of the banner above every page', function () {
    app()->register(MaintenanceBannerServiceProvider::class);
    $hooks = function (): array {
        ServesPanel::serve(ServesPanel::panel()->plugins([MaintenanceBanner::make()]));
        ServesPanel::signIn(Role::Staff);

        return decoded(get('/admin')->assertOk()->inertiaProps('panel.renderHooks') ?? []);
    };
    expect($hooks())->toBe([]);

    config(['acme-halogen-maintenance-banner.message' => 'Back at noon.']);
    expect($hooks())->toEqual([['hook' => 'contentBefore', 'component' => 'MaintenanceBannerNotice', 'props' => ['message' => 'Back at noon.']]]);
    TestCase::assertPluginConforms('acme-halogen-maintenance-banner', dirname(__DIR__).'/docs/maintenance-banner/resources/js/halogen');
    get('/vendor/acme-halogen-maintenance-banner/maintenance-banner.js')->assertOk();
});

it('lists the tags of the model that the application names', function () {
    Tag::query()->forceCreate(['name' => 'Gifts', 'slug' => 'gifts']);
    ServesPanel::serve(Tagged\AdminPanelProvider::class);
    ServesPanel::signIn(Role::Staff);

    expect(json_encode(get('/admin/tags')->assertOk()->inertiaProps()))->toContain('Gifts');
});

it('adds the foreign key once both tables exist', function () {
    Schema::create('posts', fn (Blueprint $table) => $table->id());
    Schema::create('redirects', function (Blueprint $table): void {
        $table->id();
        $table->foreignId('post_id');
    });
    app('migrator')->run([dirname(__DIR__).'/docs/database/samples/2026_12_12_090000_constrain_redirects_to_posts.php']);

    expect(array_column(Schema::getForeignKeys('redirects'), 'foreign_table'))->toBe(['posts']);
});
