<?php

declare(strict_types=1);

use App\Admin\CouponResource;
use App\Admin\CustomerResource;
use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Mail\OrderConfirmation;
use App\Models\Category;
use App\Models\Coupon;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Models\ProductPhoto;
use App\Models\Redemption;
use App\Models\Scopes\ActiveScope;
use App\Models\Store;
use App\Models\Supplier;
use App\Models\User;
use Docs\Appearance\OrderResource;
use Docs\Authorization;
use Docs\Hooks;
use Docs\Installation\AdminPanelProvider;
use Docs\Labels;
use Docs\Lenses;
use Docs\Nested;
use Docs\Pages;
use Docs\Policies;
use Docs\Resources;
use Docs\Stores\PhotoResource;
use Docs\Stores\ProductPhotoPolicy;
use Docs\Subcategories;
use Docs\Tables;
use Docs\Tenancy;
use Docs\Trash;
use Docs\Users\Development\AppServiceProvider;
use Halogen\Declarations;
use Halogen\Http\ActionSchema;
use Halogen\Http\FormChoices;
use Halogen\Http\ListTables;
use Halogen\Http\RecordForm;
use Halogen\Http\ResourceSchema;
use Halogen\PanelProvider;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\ServiceProvider;
use Illuminate\Testing\PendingCommand;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\artisan;

// The samples of docs/app, which are classes rather than one form or table.

/** @return \Halogen\Resource<*> */
function resource(string $class): Resource
{
    return app()->make($class);
}

beforeEach(function () {
    Gate::policy(Customer::class, Policies\CustomerPolicy::class);
    Gate::policy(Order::class, Policies\OrderPolicy::class);
    Gate::policy(Product::class, Policies\ProductPolicy::class);
    Gate::policy(Trash\Customer::class, Trash\CustomerPolicy::class);
    Gate::policy(Docs\Models\Product::class, Trash\ProductPolicy::class);
    Gate::policy(ProductPhoto::class, ProductPhotoPolicy::class);
    Gate::policy(User::class, Policies\UserPolicy::class);
    foreach ([Coupon::class, Redemption::class, Supplier::class] as $model) {
        Gate::policy($model, Policies\StorePolicy::class);
    }
});

$classes = [
    Authorization\CustomerResource::class,
    Authorization\EveryProduct\ProductResource::class,
    Authorization\OrderResource::class,
    Authorization\ProductResource::class,
    Docs\Databases\OrderResource::class,
    Hooks\CategoryResource::class,
    Hooks\CustomerResource::class,
    Hooks\Extra\OrderResource::class,
    Hooks\Featured\ProductResource::class,
    Hooks\Fill\OrderResource::class,
    Hooks\OrderResource::class,
    Hooks\ProductResource::class,
    Hooks\Trash\ProductResource::class,
    Lenses\ProductResource::class,
    Trash\ProductResource::class,
    Labels\Filtered\CategoryResource::class,
    Labels\Heading\OrderResource::class,
    Labels\UserResource::class,
    Pages\Cancel\OrderResource::class,
    Pages\Catalog\ProductResource::class,
    Pages\Creating\CustomerResource::class,
    Pages\InModal\CategoryResource::class,
    Pages\Locked\OrderResource::class,
    Pages\OneSection\ProductResource::class,
    Pages\Packing\OrderResource::class,
    Pages\PackingSlip\OrderResource::class,
    Pages\Reading\OrderResource::class,
    Pages\Simple\CategoryResource::class,
    Pages\SlideOver\CategoryResource::class,
    Pages\Spending\CustomerResource::class,
    Pages\Tabs\OrderResource::class,
    Pages\Unpaid\OrderResource::class,
    Pages\Version\OrderResource::class,
    Resources\CustomerResource::class,
    Tables\Board\OrderResource::class,
    Tables\Calendar\ProductResource::class,
    Tables\ClientSide\CategoryResource::class,
    Tables\Editable\ProductResource::class,
    Tables\EmptyList\ProductResource::class,
    Tables\Reordering\CategoryResource::class,
    Tables\Reordering\HookedCategoryResource::class,
    Tables\Tabs\OrderResource::class,
    Tables\Tree\CategoryResource::class,
    Tables\Tree\MenuCategoryResource::class,
    PhotoResource::class,
];

