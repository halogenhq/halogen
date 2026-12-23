<?php

declare(strict_types=1);

// #region test-and-deploy/test-extensions/assistant-decline
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\MessageStatus;
use Halogen\Testing\Reply;
use Tests\TestCase;

it('leaves an order whose delete was declined', function () {
    /** @var TestCase $this */
    $this->actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $order = Order::query()->firstOrFail();
    $provider = $this->fakeAssistant(
        Reply::call('delete-record', ['resource' => 'orders', 'key' => $order->number]),
        Reply::text("I left order {$order->number} as it is."),
    );
    $assistant = $this->panel()->assistant();

    $asked = $assistant->send("Delete order {$order->number}");
    $assistant->decline($asked, 'The customer paid for it.')
        ->assertStatus(MessageStatus::Completed)
        ->assertText("I left order {$order->number} as it is.");
    expect($order->fresh())->not->toBeNull();
    $provider->assertPrompted('The customer paid for it.');
});
// #endregion test-and-deploy/test-extensions/assistant-decline

beforeEach(fn () => servesAssistant());
