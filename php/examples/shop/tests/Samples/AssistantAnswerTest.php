<?php

declare(strict_types=1);

// #region test-and-deploy/test-extensions/assistant-answer
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\MessageStatus;
use Halogen\Testing\Reply;
use Tests\TestCase;

it('answers from the orders', function () {
    /** @var TestCase $this */
    $this->actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();
    $order->forceFill(['notes' => 'Leave it with the neighbour at 12.'])->save();
    $provider = $this->fakeAssistant(
        Reply::call('list-records', ['resource' => 'orders', 'search' => $order->number]),
        Reply::text("Order {$order->number} waits to ship."),
    );

    $this->panel()->assistant()->send('Which orders wait to ship?')
        ->assertStatus(MessageStatus::Completed)
        ->assertToolCalled('list-records')
        ->assertNothingProposed()
        ->assertText("Order {$order->number} waits to ship.");
    $provider->assertPrompted($order->number)
        ->assertNotPrompted('Leave it with the neighbour');
});
// #endregion test-and-deploy/test-extensions/assistant-answer

beforeEach(fn () => servesAssistant());
