<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Category;
use App\Models\Order;
use App\Models\OrderItem;
use App\Models\Product;
use App\Models\User;
use Docs\ActivityLog;
use Docs\CommandPalette;
use Docs\Extending;
use Docs\GlobalSearch;
use Docs\RenderHooks;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Panel;
use Halogen\Resource;
use Illuminate\Console\Scheduling\Event;
use Illuminate\Console\Scheduling\Schedule;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Route;
use Tests\Samples\History;
use Tests\Samples\Stepper;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\getJson;

// The samples of the global search, the command palette, the activity log, render hooks and the panel's own routes.

/**
 * @param  list<class-string<Resource<*>>>  $resources
 * @return array<array-key, mixed> The first result of the resource's group.
 */
function firstFound(TestCase $test, array $resources, string $search, string $resource): array
{
    ServesPanel::serve(ServesPanel::panel()->resources($resources));
    ServesPanel::signIn(Role::Staff);
    $groups = collect($test->panel()->globalSearch($search))->keyBy('resource');

    return decoded($groups[$resource]->results[0]);
}

it('describes an order, and leads to its row', function () {
    /** @var TestCase $this */
    $order = Order::query()->with('customer')->firstOrFail();

    expect(firstFound($this, [GlobalSearch\Details\OrderResource::class], $order->number, 'orders')['details'])->toBe([
        ['label' => 'Customer', 'value' => $order->customer?->name],
        ['label' => 'Total', 'value' => "\${$order->total}"],
    ])->and(firstFound($this, [GlobalSearch\Titles\OrderResource::class], $order->number, 'orders'))->toMatchArray([
        'title' => "Order #{$order->number}",
        'url' => url("/admin/orders?search={$order->number}"),
    ]);
});

it('writes to a customer, and lists their orders', function () {
    /** @var TestCase $this */
    $order = Order::query()->with('customer')->firstOrFail();
    $customer = $order->customer ?? throw new LogicException;
    $actions = firstFound($this, [GlobalSearch\Links\CustomerResource::class, GlobalSearch\OrderResource::class], $customer->email, 'customers')['actions'];

    expect(data_get($actions, '*.url'))->toBe(["mailto:{$customer->email}", url('/admin/orders?'.http_build_query(['filter' => ['customer' => $customer->id]]))])
        ->and(data_get($actions, '1.openUrlInNewTab'))->toBeTrue();
    $listed = get("/admin/orders?filter[customer]={$customer->id}")->assertOk()->inertiaProps('records.total');
    expect($listed)->toBe($customer->orders()->count());
});

it('finds the item of an order under it', function () {
    /** @var TestCase $this */
    $item = OrderItem::query()->with(['order', 'product'])->latest('id')->firstOrFail();

    expect(firstFound($this, [GlobalSearch\CustomerResource::class, GlobalSearch\OrderResource::class, GlobalSearch\OrderItemResource::class], (string) $item->product?->name, 'order-items'))->toMatchArray([
        'title' => $item->product?->name,
        'url' => url("/admin/orders/{$item->order?->number}/order-items/{$item->id}/edit"),
        'details' => [['label' => 'Order', 'value' => "#{$item->order?->number}"]],
    ]);
});

it('matches a whole phrase, and limits what it shows', function () {
    /** @var TestCase $this */
    $product = Product::query()->where('name', 'like', '% %')->firstOrFail();
    ServesPanel::serve(ServesPanel::panel()->resources([GlobalSearch\Phrase\ProductResource::class, GlobalSearch\Limits\OrderResource::class]));
    ServesPanel::signIn(Role::Staff);

    expect($this->panel()->globalSearch($product->name))->toHaveCount(1)
        ->and($this->panel()->globalSearch(implode(' ', array_reverse(explode(' ', $product->name)))))->toBe([])
        ->and($this->panel()->globalSearch('100')[1]->results)->toHaveCount(5);
});

it('puts the order of exactly that number first', function () {
    /** @var TestCase $this */
    Order::query()->oldest('id')->firstOrFail()->forceFill(['number' => '10'])->save();
    ServesPanel::serve(ServesPanel::panel()->resources([GlobalSearch\Ranking\OrderResource::class]));
    ServesPanel::signIn(Role::Staff);

    expect($this->panel()->globalSearch('10')[0]->results[0]->title)->toBe('10');
});

