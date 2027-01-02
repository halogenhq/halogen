<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\ShippingRatesPage;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Category;
use App\Models\Order;
use Docs\Labels\Heading;
use Docs\Tables\Board;
use Docs\Tables\Calendar;
use Docs\Tables\ClientSide;
use Docs\Tables\Editable;
use Docs\Tables\EmptyList;
use Docs\Tables\Planner;
use Docs\Tables\Reordering;
use Docs\Tables\Tabs;
use Docs\Tables\Tree;
use Docs\Tables\Views;
use Docs\Widgets\Placed;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Http;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\post;

// The samples of the lists that write their records in a layout of their own.

/** @param class-string<Halogen\Resource<*>> $resource */
function servesList(string $resource, Role $role = Role::Admin): void
{
    ServesPanel::serve(ServesPanel::panel()->resources([$resource]));
    ServesPanel::signIn($role);
}

it('lists what the preview of a whole resource shows', function (string $resource, string $url, string $id) {
    /** @var class-string<Halogen\Resource<*>> $resource */
    servesList($resource);
    $table = decoded(get("/admin/{$url}")->assertOk()->inertiaProps('resource.table'));
    $scene = data_get(decoded(json_decode((string) file_get_contents(scene($id)))), 'resource.table');

    expect(drawnAs($scene, array_diff_key($table, ['locales' => true])))->toEqual($scene);
})->with([
    [Board\OrderResource::class, 'orders', 'tables/board/1'],
    [Calendar\ProductResource::class, 'products', 'tables/calendar/1'],
    [Editable\ProductResource::class, 'products', 'tables/editable-cells/1'],
    [EmptyList\ProductResource::class, 'products', 'tables/layout/empty-state-2'],
    [Reordering\CategoryResource::class, 'categories', 'tables/reordering/1'],
    [Tabs\OrderResource::class, 'orders', 'tables/saved-views/tabs-1'],
    [ClientSide\CategoryResource::class, 'categories', 'tables/custom-data/client-side-1'],
    [Tree\CategoryResource::class, 'categories', 'tables/tree/1'],
    [Tree\MenuCategoryResource::class, 'categories', 'tables/tree/reorder'],
]);

it('lets an admin alone reopen a delivered order', function (Role $role, bool $isMoved) {
    $samples = require dirname(__DIR__).'/docs/tables/board.php';
    ServesPanel::signIn($role);
    $order = Order::query()->where('status', OrderStatus::Delivered)->firstOrFail();

    $answer = $samples['tables/board/can-move']->board?->answer($order, OrderStatus::Pending, member($role));

    expect($answer?->allowed())->toBe($isMoved)
        ->and($answer?->message())->toBe($isMoved ? null : 'Only an admin reopens a delivered order.');
})->with([[Role::Admin, true], [Role::Staff, false]]);

it('opens the menu with a top-level category, and says which', function () {
    /** @var TestCase $this */
    servesList(Reordering\HookedCategoryResource::class);
    $child = Category::query()->whereNotNull('parent_id')->firstOrFail();
    $others = Category::query()->whereKeyNot($child)->orderBy('position')->get()->all();
    $list = $this->panel()->resource(Reordering\HookedCategoryResource::class);

    $list->reorder([$child, ...$others])->assertForbidden();
    $list->reorder([...$others, $child])->assertInertiaFlash('toasts.0.title', "{$others[0]->name} opens the store's menu");

    expect((new Reordering\Menu)->categories()->modelKeys())->toBe([...array_map(fn (Category $category): mixed => $category->getKey(), $others), $child->id]);
});

