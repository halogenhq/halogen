<?php

namespace Database\Factories;

// #region getting-started/tutorial-orders/view-page-3
use App\Models\Order;
use App\Models\OrderItem;
use App\Models\Product;
use Illuminate\Database\Eloquent\Factories\Factory;

/** @extends Factory<OrderItem> */
class OrderItemFactory extends Factory
{
    public function definition(): array
    {
        return [
            'order_id' => Order::factory(),
            'product_id' => Product::factory(),
            'quantity' => 1,
            'unit_price' => random_int(5, 500),
        ];
    }
}
// #endregion getting-started/tutorial-orders/view-page-3
