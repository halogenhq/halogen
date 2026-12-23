<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/tables-1
use App\Admin\ProductResource;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('finds the active headphones', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $aria = Product::query()->where('sku', 'AUD-1001')->firstOrFail();
    $studio = Product::query()->where('sku', 'AUD-1003')->firstOrFail();
    $skillet = Product::query()->where('sku', 'KIT-2001')->firstOrFail();

    $this->panel()->resource(ProductResource::class)
        ->search('headphones')
        ->sort('name', SortDirection::Descending)
        ->filter('status', ProductStatus::Active)
        ->index()
        ->assertTableFilterExists('status')
        ->assertCountTableRecords(2)
        ->assertCanSeeTableRecords($studio, $aria)
        ->assertCanNotSeeTableRecords($skillet)
        ->assertProp('records.data.0.name', $studio->name);
});
// #endregion test-and-deploy/test-resources/tables-1
