<?php

namespace Database\Factories;

// #region getting-started/tutorial-orders/3
use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/** @extends Factory<Order> */
class OrderFactory extends Factory
{
    public function definition(): array
    {
        return [
            'customer_id' => Customer::factory(),
            'number' => Str::upper(Str::random(8)),
            'status' => OrderStatus::Pending,
            'total' => random_int(10, 900),
            'shipping_country' => 'United States',
            'placed_at' => now()->subDay()->startOfSecond(),
        ];
    }
}
// #endregion getting-started/tutorial-orders/3
