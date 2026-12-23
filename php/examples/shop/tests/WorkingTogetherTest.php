<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Events\OrderPlaced;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\OrderItem;
use App\Models\Product;
use App\Models\Tag;
use App\Models\User;
use App\Notifications\StockAlerts;
use Docs\Collaboration;
use Docs\Notifications;
use Docs\Policies;
use Docs\QueuedActions;
use Docs\Realtime;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Declarations;
use Halogen\Discussions\DiscussionEmail;
use Halogen\Events\NotificationBroadcast;
use Halogen\Http\NoRecord;
use Halogen\Panel;
use Halogen\PanelPage;
use Halogen\Resource;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Storage;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\postJson;

/**
 * Shop's panel with the resource in place of its own of the model.
 *
 * @param  class-string<\Halogen\Resource<*>>  $resource
 * @param  list<class-string<PanelPage>>  $pages
 */
function serveTogether(Panel $panel, string $resource, Role $role, array $pages = []): void
{
    $shops = [
        Order::class => OrderResource::class,
        Customer::class => CustomerResource::class,
        Product::class => ProductResource::class,
        Category::class => CategoryResource::class,
        OrderItem::class => OrderItemResource::class,
        Tag::class => TagResource::class,
    ];
    /** @var \Halogen\Resource<*> $served */
    $served = app()->make($resource);
    $others = array_diff_key($shops, [$served->model() => true]);
    ServesPanel::serve($panel->resources([$resource, ...array_values($others)])->pages($pages));
    ServesPanel::signIn($role);
}

function reverb(): void
{
    config()->set('broadcasting.default', 'reverb');
    config()->set('broadcasting.connections.reverb', ['driver' => 'reverb', 'key' => 'shop-key', 'secret' => 'shop-secret', 'app_id' => 'shop', 'options' => ['host' => 'localhost', 'port' => 8080, 'scheme' => 'http']]);
}

it('backs up the orders on a queue of its own, one run at a time', function () {
    /** @var Definition<NoRecord, NoInput> $definition */
    $definition = new Definition;
    (new QueuedActions\BackUpOrders)->definition($definition);
    Storage::fake();
    (new QueuedActions\BackUpOrders)->handle(new NoInput);

    expect([$definition->queue, $definition->timeout, $definition->isQueued, $definition->isExclusive])->toBe(['backups', 21_600, true, true]);
    Storage::assertExists('backups/orders.json');
});

it('words the toast of a fourth confirmation as its preview does', function () {
    Mail::fake();
    $scene = decoded(json_decode((string) file_get_contents(scene('actions/queued-actions/rate-limits-1'))));
    $order = Order::query()->whereHas('customer')->firstOrFail();

    expect((new QueuedActions\ResendConfirmation)->handle($order, new NoInput)->notification?->toSchema()->title)->toStartWith('Confirmation sent to ')
        ->and(QueuedActions\ResendConfirmation::tooSoon(40)->toArray())->toEqual(data_get($scene, 'toasts.0'));
});

it('declares the lists and the dashboard that follow the shop\'s work', function (Resource $resource) {
    app(Declarations::class)->checkWithSchema([$resource, new CustomerResource]);

    expect($resource->model())->toBe(Order::class);
})->with([
    [fn (): Resource => new Realtime\Refresh\OrderResource],
    [fn (): Resource => new Realtime\Storefront\OrderResource],
    [fn (): Resource => new Realtime\Badge\OrderResource],
]);

it('follows the storefront\'s orders', function () {
    reverb();
    serveTogether(Realtime\Snippets::broadcasting(), Realtime\Storefront\OrderResource::class, Role::Staff);
    $event = new OrderPlaced($order = Order::query()->firstOrFail());

    expect($event->broadcastOn()->name)->toBe('private-storefront.orders')->and($event->broadcastWith())->toBe(['order_id' => $order->id]);
    expect((string) get('/admin/orders')->assertOk()->getContent())->toContain('storefront.orders');
});

it('asks for the stock every 30 seconds as its preview does, without the button that PHP has not', function () {
    serveTogether(ServesPanel::panel(), Realtime\ProductResource::class, Role::Staff);
    $scene = decoded(json_decode((string) file_get_contents(scene('panels/realtime/live-data-5'))));
    $table = decoded(get('/admin/products')->assertOk()->inertiaProps('resource.table'));

    expect($table['pollingInterval'])->toBe(data_get($scene, 'resource.table.pollingInterval'))->and($table['columns'])->toEqual(data_get($scene, 'resource.table.columns'));
});

