<?php

declare(strict_types=1);

use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\Product;
use App\Models\User;
use Docs\Navigation\Badge;
use Docs\Navigation\Cluster;
use Docs\Navigation\Counts;
use Docs\Navigation\Groups;
use Docs\Navigation\Items;
use Docs\Navigation\Links;
use Docs\Navigation\Order as Ordered;
use Docs\Navigation\PerUser;
use Docs\Navigation\Replaced;
use Docs\Navigation\Snippets;
use Docs\Navigation\UserMenu;
use Docs\Testing\OrderResource as OrderResourceOfSamples;
use Halogen\AssetModule;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Schema\Color;
use Halogen\Schema\NavigationBadge;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Gate;
use Tests\ServesPanel;

use function Pest\Laravel\from;
use function Pest\Laravel\get;

/**
 * Each group's items by its label, those without a group first.
 *
 * @return array<string, list<string>>
 */
function sidebar(string $url): array
{
    $shown = [];
    /** @var list<array{label?: string, items: list<array{label: string, children?: list<array{label: string}>}>}> $groups */
    $groups = decoded(get($url)->assertOk()->inertiaProps('panel.navigation'));
    foreach ($groups as $group) {
        foreach ($group['items'] as $item) {
            $shown[$group['label'] ?? ''][] = $item['label'];
            foreach ($item['children'] ?? [] as $child) {
                $shown[$group['label'] ?? ''][] = "{$item['label']} > {$child['label']}";
            }
        }
    }

    return $shown;
}

/**
 * @param  class-string<PanelProvider>|Panel  $panel
 * @return array<string, list<string>>
 */
function navigate(string|Panel $panel, Role $role, string $url): array
{
    ServesPanel::serve($panel);
    ServesPanel::signIn($role);

    return sidebar($url);
}

beforeEach(function () {
    // Shop's own has a relation manager, whose resource the samples leave out.
    app()->bind(OrderResource::class, OrderResourceOfSamples::class);
    Gate::define('cancelUnpaid', fn (User $user): bool => $user->isAdmin());
});

it('files the items in the groups of the panel', function () {
    expect(navigate(Links\AdminPanelProvider::class, Role::Staff, '/admin/orders'))->toBe(['' => ['Orders', 'Customers', 'Storefront'], 'Sales' => ['New order']]);
    expect(navigate(Groups\AdminPanelProvider::class, Role::Admin, '/admin/orders'))->toHaveKey('');
});

it('shows the categories under the products', function () {
    expect(navigate(ServesPanel::panel()->resources([Items\ProductResource::class, Items\CategoryResource::class]), Role::Admin, '/admin/products'))
        ->toBe(['Catalog' => ['Products', 'Products > Categories']]);
    expect(navigate(Replaced\AdminPanelProvider::class, Role::Admin, '/admin/products'))->toBe(['' => ['Products', 'Products > Categories', 'Tags']]);
});

it('builds the sidebar of each user', function () {
    expect(navigate(PerUser\AdminPanelProvider::class, Role::Admin, '/admin/orders'))->toBe(['Sales' => ['Orders', 'Customers'], 'Catalog' => ['Products', 'Categories']])
        ->and(navigate(PerUser\AdminPanelProvider::class, Role::Staff, '/admin/orders'))->toBe(['' => ['Orders', 'Customers', 'Products']]);
});

it('counts the pending orders', function () {
    ServesPanel::serve(ServesPanel::panel()->resources([Badge\OrderResource::class, CustomerResource::class]));
    ServesPanel::signIn(Role::Staff);
    $badge = fn (): ?NavigationBadge => app(Badge\OrderResource::class)->navigationBadge();
    expect($badge()?->label)->toBe((string) Order::query()->where('status', OrderStatus::Pending)->count());

    Order::query()->update(['status' => OrderStatus::Shipped]);
    expect($badge())->toBeNull();
});

