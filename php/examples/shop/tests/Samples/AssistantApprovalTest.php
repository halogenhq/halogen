<?php

declare(strict_types=1);

// #region test-and-deploy/test-extensions/assistant-approval
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\MessageStatus;
use Halogen\Testing\Reply;
use Tests\TestCase;

it('ships an order once the staff member approves', function () {
    /** @var TestCase $this */
    $this->actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->where('status', OrderStatus::Processing)->firstOrFail();
    $this->fakeAssistant(
        Reply::call('run-action', ['resource' => 'orders', 'action' => 'mark-as-shipped', 'keys' => [$order->number]]),
        Reply::text("Order {$order->number} is with the carrier."),
    );
    $assistant = $this->panel()->assistant();

    $asked = $assistant->send("Ship order {$order->number}")
        ->assertStatus(MessageStatus::AwaitingApproval)
        ->assertProposed('run-action', [$order->number]);
    expect($order->refresh()->status)->toBe(OrderStatus::Processing);

    $assistant->approve($asked)
        ->assertStatus(MessageStatus::Completed)
        ->assertText("Order {$order->number} is with the carrier.");
    expect($order->refresh()->status)->toBe(OrderStatus::Shipped);
    $assistant->approve($asked)->assertHttpStatus(409);
});
// #endregion test-and-deploy/test-extensions/assistant-approval

beforeEach(fn () => servesAssistant());
