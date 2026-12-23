<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/6
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('keeps the other address when a save is stale', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();
    $orders = $this->panel()->resource(OrderResource::class);
    /** @var array<string, mixed> $input */
    $input = $orders->edit($order)->prop('record');

    $orders->update($order, [...$input, 'shipping_country' => 'Norway'])->assertSaved();
    $orders->update($order, [...$input, 'shipping_country' => 'Thailand'])
        ->assertInertiaFlash('conflict.theirs.shipping_country', 'Norway');

    expect($order->refresh()->shipping_country)->toBe('Norway');
});
// #endregion test-and-deploy/test-resources/6