it('declares what a panel can serve', function (string $class) {
    $resource = resource($class);
    app(Declarations::class)->checkWithSchema($resource->model() === Customer::class ? [$resource] : [$resource, new CustomerResource]);

    expect($resource->model())->toBeString();
})->with($classes);

it('declares what a panel with stores can serve', function () {
    $panel = (new Tenancy\AdminPanelProvider(app()))->panel()->definition();
    app(Declarations::class)->checkWithSchema([
        new CouponResource, new Tenancy\RedemptionResource, new Tenancy\SupplierResource, new Tenancy\CategoryResource,
    ], $panel);

    expect($panel->tenant)->toBe(Store::class);
});

it('builds the page that the preview shows', function (string $class, string $id) {
    actingAs(member(Role::Staff))->get('/admin/orders');
    $scene = decoded(json_decode((string) file_get_contents(scene($id))));
    $resource = resource($class);
    $fields = app(RecordForm::class)->fields($resource, null);
    $form = app(ActionSchema::class)->form($resource, $fields, null);
    $schema = decoded(app(ResourceSchema::class)->of($resource, $form, app(ListTables::class)->of($resource), app(FormChoices::class)->grant()));

    if ($resource->resolveForm()->fields !== []) {
        expect($schema['form'])->toEqual($scene['form'] ?? $scene['resource']['form'] ?? null);
    }
    if (isset($scene['resource'])) {
        expect($schema)->toMatchArray(array_diff_key($scene['resource'], ['form' => null, 'table' => null]))
            ->and(data_get($schema, 'table.columns'))->toEqual($scene['resource']['table']['columns']);
    }
})->with([
    [OrderResource::class, 'resources/pages/5'],
    [Authorization\OrderResource::class, 'users-and-access/authorization/field-authorization-1'],
    [PhotoResource::class, 'resources/record-stores/2'],
    [Hooks\Fill\OrderResource::class, 'resources/lifecycle-hooks/4'],
    [Trash\CustomerResource::class, 'resources/soft-deletes/3'],
    [Trash\ProductResource::class, 'resources/soft-deletes/trashed-filter-1'],
    [Labels\UserResource::class, 'resources/labels-and-urls/1'],
    [Pages\Cancel\OrderResource::class, 'resources/pages/edit-page-5'],
    [Pages\Catalog\ProductResource::class, 'tables/index/2'],
    [Pages\Creating\CustomerResource::class, 'resources/creating-records/form'],
    [Pages\InModal\CategoryResource::class, 'resources/pages/view-page-5'],
    [Pages\OneSection\ProductResource::class, 'resources/pages/edit-page-7'],
    [Pages\Reading\OrderResource::class, 'resources/pages/view-page-3'],
    [Pages\Simple\CategoryResource::class, 'resources/pages/simple-resources-1'],
    [Pages\Spending\CustomerResource::class, 'tables/column-basics/1'],
    [Pages\Tabs\OrderResource::class, 'resources/pages/3'],
    [Pages\Unpaid\OrderResource::class, 'resources/pages/1'],
]);

it('builds the list of a lens and of a nested resource that the previews show', function () {
    actingAs(member(Role::Staff))->get('/admin/orders');
    $order = Order::query()->firstOrFail();
    /** @var resource<Model> $orders */
    $orders = resource(Nested\OrderResource::class);
    $items = new Nested\OrderItemResource;
    $items->nestIn($orders);
    $products = new Lenses\ProductResource;
    $columns = fn (string $id): mixed => data_get(decoded(json_decode((string) file_get_contents(scene($id)))), 'resource.table.columns');
    $of = function (Resource $resource): mixed {
        $form = app(ActionSchema::class)->form($resource, app(RecordForm::class)->fields($resource, null), null);

        return data_get(decoded(app(ResourceSchema::class)->of($resource, $form, app(ListTables::class)->of($resource), app(FormChoices::class)->grant())), 'table.columns');
    };

    expect($of($products->through($products->resolveLenses()[0])))->toEqual($columns('resources/lenses/1'))
        ->and($of($items->under($order)))->toEqual($columns('resources/relation-managers/nested-resources-1'));
});

