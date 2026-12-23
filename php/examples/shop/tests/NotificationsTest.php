<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\Product;
use App\Notifications\OrderCancelled;
use App\Notifications\StockAlerts;
use Docs\Notifications\MarkAsShipped;
use Docs\Notifications\Messages;
use Docs\Notifications\ProductResource;
use Docs\Notifications\Snippets;
use Halogen\Action\NoInput;
use Halogen\Notification;
use Halogen\Panel;
use Halogen\Schema\Status;
use Illuminate\Notifications\DatabaseNotification;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Schedule;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\travel;

/** @return array<string, Closure(): Notification> */
function notifications(): array
{
    /** @var array<string, Closure(): Notification> */
    return require dirname(__DIR__).'/docs/panels/notifications.php';
}

it('looks as the preview shows it', function (string $id) {
    // PHP writes a single paragraph as a line, without its `<p>`.
    $scene = decoded(json_decode(str_replace(['<p>', '</p>\n'], '', (string) file_get_contents(scene($id)))));

    expect(notifications()[$id]()->toArray())->toEqual(data_get($scene, 'toasts.0'));
})->with(array_values(array_filter(array_keys(notifications()), fn (string $id): bool => is_file(scene($id)))));

it('keeps a toast open for ten seconds, and a message unread', function () {
    expect(notifications()['panels/notifications/reference-13']()->toArray())->toMatchArray(['duration' => 10_000])
        ->and(data_get(notifications()['panels/notifications/mark-actions']()->toArray(), 'actions.1'))->toMatchArray(['close' => true, 'markAsUnread' => true]);
});

it('says that an order shipped', function () {
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $result = (new MarkAsShipped)->handle($order, new NoInput);

    expect($order->refresh()->status)->toBe(OrderStatus::Shipped)->and($result->notification?->toArray())->toMatchArray(['title' => "Order #{$order->number} shipped."]);
});

it('warns whoever saves a product with no stock left', function () {
    /** @var TestCase $this */
    ServesPanel::serve(ServesPanel::panel()->resources([ProductResource::class]));
    ServesPanel::signIn(Role::Admin);
    $product = Product::query()->where('status', ProductStatus::Active)->where('stock', '>', 0)->firstOrFail();
    $products = $this->panel()->resource(ProductResource::class);

    $products->update($product, ['name' => $product->name, 'stock' => 0])->assertNotified(Status::Warning, "{$product->name} is out of stock");
});

it('ships an order from the button of a toast', function (Closure $send, string $title) {
    ServesPanel::signIn(Role::Admin);
    get('/admin/orders')->assertOk();
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $send($order);
    $toast = data_get(session('inertia.flash_data'), 'toasts.0');

    expect($toast)->toMatchArray(['title' => "Order #{$order->number} {$title}"]);
    $url = data_get($toast, 'actions.0.runUrl');
    assert(is_string($url));
    post($url);
    expect($order->refresh()->status)->toBe(OrderStatus::Shipped);
})->with([
    [Messages::offerShipping(...), 'created'],
    [Messages::paymentCleared(...), 'is paid'],
]);

it('keeps a message under the bell of an admin', function () {
    ServesPanel::signIn(Role::Admin);
    get('/admin/products')->assertOk();
    $product = Product::query()->firstOrFail();
    StockAlerts::lowStock(member(Role::Admin), $product);

    $message = member(Role::Admin)->notifications()->sole()->data;
    expect($message)->toMatchArray(['title' => "{$product->name} is running low", 'body' => "{$product->stock} left in stock."])
        ->and(data_get($message, 'actions.0.url'))->toEndWith('/edit');
});

it('shows the message of a Laravel notification under the bell', function () {
    Mail::fake();
    ServesPanel::serve(Snippets::bell()->resources([ProductResource::class]));
    ServesPanel::signIn(Role::Admin);
    $order = Order::query()->firstOrFail();
    member(Role::Admin)->notify(new OrderCancelled($order));

    $kept = member(Role::Admin)->notifications()->sole();
    expect($kept->type)->toBe(Notification::TYPE)->and($kept->data)->toMatchArray(['title' => "Order #{$order->number} was cancelled"]);
    expect(get('/admin/products')->assertOk()->inertiaProps('unreadDatabaseNotificationsCount'))->toBe(1);
});

it('deletes the messages that were read long ago', function () {
    $admin = member(Role::Admin);
    foreach (['Read', 'Unread'] as $title) {
        Notification::make($title)->sendToDatabase($admin);
    }
    $admin->notifications()->where('data', 'like', '%"Read"%')->firstOrFail()->markAsRead();
    require dirname(__DIR__).'/docs/routes/console.php';
    travel(91)->days();
    foreach (Schedule::events() as $event) {
        if ($event->getSummaryForDisplay() === 'prune-notifications') {
            $event->run(app());
        }
    }

    expect(DatabaseNotification::query()->sole()->data)->toMatchArray(['title' => 'Unread']);
});

it('places what the panel tells', function (Panel $panel, array $props) {
    ServesPanel::serve($panel->resources([ProductResource::class]));
    ServesPanel::signIn(Role::Admin);

    expect(decoded(get('/admin/products')->assertOk()->inertiaProps('panel')))->toMatchArray($props);
})->with([
    [fn (): Panel => Snippets::toasts(), ['notificationsPosition' => 'top-center']],
    [fn (): Panel => Snippets::everyMinute(), ['databaseNotifications' => ['pollingInterval' => 60_000]]],
    [fn (): Panel => Snippets::withoutPolling(), ['databaseNotifications' => []]],
    [fn (): Panel => Snippets::inSidebar(), ['databaseNotifications' => ['pollingInterval' => 30_000, 'position' => 'sidebar']]],
]);