it('searches the handbook', function () {
    /** @var TestCase $this */
    ServesPanel::serve(GlobalSearch\Snippets::handbook());
    ServesPanel::signIn(Role::Staff);

    expect(decoded($this->panel()->globalSearch('REFUND')))->toEqual([
        ['label' => 'Handbook', 'provider' => 'handbook', 'results' => [['title' => 'Refunds and returns', 'url' => 'https://handbook.example.com/refunds']]],
    ]);
});

it('opens the palette with the keys of the panel', function (Panel $panel, ?array $search, array $others = []) {
    /** @var list<class-string<Resource<*>>> $others */
    ServesPanel::serve($panel->resources([GlobalSearch\CustomerResource::class, ...$others]));
    ServesPanel::signIn(Role::Staff);

    expect(decoded(get('/admin/customers')->assertOk()->inertiaProps('panel'))['globalSearch'] ?? null)->toBe($search);
})->with([
    [fn (): Panel => GlobalSearch\Snippets::palette(), ['debounce' => 300, 'keyBindings' => 'mod+k mod+/']],
    [fn (): Panel => GlobalSearch\Snippets::off(), null],
    [fn (): Panel => CommandPalette\Snippets::keys(), ['debounce' => 300, 'keyBindings' => 'mod+k /'], [OrderItemResource::class, ProductResource::class, CategoryResource::class, TagResource::class]],
    [fn (): Panel => CommandPalette\Snippets::off(), null],
]);

it('gives the admins a page of every entry, and each a link to their own', function (Panel $panel, string $label, string $url) {
    Gate::define('view-activity', fn (User $user): bool => $user->isAdmin());
    History::serve($panel);
    ServesPanel::signIn(Role::Admin);
    get('/admin/activity')->assertOk();
    $items = fn (): array => Arr::flatten(array_column(decoded(get('/admin/orders')->inertiaProps('panel.navigation')), 'items'), 1);
    expect(array_column($items(), 'url', 'label'))->toHaveKey($label, url(str_replace('{id}', (string) member(Role::Admin)->id, $url)));

    ServesPanel::signIn(Role::Staff);
    get('/admin/activity')->assertForbidden();
    expect(array_column($items(), 'label'))->not->toContain($label);
})->with([
    [fn (): Panel => ActivityLog\Snippets::page(), 'Activity', '/admin/activity'],
    [fn (): Panel => ActivityLog\Snippets::own(), 'My changes', '/admin/activity?'.rawurlencode('filter[user_id][0]').'={id}'],
]);

it('lets the admins export the page of every entry', function () {
    Gate::define('view-activity', fn (User $user): bool => $user->isAdmin());
    Gate::define('export-activity', fn (User $user): bool => $user->isAdmin());
    History::serve(ActivityLog\Snippets::export());
    ServesPanel::signIn(Role::Admin);

    expect(get('/admin/activity')->assertOk()->inertiaProps('resource.table.exporter.formats'))->toBe(['csv']);
});

it('keeps the log for a year', function () {
    Gate::define('view-activity', fn (User $user): bool => $user->isAdmin());
    History::serve(ActivityLog\Snippets::log());
    foreach ([366, 364] as $days) {
        ActivityLogEntry::query()->forceCreate(['panel' => 'admin', 'event' => 'login', 'changes' => [], 'created_at' => now()->subDays($days)]);
    }

    expect(Artisan::call('halogen:prune'))->toBe(0);

    expect(ActivityLogEntry::query()->count())->toBe(1);
});

