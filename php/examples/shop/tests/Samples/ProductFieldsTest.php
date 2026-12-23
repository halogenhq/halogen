<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/forms-1
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('asks for a short SKU', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $products = $this->panel()->resource(ProductResource::class);

    $products->create()
        ->assertFormFieldExists('sku')
        ->assertFormFieldExists('category_id')
        ->assertFormFieldVisible('featured');
    $products->validate(['sku' => ''], only: ['sku'])->assertInvalid('sku');
    $products->validate(['sku' => str_repeat('A', 33)], only: ['sku'])->assertInvalid('sku');
});
// #endregion test-and-deploy/test-resources/forms-1
