<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Customer;
use App\Models\Order;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\post;

it('boots its panel', function () {
    TestCase::assertPanelBoots();
});

it('records who placed an order', function () {
    $olivia = member(Role::Admin);
    actingAs($olivia);

    post('/admin/orders', [
        'number' => '90001',
        'customer_id' => (string) Customer::query()->firstOrFail()->id,
        'total' => '120.00',
        'shipping_country' => 'United States',
        'placed_at' => '2026-12-01T09:00:00Z',
        'shipping_method' => 'standard',
        'gift_wrap' => false,
        'status' => 'pending',
    ])->assertSessionHasNoErrors()->assertRedirect();

    expect(Order::query()->where('number', '90001')->firstOrFail()->user_id)->toBe($olivia->id);
});

it('lets an admin alone delete an order', function (Role $role, bool $isDeleted) {
    $order = Order::query()->firstOrFail();

    actingAs(member($role));
    post('/admin/orders/bulk-actions/delete', ['keys' => [$order->number], 'input' => []], ['X-Inertia' => 'true']);

    expect($order->fresh() === null)->toBe($isDeleted);
})->with([[Role::Admin, true], [Role::Staff, false]]);
