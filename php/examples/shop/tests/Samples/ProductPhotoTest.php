<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/forms-3
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Storage;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\post;

it('adds a photo to a product', function () {
    /** @var TestCase $this */
    Storage::fake('local');
    Storage::fake('public');
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $product = Product::query()->where('sku', 'KIT-2003')->firstOrFail();

    $token = post(
        "/admin/uploads?resource=products&field=images&record={$product->slug}",
        ['file' => UploadedFile::fake()->image('apron.png', 800, 800)],
        ['Accept' => 'application/json'],
    )->assertOk()->json('token');

    $this->panel()->resource(ProductResource::class)
        ->update($product, ['name' => $product->name, 'images' => [$token]])
        ->assertSaved();

    $images = $product->refresh()->images ?? [];
    expect($images)->toHaveCount(1);
    Storage::disk('public')->assertExists($images);
});
// #endregion test-and-deploy/test-resources/forms-3

beforeEach(fn () => app()->bind(ProductResource::class, 'Docs\Testing\ProductResource'));
