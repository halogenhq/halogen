<?php

declare(strict_types=1);

// #region forms/drafts-and-autosave/4
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('keeps the description that a pause saves', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $product = Product::query()->firstOrFail();

    $this->panel()->resource(ProductResource::class)
        ->autosave($product, ['name' => $product->name, 'description' => '<p>Closed-back, 40 hours a charge.</p>'])
        ->assertRedirect("/admin/products/{$product->slug}/edit")
        ->assertNotNotified();

    expect($product->refresh()->description)->toBe('<p>Closed-back, 40 hours a charge.</p>');
});
// #endregion forms/drafts-and-autosave/4

beforeEach(fn () => app()->bind(ProductResource::class, 'Docs\Forms\Saving\ProductResource'));
