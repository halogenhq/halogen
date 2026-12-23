<?php

declare(strict_types=1);

// #region forms/expressions/live-fields-5
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\Order;
use App\Models\User;
use Halogen\Eloquent\Columns;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('fills the country from the customer', function () {
    /** @var TestCase $this */
    $customer = Customer::query()->firstOrFail();
    $order = new Columns(Order::class);
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());

    $this->panel()->resource(OrderResource::class)
        ->formState($order->customer_id, ['customer_id' => $customer->id])
        ->assertOk()
        ->assertJsonPath('state.shipping_country', $customer->country);
});
// #endregion forms/expressions/live-fields-5

// The page's orders, whose customer fills the country, take the place of Shop's own.
beforeEach(fn () => app()->bind(OrderResource::class, 'Docs\Forms\Live\OrderResource'));
