<?php

declare(strict_types=1);

// #region test-and-deploy/index/2
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('shows only the pending orders in the Pending tab', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $pending = Order::query()->where('status', OrderStatus::Pending)->latest('placed_at')->firstOrFail();
    $shipped = Order::query()->where('status', OrderStatus::Shipped)->latest('placed_at')->firstOrFail();

    $this->panel()->resource(OrderResource::class)
        ->tab('pending')
        ->index()
        ->assertTableColumnExists('number')
        ->assertCanSeeTableRecords($pending)
        ->assertCanNotSeeTableRecords($shipped);
});
// #endregion test-and-deploy/index/2
