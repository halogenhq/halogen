<?php

declare(strict_types=1);

use App\Admin;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\OrderItem;
use App\Models\Product;
use App\Models\User;
use Docs\Tutorial as Chapters;
use Halogen\PanelProvider;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Gate;
use Tests\Samples\Tutorial;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

/** @return array<array-key, mixed> */
function chapterScene(string $id): array
{
    return decoded(json_decode((string) file_get_contents(scene("getting-started/{$id}"))));
}

it('boots the panel of each chapter', function (string $panel) {
    /** @var class-string<PanelProvider> $panel */
    Tutorial::start($panel, [Admin\OrderResource::class => Chapters\Orders\OrderResource::class]);
    actingAs(User::factory()->create());

    get('/admin')->assertOk();
})->with([
    Chapters\SetUp\AdminPanelProvider::class,
    Chapters\Catalog\AdminPanelProvider::class,
    Chapters\Customers\AdminPanelProvider::class,
    Chapters\Orders\AdminPanelProvider::class,
    Chapters\OrderPages\AdminPanelProvider::class,
]);

it('shows the dashboard that each section writes', function (string $dashboard, int $widgets) {
    app()->bind(Admin\Dashboards\ShopDashboard::class, $dashboard);
    actingAs(User::factory()->create());

    expect(get('/admin')->assertOk()->inertiaProps('dashboard.widgets'))->toHaveCount($widgets);
})->with([
    [Chapters\SetUp\ShopDashboard::class, 0],
    [Chapters\Dashboard\Overview\ShopDashboard::class, 1],
    [Chapters\Dashboard\Revenue\ShopDashboard::class, 2],
    [Chapters\Dashboard\ShopDashboard::class, 3],
]);

it('draws the lists that the previews show', function (string $resource, string $sample, string $id) {
    /** @var TestCase $this */
    /** @var class-string<\Halogen\Resource<*>> $resource */
    /** @var class-string<\Halogen\Resource<*>> $sample */
    Tutorial::start(Chapters\Orders\AdminPanelProvider::class, [
        Admin\OrderResource::class => Chapters\Orders\OrderResource::class,
        $resource => $sample,
    ]);
    actingAs(User::factory()->create());

    $drawn = decoded($this->panel()->resource($resource)->index()->prop('resource'));
    $scene = decoded(chapterScene($id)['resource']);

    expect(Arr::get($drawn, 'table.columns'))->toEqual(Arr::get($scene, 'table.columns'))
        ->and(Arr::get($drawn, 'table.tabs'))->toEqual(Arr::get($scene, 'table.tabs'));
})->with([
    [Admin\CategoryResource::class, Chapters\Catalog\CategoryResource::class, 'tutorial/products-10'],
    [Admin\OrderResource::class, Chapters\Orders\OrderResource::class, 'tutorial-orders/7'],
    [Admin\CustomerResource::class, Chapters\Orders\CustomerResource::class, 'tutorial-orders/8'],
]);

it('draws the form of a product and the page of an order that the previews show', function () {
    /** @var TestCase $this */
    Tutorial::start(samples: [Admin\OrderResource::class => Chapters\OrderPages\OrderResource::class]);
    actingAs(User::factory()->create());

    $form = $this->panel()->resource(Admin\ProductResource::class)->create()->prop('resource.form');
    $infolist = $this->panel()->resource(Admin\OrderResource::class)->show(Order::query()->firstOrFail())->prop('resource.infolist');

    expect(decoded($form))->toEqual(chapterScene('tutorial/products-9')['form'])
        ->and(decoded($infolist))->toEqual(chapterScene('tutorial-orders/view-page-1')['infolist']);
});

it('leaves to an admin what the policies say', function (string $policy, string $model, array $staff) {
    /** @var class-string<Model> $model */
    /** @var list<string> $staff */
    Tutorial::start();
    Gate::policy($model, $policy);
    $record = $model::query()->firstOrFail();
    $abilities = ['viewAny' => $model, 'view' => $record, 'create' => $model, 'update' => $record, 'delete' => $record];
    $allowed = fn (User $user): array => array_keys(array_filter($abilities, fn (Model|string $on, string $ability): bool => Gate::forUser($user)->allows($ability, $on), ARRAY_FILTER_USE_BOTH));

    expect($allowed(User::factory()->create()))->toBe(array_keys($abilities))
        ->and($allowed(User::factory()->staff()->create()))->toBe($staff);
})->with([
    [Chapters\Roles\CategoryPolicy::class, Category::class, ['viewAny', 'view']],
    [Chapters\Roles\ProductPolicy::class, Product::class, ['viewAny', 'view']],
    [Chapters\Customers\CustomerPolicy::class, Customer::class, ['viewAny', 'view', 'create', 'update']],
    [Chapters\Orders\OrderPolicy::class, Order::class, ['viewAny', 'view', 'create', 'update']],
    [Chapters\OrderPages\OrderItemPolicy::class, OrderItem::class, ['viewAny', 'view', 'create', 'update', 'delete']],
]);

it('opens the panel to the whole team', function () {
    app()->register(Chapters\SetUp\AppServiceProvider::class);

    expect(Gate::forUser(User::factory()->staff()->create())->allows('open-admin'))->toBeTrue();
});

it('keeps the total of an order the sum of its items', function () {
    /** @var TestCase $this */
    Tutorial::start(samples: [
        Admin\OrderResource::class => Chapters\OrderPages\OrderResource::class,
        Admin\RelationManagers\OrderItems::class => Chapters\OrderPages\OrderItems::class,
    ]);
    actingAs(User::factory()->staff()->create());
    $order = Order::factory()->create();
    $items = $this->panel()->resource(Admin\OrderResource::class)->relationManager(Chapters\OrderPages\OrderItems::class, $order);
    $line = fn (int $quantity): array => ['product_id' => Product::query()->firstOrFail()->id, 'quantity' => $quantity, 'unit_price' => '20.00'];

    $items->store($line(2))->assertSaved();
    $items->store($line(1))->assertSaved();
    expect($order->refresh()->total)->toBe('60.00');

    $item = $order->items()->where('quantity', 2)->firstOrFail();
    $items->update($item, $line(5))->assertSaved();
    expect($order->refresh()->total)->toBe('120.00');

    $items->callAction('delete', $item)->assertSaved();
    expect($order->refresh()->total)->toBe('20.00');
});

it('keeps the total when an item changes on its own pages', function () {
    /** @var TestCase $this */
    Tutorial::start(samples: [
        Admin\OrderResource::class => Chapters\OrderPages\OrderResource::class,
        Admin\OrderItemResource::class => Chapters\OrderPages\OrderItemResource::class,
    ]);
    actingAs(User::factory()->staff()->create());
    [$order, $other] = [Order::factory()->create(), Order::factory()->create()];
    $items = $this->panel()->resource(Admin\OrderItemResource::class);
    $line = fn (Order $order, int $quantity): array => [
        'order_id' => $order->id,
        'product_id' => Product::query()->firstOrFail()->id,
        'quantity' => $quantity,
        'unit_price' => '20.00',
    ];

    $items->store($line($order, 2))->assertSaved();
    $items->store($line($order, 1))->assertSaved();
    expect($order->refresh()->total)->toBe('60.00');

    $item = $order->items()->where('quantity', 2)->firstOrFail();
    $items->update($item, $line($other, 5))->assertSaved();
    expect($item->refresh()->order_id)->toBe($order->id)
        ->and($order->refresh()->total)->toBe('120.00');

    $items->callBulkAction('delete', [$item])->assertSaved();
    expect($order->refresh()->total)->toBe('20.00');
});
