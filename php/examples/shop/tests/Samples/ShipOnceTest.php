<?php

declare(strict_types=1);

// #region test-and-deploy/test-actions/1
use App\Admin\Actions\MarkAsShipped;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\Status;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('ships a pending order once', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $orders = $this->panel()->resource(OrderResource::class);

    $orders->callAction(MarkAsShipped::class, $order)
        ->assertNotified(Status::Success, "Order #{$order->number} shipped.");
    expect($order->refresh()->status)->toBe(OrderStatus::Shipped)
        ->and($order->shipped_at)->not->toBeNull();

    $orders->callAction(MarkAsShipped::class, $order)->assertForbidden();
});
// #endregion test-and-deploy/test-actions/1
