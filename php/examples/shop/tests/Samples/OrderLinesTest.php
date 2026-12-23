<?php

declare(strict_types=1);

// #region testing/resources/relation-manager
use App\Admin\OrderResource;
use App\Admin\RelationManagers\OrderItems;
use App\Enums\Role;
use App\Models\Order;
use App\Models\Product;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('adds a product to an order', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();
    $product = Product::query()->firstOrFail();
    $items = $this->panel()->resource(OrderResource::class)->relationManager(OrderItems::class, $order);
    $count = $order->items()->count();

    $items->store(['product_id' => $product->id, 'quantity' => 2, 'unit_price' => $product->price])->assertSaved();

    $items->table()->assertCountTableRecords($count + 1);
});
// #endregion testing/resources/relation-manager
