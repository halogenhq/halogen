<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region panels/collaboration/discussions-7
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Discussions\DiscussionReason;
use Illuminate\Support\Facades\Bus;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('tells an admin that a colleague mentioned them', function () {
    /** @var TestCase $this */
    Bus::fake();
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();

    $this->panel()->resource(OrderResource::class)
        ->postMessage($order, 'Can we ship this one today?', mentions: [$admin])
        ->assertCreated();

    $this->assertDiscussionDelivered($admin, DiscussionReason::Mention);
});

it('links the mention to the order', function () {
    /** @var TestCase $this */
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();

    $this->panel()->resource(OrderResource::class)->postMessage($order, 'Can we ship this one today?', mentions: [$admin]);

    expect($admin->notifications()->sole()->data)
        ->toHaveKey('actions.0.url', "/admin/orders/{$order->number}");
});
// #endregion panels/collaboration/discussions-7

beforeEach(fn () => DiscussedOrders::serve());
