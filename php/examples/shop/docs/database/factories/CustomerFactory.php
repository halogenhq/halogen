<?php

namespace Database\Factories;

// #region getting-started/tutorial-orders/customers-2
use App\Models\Customer;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/** @extends Factory<Customer> */
class CustomerFactory extends Factory
{
    public function definition(): array
    {
        return [
            'name' => 'Mia Mitchell',
            'email' => Str::lower(Str::random(8)).'@example.com',
            'country' => 'United States',
        ];
    }
}
// #endregion getting-started/tutorial-orders/customers-2
