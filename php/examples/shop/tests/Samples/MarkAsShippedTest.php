<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region getting-started/tutorial-ship/tests-3
use App\Admin\Actions\MarkAsShipped;
use App\Admin\Actions\MarkSelectedAsShipped;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\Status;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

uses(InteractsWithPanels::class, RefreshDatabase::class);

beforeEach(fn () => actingAs(User::factory()->staff()->create()));

it('ships a pending order', function () {
    /** @var TestCase $this */
    $order = Order::factory()->create();

    $this->panel()->resource(OrderResource::class)
        ->callAction(MarkAsShipped::class, $order)
        ->assertNotified(Status::Success, "Order #{$order->number} shipped.");

    expect($order->refresh()->status)->toBe(OrderStatus::Shipped)
        ->and($order->shipped_at)->not->toBeNull();
});

it('never ships a delivered order again', function () {
    /** @var TestCase $this */
    $order = Order::factory()->create(['status' => OrderStatus::Delivered]);

    $this->panel()->resource(OrderResource::class)
        ->callAction(MarkAsShipped::class, $order)
        ->assertForbidden();
});

it('ships the open orders of a selection', function () {
    /** @var TestCase $this */
    $pending = Order::factory()->create();
    $delivered = Order::factory()->create(['status' => OrderStatus::Delivered]);

    $this->panel()->resource(OrderResource::class)
        ->callBulkAction(MarkSelectedAsShipped::class, [$pending, $delivered])
        ->assertNotified(Status::Warning, 'Mark as shipped: done for 1, skipped 1.');

    expect($pending->refresh()->status)->toBe(OrderStatus::Shipped);
});
// #endregion getting-started/tutorial-ship/tests-3

beforeEach(fn () => Tutorial::start());
