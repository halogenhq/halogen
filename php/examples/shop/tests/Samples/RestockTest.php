<?php

declare(strict_types=1);

// #region testing/actions-and-accounts/modal
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\getJson;

it('adds a delivery to the stock', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $product = Product::query()->where('sku', 'KIT-2001')->firstOrFail();
    $products = $this->panel()->resource(ProductResource::class);

    getJson("/admin/products/{$product->slug}/action-modal?action=restock")
        ->assertOk()
        ->assertJsonMissingPath('fill.quantity');

    $products->callAction('restock', $product, ['quantity' => 0])->assertInvalid('quantity');
    $products->callAction('restock', $product, ['quantity' => 12])->assertSaved();
    expect($product->refresh()->stock)->toBe(45);
});
// #endregion testing/actions-and-accounts/modal

beforeEach(fn () => app()->bind(ProductResource::class, 'Docs\Testing\ProductResource'));
