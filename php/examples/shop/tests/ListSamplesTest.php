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
use App\Models\Order;
use App\Models\OrderItem;
use App\Models\Product;
use Docs\Models\Carousel;
use Docs\Models\Guide;
use Docs\Models\GuideStep;
use Docs\Models\Slide;
use Docs\Policies\StorePolicy;
use Docs\Repeaters;
use Docs\Repeaters\Guides;
use Halogen\Declarations;
use Illuminate\Support\Facades\Gate;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\patch;

// The samples of lists whose items are related records.

it('declares what a panel with their resources can serve', function () {
    foreach ([Guide::class, GuideStep::class, Carousel::class, Slide::class] as $model) {
        Gate::policy($model, StorePolicy::class);
    }
    app(Declarations::class)->checkWithSchema([
        new Guides\GuideResource, new Guides\GuideStepResource, new Guides\CarouselResource, new Guides\SlideResource,
        new ProductResource, new CategoryResource, new OrderResource, new OrderItemResource, new CustomerResource, new TagResource,
    ]);
    foreach ([new Repeaters\OrderResource, new Repeaters\Checked\OrderResource] as $orders) {
        app(Declarations::class)->checkWithSchema([$orders, new ProductResource, new OrderItemResource, new CategoryResource, new TagResource]);
    }
})->throwsNoExceptions();

it('takes the stock of an added item, and puts it back when the item goes', function () {
    app()->bind(OrderResource::class, Repeaters\OrderResource::class);
    actingAs(member(Role::Admin));
    $order = Order::query()->has('items')->firstOrFail();
    $product = Product::query()->where('stock', '>', 5)->firstOrFail();
    $items = $order->items()->get(['id', 'product_id', 'quantity', 'unit_price'])->toArray();

    patch("/admin/orders/{$order->number}", ['items' => [...$items, ['product_id' => $product->id, 'quantity' => 2, 'unit_price' => '10.00']]], ['If-Match' => '*'])->assertSessionHasNoErrors();
    expect($product->fresh()?->stock)->toBe($product->stock - 2);

    patch("/admin/orders/{$order->number}", ['items' => $items], ['If-Match' => '*'])->assertSessionHasNoErrors();
    expect($product->fresh()?->stock)->toBe($product->stock);
});

it('sends an order with a changed item back to pending, and keeps the items of a shipped one', function () {
    app()->bind(OrderResource::class, Repeaters\Checked\OrderResource::class);
    actingAs(member(Role::Admin));
    $order = Order::query()->whereNotNull('shipped_at')->has('items')->firstOrFail();
    $items = $order->items()->get(['id', 'product_id', 'quantity', 'unit_price'])->toArray();

    patch("/admin/orders/{$order->number}", ['items' => []], ['If-Match' => '*']);
    expect(OrderItem::query()->whereBelongsTo($order)->count())->toBe(count($items));

    $changed = $order->items()->get()->map(fn (OrderItem $item): array => [...$item->only(['id', 'product_id', 'unit_price']), 'quantity' => 9]);
    patch("/admin/orders/{$order->number}", ['items' => $changed->all()], ['If-Match' => '*'])->assertSessionHasNoErrors();
    expect($order->fresh()?->status)->toBe(OrderStatus::Pending);
});
