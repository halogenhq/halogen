<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region users-and-access/authorization/guest-access-3
use App\Models\Product;

use function Pest\Laravel\get;

it('opens the catalog alone to a guest', function () {
    $product = Product::query()->where('sku', 'KIT-2001')->firstOrFail();

    get('/admin/catalog')->assertOk()->assertSee('Cast Iron Skillet');
    get("/admin/catalog/{$product->slug}")->assertOk();
    get("/admin/catalog/{$product->slug}/edit")->assertRedirect('/admin/login');
    get('/admin/orders')->assertRedirect('/admin/login');
});
// #endregion users-and-access/authorization/guest-access-3

beforeEach(fn () => OpenCatalog::serve());