it('gathers the catalog in a cluster', function () {
    $public = storage_path('framework/testing/public');
    File::ensureDirectoryExists("{$public}/build");
    File::put("{$public}/build/extensions.js", '');
    app()->usePublicPath($public);
    $panel = ServesPanel::panel()
        ->resources([Cluster\CategoryResource::class, Cluster\ProductResource::class])
        ->pages([Cluster\StockCountPage::class])
        ->assetModules([AssetModule::make('/build/extensions.js')->pages(['StockCount'])]);
    expect(navigate($panel, Role::Admin, '/admin/catalog/products'))->toBe(['' => ['Catalog']]);

    $page = get('/admin/catalog/products');
    expect(array_column((array) $page->inertiaProps('subNavigation'), 'label'))->toBe(['Products', 'Categories', 'Stock Count']);
    get('/admin/catalog/stock-count')->assertOk();
    get('/admin/catalog')->assertRedirect('/admin/catalog/products');
});

it('counts what runs low on the item of the cluster', function () {
    $panel = (new Counts\AdminPanelProvider(app()))->panel();
    ServesPanel::serve($panel);
    ServesPanel::signIn(Role::Admin);
    $badge = $panel->definition()->navigation->items[0]->badge;
    Product::query()->update(['stock' => 9]);
    expect($badge?->__invoke(member(Role::Admin)))->toBeNull();

    Product::query()->oldest('id')->firstOrFail()->forceFill(['stock' => 2])->save();
    expect($badge?->__invoke(member(Role::Admin)))->toEqual(new NavigationBadge('1', Color::Danger, 'Products low on stock'));
});

it('adds links and an action to the user menu', function () {
    ServesPanel::serve(UserMenu\AdminPanelProvider::class);
    ServesPanel::signIn(Role::Admin);
    $groups = (array) get('/admin')->inertiaProps('panel.userMenu.groups');
    expect($groups)->toHaveCount(2);

    Order::query()->where('status', OrderStatus::Pending)->update(['placed_at' => now()->subDays(8)]);
    from('/admin')->post('/admin/user-menu/actions/cancel-unpaid-orders')->assertInertiaFlash('toasts.0.status', 'success');
    expect(Order::query()->where('status', OrderStatus::Pending)->exists())->toBeFalse();

    ServesPanel::signIn(Role::Staff);
    expect((array) get('/admin')->inertiaProps('panel.userMenu.groups'))->toHaveCount(1);
});

it('moves the menus', function (Panel $panel, string $prop, mixed $value) {
    ServesPanel::serve($panel);
    ServesPanel::signIn(Role::Staff);

    expect(get('/admin')->assertOk()->inertiaProps("panel.{$prop}"))->toBe($value);
})->with([
    [fn (): Panel => Snippets::top(), 'topNavigation', true],
    [fn (): Panel => Snippets::hidden(), 'withoutNavigation', true],
    [fn (): Panel => Snippets::tabs(), 'subNavigationPosition', 'top'],
    [fn (): Panel => Snippets::plain(), 'withoutBreadcrumbs', true],
    [fn (): Panel => Snippets::userMenu(), 'userMenu.position', 'sidebar'],
]);

it('names the user with their role, beside their picture', function () {
    ServesPanel::serve(Snippets::identity());
    ServesPanel::signIn(Role::Staff);
    $staff = member(Role::Staff);

    expect(get('/admin')->assertOk()->inertiaProps('auth.user'))->toMatchArray(['name' => "{$staff->name} (Staff)", 'avatarUrl' => "/avatars/{$staff->id}.png"]);
});

it('folds a group from the start', function () {
    ServesPanel::serve(Snippets::collapsed()->resources([Items\ProductResource::class, Items\CategoryResource::class]));
    ServesPanel::signIn(Role::Staff);

    expect(get('/admin/products')->inertiaProps('panel.navigation.0'))->toMatchArray(['label' => 'Catalog', 'collapsed' => true, 'icon' => 'store']);
});

it('arranges the resources by their own options', function () {
    $panel = ServesPanel::panel()->resources([Ordered\CategoryResource::class, Ordered\ProductResource::class, Ordered\TagResource::class, Ordered\OrderResource::class, CustomerResource::class]);
    expect(navigate($panel, Role::Staff, '/admin/tags'))->toBe(['' => ['Orders', 'Customers'], 'Catalog' => ['Products', 'Products > Categories']])
        ->and(app(Ordered\OrderResource::class)->navigationBadge()?->label)->toBe((string) Order::query()->where('status', OrderStatus::Processing)->count());
});
