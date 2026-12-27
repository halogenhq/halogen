<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region panels/collaboration/assistant-test
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Testing\Reply;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('answers under the order', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();
    $provider = $this->fakeAssistant(Reply::text('It waits for the refund.'));
    $orders = $this->panel()->resource(OrderResource::class);

    $orders->postMessage($order, '@Assistant, why is it late?', asksAssistant: true)->assertCreated();

    $orders->discussion($order)->assertJsonPath('messages.1.body', 'It waits for the refund.');
    $provider->assertPrompted($order->shipping_country)->assertNotPrompted($order->number);
});
// #endregion panels/collaboration/assistant-test

beforeEach(fn () => DiscussedOrders::serveWithAssistant());
