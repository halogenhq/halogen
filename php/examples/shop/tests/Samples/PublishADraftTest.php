<?php

declare(strict_types=1);

// #region resources/drafts-and-publishing/test
use App\Admin\ProductResource;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\patchJson;

it('needs a description to publish a draft', function () {
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $product = Product::query()->firstOrFail();
    $product->forceFill(['status' => ProductStatus::Draft])->save();
    $publish = fn (string $description) => patchJson("/admin/products/{$product->slug}?_button=publish", [
        'name' => $product->name,
        'description' => $description,
        'status' => ProductStatus::Draft,
    ], ['If-Match' => '*']);

    $publish('')->assertUnprocessable()->assertJsonValidationErrors('description');
    $publish('Closed-back, 40 hours a charge.')->assertRedirect("/admin/products/{$product->slug}/edit");

    expect($product->refresh()->status)->toBe(ProductStatus::Active);
});
// #endregion resources/drafts-and-publishing/test

beforeEach(fn () => app()->bind(ProductResource::class, 'Docs\Pages\Drafts\ProductResource'));
