<?php

declare(strict_types=1);

// #region actions/index/write-an-action-5
use App\Admin\Actions\MarkAsShipped;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\Status;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('lets the staff ship an open order', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();

    actingAs($staff);
    $this->panel()->resource(OrderResource::class)
        ->callAction(MarkAsShipped::class, $order)
        ->assertNotified(Status::Success, "Order #{$order->number} shipped.");

    expect($order->refresh()->status)->toBe(OrderStatus::Shipped);
});
// #endregion actions/index/write-an-action-5