it('shows the pages of the shop\'s work', function () {
    reverb();
    serveTogether(Realtime\Snippets::identities(), OrderResource::class, Role::Admin, [Realtime\ShopDashboard::class]);
    $admin = member(Role::Admin);

    expect(json_encode(get('/admin')->assertOk()->inertiaProps(), JSON_UNESCAPED_SLASHES))->toContain("{$admin->name} (Admin)")->toContain("/avatars/{$admin->id}.png");
});

it('tells the open pages', function () {
    reverb();
    Event::fake([NotificationBroadcast::class]);
    serveTogether(Notifications\Snippets::broadcasting(), ProductResource::class, Role::Admin);
    get('/admin/products')->assertOk();
    $product = Product::query()->firstOrFail();
    $order = Order::query()->firstOrFail();
    Realtime\Snippets::tellShipped($order, member(Role::Admin));
    StockAlerts::tellLowStock(member(Role::Admin), $product);

    TestCase::assertNotificationBroadcast(member(Role::Admin), "Order #{$order->number} shipped");
    TestCase::assertNotificationBroadcast(member(Role::Admin), "{$product->name} is running low");
    expect(member(Role::Admin)->notifications()->sole()->data)->toMatchArray(['title' => "{$product->name} is running low"]);
});

it('lets the admins write a description together until the product is archived', function (Closure $panel) {
    /** @var TestCase $this */
    Gate::policy(Product::class, Policies\ProductPolicy::class);
    /** @var Panel $written */
    $written = $panel();
    serveTogether($written, Collaboration\Writing\ProductResource::class, Role::Admin);
    $products = $this->panel()->resource(Collaboration\Writing\ProductResource::class);
    [$active, $archived] = Product::query()->limit(2)->get()->all();
    $active->forceFill(['status' => ProductStatus::Active])->save();
    $archived->forceFill(['status' => ProductStatus::Archived])->save();

    $products->draft($active, 'description')->assertOk();
    $products->draft($archived, 'description')->assertForbidden();
})->with([[Collaboration\Snippets::drafts(...)], [Collaboration\Snippets::retention(...)]]);

it('closes the discussion of an order that shipped', function (string $policy) {
    /** @var TestCase $this */
    /** @var class-string $policy */
    Gate::policy(Order::class, $policy);
    serveTogether(Collaboration\Snippets::discussions(), Collaboration\OrderResource::class, Role::Staff);
    $orders = $this->panel()->resource(Collaboration\OrderResource::class);
    $open = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $shipped = Order::query()->where('status', OrderStatus::Shipped)->firstOrFail();
    $posted = $orders->postMessage($open, 'The customer called.')->assertCreated()->json('message.id');
    assert(is_string($posted));

    $orders->postMessage($shipped, 'Where is it?')->assertForbidden();
    $orders->discussion($shipped)->assertOk()->assertJsonMissingPath('canPost');
    ServesPanel::signIn(Role::Admin);
    $orders->discussion($open)->assertOk()->assertJsonPath('messages.0.canDelete', true);
})->with([
    [Collaboration\OrderPolicy::class],
    [Policies\OrderPolicy::class],
]);

it('talks the day\'s parcels over at the shipping desk', function () {
    Gate::define('moderate-shipping-desk', fn (User $user): bool => $user->isAdmin());
    serveTogether(Collaboration\Snippets::discussions(), Collaboration\OrderResource::class, Role::Staff, [Collaboration\ShippingDeskPage::class]);

    get('/admin/shipping-desk')->assertOk();
    postJson('/admin/shipping-desk/discussion', ['body' => 'The carrier comes at four.', 'mentions' => []])->assertCreated();
    ServesPanel::signIn(Role::Admin);
    expect(get('/admin/shipping-desk')->assertOk()->inertiaProps('discussion'))->toMatchArray(['url' => '/admin/shipping-desk/discussion', 'canPost' => true]);
});

it('finds a colleague by their email', function () {
    serveTogether(Collaboration\Snippets::search(), Collaboration\OrderResource::class, Role::Staff);
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();

    $found = get("/admin/orders/{$order->number}/discussion/mentions?search=".urlencode(member(Role::Admin)->email))->assertOk();
    expect((string) $found->getContent())->toContain(member(Role::Admin)->name);
});

it('emails a mention', function () {
    /** @var TestCase $this */
    Mail::fake();
    serveTogether(Collaboration\Snippets::mail(), Collaboration\OrderResource::class, Role::Staff);
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $this->panel()->resource(Collaboration\OrderResource::class)->postMessage($order, 'Can we ship this one today?', [member(Role::Admin)])->assertCreated();

    Mail::assertSent(DiscussionEmail::class, fn (DiscussionEmail $mail): bool => $mail->hasTo(member(Role::Admin)->email));
});