it('keeps a customer whose order has to ship', function () {
    $customer = Customer::query()->whereRelation('orders', 'status', OrderStatus::Pending)->firstOrFail();

    expect(fn () => (new Hooks\CustomerResource)->beforeDelete($customer))->toThrow(ConflictHttpException::class, 'Ship or cancel them first.');
});

it('dates a shipment', function () {
    $orders = new Hooks\OrderResource;

    expect($orders->mutateBeforeCreate(['status' => 'shipped', 'shipped_at' => null])['shipped_at'])->not->toBeNull()
        ->and($orders->mutateBeforeCreate(['status' => 'shipped', 'shipped_at' => '2026-12-01'])['shipped_at'])->toBe('2026-12-01')
        ->and($orders->mutateBeforeCreate(['status' => 'shipped']))->not->toHaveKey('shipped_at')
        ->and($orders->mutateBeforeCreate(['status' => 'pending', 'shipped_at' => null])['shipped_at'])->toBeNull();
});

it('suggests when an order without a time was shipped', function () {
    $order = Order::query()->where('status', OrderStatus::Shipped)->firstOrFail();

    expect((new Hooks\Fill\OrderResource)->mutateBeforeFill($order, ['shipped_at' => null])['shipped_at'])->toEqual($order->placed_at);
});

it('emails the customer a confirmation, unless the form says not to', function (bool $isSent) {
    Mail::fake();
    $customer = Customer::query()->firstOrFail();
    $order = Order::query()->firstOrFail()->replicate(['number'])->forceFill(['number' => 'A-1', 'customer_id' => $customer->id]);
    $order->save();

    (new Hooks\Extra\OrderResource)->onInputs($order, ['send_confirmation' => $isSent]);

    $isSent ? Mail::assertQueued(OrderConfirmation::class, $customer->email) : Mail::assertNothingQueued();
})->with([true, false]);

it('waits for the menu to publish, and reloads it', function () {
    Cache::put('storefront.menu', 'old');
    $categories = new Hooks\CategoryResource;
    $categories->afterSave(new Category);
    expect(Cache::has('storefront.menu'))->toBeFalse();

    Cache::put('storefront.publishing', true);
    expect(fn () => $categories->beforeSave(new Category))->toThrow(ConflictHttpException::class);
});

it('keeps one product on the home page', function () {
    [$old, $next] = Product::query()->limit(2)->get()->all();
    $old->forceFill(['featured' => true])->save();
    $next->forceFill(['featured' => true])->save();
    (new Hooks\Featured\ProductResource)->afterSave($next);

    expect(Product::query()->where('featured', true)->pluck('id')->all())->toBe([$next->id]);
});

it('keeps the archived products from the staff', function (Role $role, bool $isSeen) {
    Product::query()->firstOrFail()->forceFill(['status' => ProductStatus::Archived, 'stock' => 3])->save();
    $archived = fn (): bool => (new Authorization\ProductResource)->scopedQuery()->where('status', ProductStatus::Archived)->exists();

    $low = Product::query()->where('stock', '<', 10)->unless($isSeen, fn (Builder $query) => $query->whereNot('status', ProductStatus::Archived));
    actingAs(member($role));

    expect($archived())->toBe($isSeen)
        ->and((new Policies\ViewsProduct)->view(member($role), Product::query()->where('status', ProductStatus::Archived)->firstOrFail()))->toBe($isSeen)
        ->and((new Authorization\Stock(new Authorization\ProductResource))->runningOut())->toBe($low->count());
})->with([[Role::Admin, true], [Role::Staff, false]]);

it('lists the products that the store hides', function () {
    $archived = Product::query()->firstOrFail()->forceFill(['status' => ProductStatus::Archived]);
    $archived->save();
    Product::addGlobalScope(new ActiveScope);

    try {
        expect(Product::query()->whereKey($archived->id)->exists())->toBeFalse()
            ->and((new Authorization\EveryProduct\ProductResource)->scopedQuery()->whereKey($archived->id)->exists())->toBeTrue();
    } finally {
        Product::clearBootedModels();
    }
});

