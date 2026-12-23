<?php

declare(strict_types=1);

// #region tables/saved-views/tabs-5
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('holds the pending orders in the Pending tab', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $pending = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $shipped = Order::query()->where('status', OrderStatus::Shipped)->firstOrFail();
    $tab = $this->panel()->resource(OrderResource::class)->tab('pending');

    $tab->search($pending->number)->index()->assertCanSeeTableRecords($pending);
    $tab->search($shipped->number)->index()->assertCanNotSeeTableRecords($shipped);
});
// #endregion tables/saved-views/tabs-5
