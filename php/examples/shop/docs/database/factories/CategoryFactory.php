<?php

namespace Database\Factories;

// #region getting-started/tutorial/products-6
use App\Models\Category;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/** @extends Factory<Category> */
class CategoryFactory extends Factory
{
    public function definition(): array
    {
        $code = Str::random(8);

        return ['name' => "Category {$code}", 'slug' => 'category-'.Str::lower($code)];
    }
}
// #endregion getting-started/tutorial/products-6