it('decides who opens the panel', function (string $provider, bool $admin, bool $staff) {
    /** @var class-string<ServiceProvider> $provider */
    $rule = new $provider(app());
    if ($rule instanceof PanelProvider) {
        $rule->register();
        $rule->callBootingCallbacks();
    } else {
        app()->register($rule);
    }

    expect(Gate::forUser(member(Role::Admin))->allows('open-admin'))->toBe($admin)
        ->and(Gate::forUser(member(Role::Staff))->allows('open-admin'))->toBe($staff);
})->with([
    [AdminPanelProvider::class, true, false],
    [Docs\Installation\Generated\AdminPanelProvider::class, true, true],
    [AppServiceProvider::class, true, true],
    [Docs\Users\Refusal\AppServiceProvider::class, true, false],
    [Docs\Users\Team\AppServiceProvider::class, true, true],
]);

it('gives each user their stores', function () {
    $create = fn (string $name): Store => tap((new Store)->forceFill(['name' => $name, 'slug' => strtolower($name)]), fn (Model $store) => $store->save());
    $home = $create('Home');
    $audio = $create('Audio');
    $user = Tenancy\Choosing\User::query()->findOrFail(member(Role::Staff)->id);
    $user->stores()->attach($home);

    expect($user->panelTenants()->pluck('name')->all())->toBe(['Home'])
        ->and($user->canAccessTenant($home))->toBeTrue()
        ->and($user->canAccessTenant($audio))->toBeFalse();

    $admin = Tenancy\Choosing\User::query()->findOrFail(member(Role::Admin)->id);
    expect($admin->panelTenants()->pluck('name')->all())->toBe(['Audio', 'Home'])
        ->and($admin->defaultTenant()?->is($home))->toBeTrue()
        ->and(app(Tenancy\StoreReport::class)->coupons())->toBe(0);
});

it('lists the categories under another', function () {
    $child = Category::query()->whereNotNull('parent_id')->firstOrFail();

    expect(Subcategories::under((string) $child->parent_id))->toHaveKey($child->id, $child->name);
});

it('cancels the orders that wait for their payment, for an admin alone', function () {
    $old = Order::query()->firstOrFail();
    $old->forceFill(['status' => OrderStatus::Pending, 'placed_at' => now()->subWeeks(3)])->save();
    $waiting = Order::query()->where('status', OrderStatus::Pending)->where('placed_at', '<', now()->subWeeks(2))->count();

    $result = app(Pages\Unpaid\CancelUnpaidOrders::class)->handle();

    expect(json_encode($result->notification?->toSchema()))->toContain("Cancelled {$waiting} unpaid orders.")
        ->and($old->refresh()->status)->toBe(OrderStatus::Cancelled)
        ->and(Gate::forUser(member(Role::Staff))->allows('cancelUnpaid', Order::class))->toBeFalse()
        ->and(Gate::forUser(member(Role::Admin))->allows('cancelUnpaid', Order::class))->toBeTrue();
});

it('cancels an open order', function () {
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    expect(Gate::forUser(member(Role::Staff))->allows('cancel', $order))->toBeTrue();

    (new Pages\Cancel\CancelOrder)->handle($order);

    expect($order->refresh()->status)->toBe(OrderStatus::Cancelled)
        ->and(Gate::forUser(member(Role::Staff))->inspect('cancel', $order)->message())->toBe('Only a pending or processing order is cancelled.');
});

it('sets a password from the server', function () {
    require dirname(__DIR__).'/docs/routes/password.php';
    $user = member(Role::Staff);
    $set = artisan('user:password', ['email' => $user->email]);
    assert($set instanceof PendingCommand);
    $set->expectsQuestion('New password', 'replacement-password')->assertSuccessful();
    $set->run();

    expect(Hash::check('replacement-password', $user->refresh()->password))->toBeTrue();
});
