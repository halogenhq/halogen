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
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\OrderItem;
use App\Models\Product;
use App\Models\Tag;
use App\Models\User;
use Docs\Collaboration;
use Docs\Policies;
use Halogen\Discussions\DiscussionEmail;
use Halogen\Panel;
use Halogen\PanelPage;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Mail;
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