it('leaves the categories out of the log, and restores an order for whoever reads its history', function () {
    /** @var TestCase $this */
    Gate::policy(Order::class, ActivityLog\OrderPolicy::class);
    ServesPanel::serve(ServesPanel::panel()->activityLog()->resources([ActivityLog\OrderResource::class, ActivityLog\CategoryResource::class]));
    ServesPanel::signIn(Role::Admin);
    $order = Order::query()->firstOrFail();
    $category = Category::query()->firstOrFail();

    $this->panel()->resource(ActivityLog\CategoryResource::class)->update($category, ['name' => 'Audio'])->assertRedirect();
    $this->panel()->resource(ActivityLog\OrderResource::class)->update($order, ['number' => $order->number, 'notes' => 'Ring twice'])->assertRedirect();
    $this->assertActivityLogged('updated', $order);
    expect($category->refresh()->name)->toBe('Audio')->and(ActivityLogEntry::query()->count())->toBe(1);

    $entry = ActivityLogEntry::query()->firstOrFail();
    $restore = "/admin/orders/{$order->number}/activity/{$entry->id}/restore";
    getJson($restore)->assertOk();
    ServesPanel::signIn(Role::Staff);
    getJson($restore)->assertForbidden();
});

it('logs the work of a job', function () {
    /** @var TestCase $this */
    History::serve();
    $product = Product::query()->firstOrFail();

    dispatch(new ActivityLog\RequestProductIndex($product, member(Role::Admin)));

    $this->assertActivityLogged('index_requested', $product, by: member(Role::Admin));
});

it('prunes every hour', function () {
    require dirname(__DIR__).'/docs/routes/prune.php';

    $event = collect(app(Schedule::class)->events())->sole(fn (Event $event): bool => str_contains((string) $event->command, 'halogen:prune'));
    expect($event->expression)->toBe('0 * * * *');
});

it('shows a guest whom to ask', function () {
    Stepper::publish('halogen/elements.js');
    ServesPanel::serve(RenderHooks\Snippets::loginHelp());

    expect(decoded(get('/admin/login')->assertOk()->inertiaProps('panel.renderHooks')))->toEqual([
        ['hook' => 'loginFormAfter', 'component' => 'LoginHelp', 'props' => ['contact' => 'olivia@example.com']],
    ]);
});

it('draws on the pages of the products alone', function () {
    Stepper::publish('halogen/elements.js');
    ServesPanel::serve(RenderHooks\Snippets::priceNote()->resources([CategoryResource::class, TagResource::class, OrderItemResource::class, OrderResource::class, CustomerResource::class]));
    ServesPanel::signIn(Role::Admin);

    expect(decoded(get('/admin/products/create')->assertOk()->inertiaProps('panel.renderHooks')))->toEqual([[
        'hook' => 'pageHeaderHeadingAfter', 'component' => 'PriceNote', 'props' => ['text' => 'Prices include sales tax.'],
        'pages' => ['Halogen/Resources/Create', 'Halogen/Resources/Edit'], 'resources' => ['products'],
    ]]);
});

it('counts for the user and the record of the page', function () {
    /** @var TestCase $this */
    Stepper::publish('halogen/elements.js');
    $schemas = resource_path('js/halogen');
    ServesPanel::serve(RenderHooks\Snippets::ordersToShip());
    ServesPanel::signIn(Role::Staff);
    expect($this->panel()->assertRenderHookProps('OrdersToShip', "{$schemas}/orders-to-ship.schema.json"))
        ->toBe(['count' => Order::query()->whereIn('status', [OrderStatus::Pending, OrderStatus::Processing])->count()]);

    ServesPanel::serve(RenderHooks\Snippets::productSales()->resources([CategoryResource::class, TagResource::class, OrderItemResource::class, OrderResource::class, CustomerResource::class]));
    ServesPanel::signIn(Role::Admin);
    $product = Product::query()->has('orderItems')->firstOrFail();
    expect($this->panel()->assertRenderHookProps('ProductSales', "{$schemas}/product-sales.schema.json", "products/{$product->slug}/edit"))->toBe(['orderLines' => $product->orderItems()->count()]);
});

it('answers the routes of the panel to its team', function () {
    ServesPanel::serve(Extending\Snippets::routes());
    get('/admin/pending-orders')->assertRedirect('/admin/login');
    ServesPanel::signIn(Role::Staff);

    get('/admin/pending-orders')->assertOk()->assertContent((string) Order::query()->where('status', OrderStatus::Pending)->count());
});

it('sends whoever is logged in from the login of the application to the panel', function () {
    ServesPanel::serve(Extending\Snippets::boot());
    Route::get('/login', fn (): string => 'Log in')->middleware(['web', 'guest']);
    ServesPanel::signIn(Role::Staff);

    get('/login')->assertRedirect('/admin');
});
