<?php

declare(strict_types=1);

use App\Admin\CustomerResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Events\OrderPlaced;
use App\Mail\OrderConfirmation;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Notifications\LiveStock;
use Docs\Hooks\Numbered;
use Docs\Policies\CategoryPolicy;
use Docs\Queued\RateLimits;
use Docs\Queued\RateLimits\ResendConfirmation;
use Docs\Queued\SystemDashboard;
use Docs\Realtime;
use Docs\Undo\CancelOrder;
use Docs\Undo\MarkSelectedAsShipped;
use Docs\Undo\OrderResource;
use Halogen\Events\NotificationBroadcast;
use Halogen\Events\RecordsChanged;
use Halogen\Panel;
use Halogen\Resource;
use Halogen\Schema\Status;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Notification;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\freezeTime;
use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\travel;

// The samples of queued actions, live pages, undo and the hooks that write a record.

/** A server for the browser to connect to, which no test reaches. */
function broadcasts(): void
{
    config([
        'broadcasting.default' => 'reverb',
        'broadcasting.connections.reverb' => ['driver' => 'reverb', 'key' => 'key', 'secret' => 'secret', 'app_id' => 'shop', 'options' => ['host' => 'localhost', 'port' => 8080, 'scheme' => 'http']],
    ]);
}

it('queues the backup by its name, once at a time', function () {
    Bus::fake();
    config(['queue.connections.sync.retry_after' => 6 * 60 * 60 + 60]);
    ServesPanel::serve(ServesPanel::panel()->databaseNotifications()->pages([SystemDashboard::class]));
    ServesPanel::signIn(Role::Admin);
    $run = '/admin/actions/back-up';

    post($run)->assertInertiaFlashMissing('toasts');
    post($run)->assertInertiaFlash('toasts.0.status', 'warning');

    Bus::assertBatchCount(1);
});

it('sends three confirmations an hour', function () {
    /** @var TestCase $this */
    Mail::fake();
    freezeTime();
    ServesPanel::serve(ServesPanel::panel()->resources([RateLimits\OrderResource::class]));
    ServesPanel::signIn(Role::Staff);
    $order = Order::query()->has('customer')->firstOrFail();
    $orders = $this->panel()->resource(RateLimits\OrderResource::class);
    foreach (range(1, 3) as $_) {
        $orders->callAction(ResendConfirmation::class, $order)->assertNotified(Status::Success);
    }
    Mail::assertQueued(OrderConfirmation::class, 3);
    travel(20)->minutes();

    $limited = $orders->callAction(ResendConfirmation::class, $order);
    expect($limited->assertTooManyRequests()->json('flash.toasts'))->toEqual(data_get(decoded(json_decode((string) file_get_contents(scene('actions/queued-actions/rate-limits-1')))), 'toasts'));
    Mail::assertQueued(OrderConfirmation::class, 3);
});

it('takes back a shipment', function () {
    /** @var TestCase $this */
    ServesPanel::serve(ServesPanel::panel()->resources([OrderResource::class]));
    ServesPanel::signIn(Role::Staff);
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();

    $this->panel()->resource(OrderResource::class)->callBulkAction(MarkSelectedAsShipped::class, [$order])->assertSaved();
    expect($order->refresh()->status)->toBe(OrderStatus::Shipped);

    post(toastButton())->assertRedirect();
    expect($order->refresh()->status)->toBe(OrderStatus::Pending)->and($order->shipped_at)->toBeNull();
});

it('cancels an order, and opens it again', function () {
    /** @var TestCase $this */
    ServesPanel::serve(ServesPanel::panel()->resources([OrderResource::class]));
    ServesPanel::signIn(Role::Staff);
    $order = Order::query()->where('status', OrderStatus::Pending)->has('items')->firstOrFail();
    $item = $order->items()->firstOrFail();
    $stock = fn (): int => Product::query()->findOrFail($item->product_id)->stock;
    $before = $stock();

    $this->panel()->resource(OrderResource::class)->callAction(CancelOrder::class, $order)->assertNotified(Status::Success, 'Order cancelled.');
    expect($order->refresh()->status)->toBe(OrderStatus::Cancelled)->and($stock())->toBe($before + $item->quantity);

    post(toastButton())->assertRedirect();
    expect($order->refresh()->status)->toBe(OrderStatus::Pending)->and($stock())->toBe($before);
});