it('shares a view of the orders for an admin alone', function () {
    Gate::policy(Order::class, Views\OrderPolicy::class);
    ServesPanel::serve((new Views\AdminPanelProvider(app()))->panel()->resources([Tabs\OrderResource::class]));
    $view = ['name' => 'To pack', 'query' => 'tab=pending', 'shared' => true];

    ServesPanel::signIn(Role::Staff);
    post('/admin/orders/saved-views', $view)->assertForbidden();
    ServesPanel::signIn(Role::Admin);
    post('/admin/orders/saved-views', $view)->assertRedirect();
    ServesPanel::signIn(Role::Staff);

    expect(data_get(decoded(get('/admin/orders')->assertOk()->inertiaProps('savedViews')), 'views.*.name'))->toBe(['To pack']);
});

it("sorts and pages the carrier's rates", function () {
    Http::fake(['api.carrier.example/*' => Http::response([
        ['service' => 'Overnight', 'price' => '24.5', 'days' => 1],
        ['service' => 'Ground', 'price' => '9', 'days' => 5],
        ['service' => 'Economy', 'price' => '9', 'days' => 8],
    ])]);
    ServesPanel::serve(ServesPanel::panel()->pages([ShippingRatesPage::class]));
    ServesPanel::signIn(Role::Staff);
    $rates = fn (string $query): mixed => data_get(decoded(get("/admin/shipping-rates?{$query}")->assertOk()->inertiaProps('table')), 'records');

    expect(data_get($rates(''), 'data.*.service'))->toBe(['Economy', 'Ground'])
        ->and(data_get($rates('table[page]=2'), 'data.*.service'))->toBe(['Overnight'])
        ->and(data_get($rates('table[sort]=-price'), 'data.*.service'))->toBe(['Overnight', 'Economy'])
        ->and(data_get($rates(''), 'total'))->toBe(3);
});

it('puts the calendar of the products on a dashboard, as its preview does', function () {
    /** @var TestCase $this */
    ServesPanel::serve(ServesPanel::panel()->resources([Calendar\ProductResource::class])->pages([Placed\EmptyDashboard::class])->widgets([Calendar\Sales::class]));
    ServesPanel::signIn(Role::Admin);
    $data = decoded($this->panel()->widgetData(Calendar\Sales::class));
    $scene = data_get(decoded(json_decode((string) file_get_contents(scene('tables/calendar/widget')))), 'data.preview');

    foreach (['resource.table.columns', 'resource.table.calendar', 'query.layout', 'query.calendar'] as $part) {
        expect(data_get($data, $part))->toEqual(data_get($scene, $part));
    }
});

it('puts the planner of the products in a list and on a dashboard, as its previews do', function () {
    /** @var TestCase $this */
    ServesPanel::serve(ServesPanel::panel()->resources([CategoryResource::class, Planner\ProductResource::class])->pages([Placed\EmptyDashboard::class])->widgets([Planner\SalesByCategory::class]));
    ServesPanel::signIn(Role::Admin);
    $table = decoded(get('/admin/products')->assertOk()->inertiaProps('resource.table'));
    $list = data_get(decoded(json_decode((string) file_get_contents(scene('tables/planner/1')))), 'resource.table');
    $data = decoded($this->panel()->widgetData(Planner\SalesByCategory::class));
    $widget = data_get(decoded(json_decode((string) file_get_contents(scene('tables/planner/widget')))), 'data.preview');

    expect(drawnAs($list, array_diff_key($table, ['locales' => true])))->toEqual($list);
    foreach (['resource.table.columns', 'resource.table.planner', 'query.layout', 'query.planner'] as $part) {
        expect(data_get($data, $part))->toEqual(data_get($widget, $part));
    }
});

it('says when orders ship, and that one has', function () {
    servesList(Heading\OrderResource::class);
    $edit = fn (OrderStatus $status): mixed => get('/admin/orders/'.Order::query()->where('status', $status)->firstOrFail()->number.'/edit')->assertOk()->inertiaProps('heading');

    expect(data_get(get('/admin/orders')->inertiaProps('heading'), 'subheading'))->toBe('Paid orders ship within two working days.')
        ->and(data_get($edit(OrderStatus::Shipped), 'subheading'))->toStartWith('This order has shipped')
        ->and($edit(OrderStatus::Pending))->toBeNull();
});
