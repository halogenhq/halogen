<?php

declare(strict_types=1);

// #region test-and-deploy/test-extensions/assistant-shared-context
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Testing\Reply;
use Tests\TestCase;

it('reads the order that the page shares', function () {
    /** @var TestCase $this */
    $this->actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();
    $order->forceFill(['notes' => 'Gift for Ethan, no invoice in the box.'])->save();
    $provider = $this->fakeAssistant(
        Reply::call('get-shared-context'),
        Reply::text('It goes out today.'),
    );

    $this->panel()->assistant()
        ->shareRecord('orders', $order)
        ->send('When does this one ship?')
        ->assertToolCalled('get-shared-context')
        ->assertText('It goes out today.');
    $provider->assertPrompted($order->number)
        ->assertNotPrompted('no invoice in the box');
});
// #endregion test-and-deploy/test-extensions/assistant-shared-context

beforeEach(fn () => servesAssistant());
