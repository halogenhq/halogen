<?php

declare(strict_types=1);

// #region tables/editable-cells/5
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Halogen\Eloquent\Columns;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it("doesn't let the staff feature a product", function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $product = Product::query()->firstOrFail();

    $this->panel()->resource(ProductResource::class)
        ->updateColumn((new Columns(Product::class))->featured, true, $product)
        ->assertForbidden();
});
// #endregion tables/editable-cells/5

beforeEach(fn () => app()->bind(ProductResource::class, 'Docs\Tables\Editable\ProductResource'));
