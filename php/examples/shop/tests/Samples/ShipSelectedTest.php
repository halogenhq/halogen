<?php

declare(strict_types=1);

// #region test-and-deploy/test-actions/3
use App\Admin\Actions\MarkSelectedAsShipped;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\Status;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('ships the open orders of a selection', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $pending = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $delivered = Order::query()->where('status', OrderStatus::Delivered)->firstOrFail();

    $this->panel()->resource(OrderResource::class)
        ->callBulkAction(MarkSelectedAsShipped::class, [$pending, $delivered])
        ->assertNotified(Status::Warning, 'Mark as shipped: done for 1, skipped 1.');

    expect($pending->refresh()->status)->toBe(OrderStatus::Shipped)
        ->and($delivered->refresh()->status)->toBe(OrderStatus::Delivered);
});
// #endregion test-and-deploy/test-actions/3
