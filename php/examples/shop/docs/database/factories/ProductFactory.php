<?php

namespace Database\Factories;

// #region getting-started/tutorial/quickstart-4
use App\Models\Product;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/** @extends Factory<Product> */
class ProductFactory extends Factory
{
    public function definition(): array
    {
        return [
            'name' => Str::headline(Str::random(8)),
            'sku' => 'SKU-'.Str::upper(Str::random(6)),
            'price' => random_int(5, 500),
            'stock' => 0,
        ];
    }
}
// #endregion getting-started/tutorial/quickstart-4