it('keeps a cancelled order closed when its items have gone', function () {
    /** @var TestCase $this */
    ServesPanel::serve(ServesPanel::panel()->resources([OrderResource::class]));
    ServesPanel::signIn(Role::Staff);
    $order = Order::query()->where('status', OrderStatus::Pending)->has('items')->firstOrFail();
    $this->panel()->resource(OrderResource::class)->callAction(CancelOrder::class, $order);
    $undo = toastButton();
    Product::query()->update(['stock' => 0]);

    post($undo);

    expect($order->refresh()->status)->toBe(OrderStatus::Cancelled);
});

it('tells the open lists of a change', function () {
    /** @var TestCase $this */
    broadcasts();
    Event::fake([RecordsChanged::class]);
    ServesPanel::serve(Realtime\Snippets::live()->resources([Realtime\OrderResource::class]));
    ServesPanel::signIn(Role::Staff);
    $order = Order::query()->firstOrFail();

    $this->panel()->resource(Realtime\OrderResource::class)->update($order, ['number' => 'A-1'])->assertSaved();

    $this->assertRecordBroadcast(Realtime\OrderResource::class, $order);
});

it('serves the panels of the page about live data', function (Closure $panel, string $resource) {
    /** @var Closure(): Panel $panel */
    /** @var class-string<Resource<*>> $resource */
    broadcasts();
    ServesPanel::serve($panel()->resources([$resource]));
    ServesPanel::signIn(Role::Staff);

    get('/admin/'.(new $resource)->slug())->assertOk();
})->with([
    [Realtime\Snippets::identity(...), Realtime\OrderResource::class],
    [Realtime\Snippets::stored(...), Realtime\Storefront\OrderResource::class],
    [ServesPanel::panel(...), Realtime\Polling\ProductResource::class],
    [Realtime\Snippets::live(...), Realtime\Badge\OrderResource::class],
]);

it('broadcasts an order of the storefront on the channel that the list hears', function () {
    expect((new OrderPlaced(1))->broadcastOn()->name)->toBe('private-storefront.orders');
});

it('counts the pending orders in the menu', function () {
    expect((new Realtime\Badge\OrderResource)->navigationBadge()?->label)->toBe((string) Order::query()->where('status', OrderStatus::Pending)->count());

    Order::query()->update(['status' => OrderStatus::Shipped]);
    expect((new Realtime\Badge\OrderResource)->navigationBadge())->toBeNull();
});

it('draws a dashboard that hears of the orders', function () {
    broadcasts();
    ServesPanel::serve(Realtime\Snippets::live()->pages([Realtime\ShopDashboard::class])->resources([Realtime\OrderResource::class]));
    ServesPanel::signIn(Role::Staff);

    get('/admin')->assertOk();
});

it('tells the admin at once', function () {
    /** @var TestCase $this */
    Event::fake([NotificationBroadcast::class]);
    Notification::fake();
    $admin = member(Role::Admin);
    $product = Product::query()->firstOrFail();
    $order = Order::query()->firstOrFail();

    get('/admin/login');
    LiveStock::low($admin, $product);
    Realtime\ShippingNews::shipped($order, $admin);

    $this->assertNotificationBroadcast($admin, "{$product->name} is running low");
    $this->assertDatabaseNotificationSent($admin, "{$product->name} is running low");
    $this->assertNotificationBroadcast($admin, "Order #{$order->number} shipped");
});

it('gives an order of the team the next number', function () {
    /** @var TestCase $this */
    ServesPanel::serve(ServesPanel::panel()->resources([Numbered\OrderResource::class, CustomerResource::class]));
    ServesPanel::signIn(Role::Staff);
    $last = Order::query()->latest('id')->firstOrFail();

    $this->panel()->resource(Numbered\OrderResource::class)
        ->store(['customer_id' => Customer::query()->firstOrFail()->id, 'total' => '20', 'shipping_country' => 'Vietnam', 'placed_at' => '2026-12-01T10:00:00Z'])
        ->assertSaved();

    expect(Order::query()->latest('id')->firstOrFail()->number)->toBe((string) ((int) $last->number + 1));
});

it('lets the admins alone take the whole list', function (string $ability) {
    Gate::policy(Category::class, CategoryPolicy::class);

    expect(Gate::forUser(member(Role::Admin))->allows($ability, Category::class))->toBeTrue()
        ->and(Gate::forUser(member(Role::Staff))->allows($ability, Category::class))->toBeFalse();
})->with(['export', 'import']);
