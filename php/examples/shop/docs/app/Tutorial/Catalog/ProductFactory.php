<?php

declare(strict_types=1);

namespace Docs\Tutorial\Catalog;

// #region getting-started/tutorial/products-5
use App\Models\Category;
use App\Models\Product;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/** @extends Factory<Product> */
class ProductFactory extends Factory
{
    public function definition(): array
    {
        $code = Str::random(8);

        return [
            'category_id' => Category::factory(),
            'name' => "Product {$code}",
            'slug' => 'product-'.Str::lower($code),
            'sku' => 'SKU-'.Str::upper($code),
            'price' => random_int(5, 500),
        ];
    }
}
// #endregion getting-started/tutorial/products-5
