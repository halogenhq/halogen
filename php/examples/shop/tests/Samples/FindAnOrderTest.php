<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/1
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('finds an order by its number', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    [$order, $other] = Order::query()->where('status', OrderStatus::Pending)->limit(2)->get();
    $orders = $this->panel()->resource(OrderResource::class);

    $orders->search($order->number)
        ->index()
        ->assertCountTableRecords(1)
        ->assertCanSeeTableRecords($order)
        ->assertCanNotSeeTableRecords($other);

    $orders->edit($order)
        ->assertProp('record.status', 'pending')
        ->assertFormFieldExists('number');
});
// #endregion test-and-deploy/test-resources/1
