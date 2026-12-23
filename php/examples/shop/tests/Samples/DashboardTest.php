<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/pages-and-widgets-1
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('counts the orders of the month by their status', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    Order::query()->update(['status' => OrderStatus::Shipped, 'placed_at' => now()->subWeek()]);

    $this->panel()->get()
        ->assertProp('dashboard.url', '/admin')
        ->assertWidgetVisible(ShopOverview::class)
        ->assertWidgetVisible(RevenuePerWeek::class);

    $statuses = $this->panel()->widgetData(OrdersByStatus::class);
    expect($statuses['labels'])->toBe(['Pending', 'Processing', 'Shipped', 'Delivered', 'Cancelled'])
        ->and(data_get($statuses, 'datasets.0.data'))->toBe([0, 0, Order::query()->count(), 0, 0]);
});
// #endregion test-and-deploy/test-resources/pages-and-widgets-1
