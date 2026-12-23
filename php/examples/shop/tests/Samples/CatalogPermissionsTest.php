<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/authorization-1
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Halogen\Schema\RecordAbility;
use Halogen\Schema\Status;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('lets the staff read the catalog without changing it', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $product = Product::query()->where('sku', 'KIT-2001')->firstOrFail();
    $products = $this->panel()->resource(ProductResource::class);

    $products->search('Skillet')->index()
        ->assertProp('canCreate', false)
        ->assertCanSeeTableRecords($product)
        ->assertRecordForbidden(RecordAbility::Update, $product);
    $products->edit($product)->assertForbidden();

    $products->update($product, ['name' => 'Renamed'])
        ->assertNotified(Status::Danger, 'Only an admin changes the catalog.');
    expect($product->refresh()->name)->toBe('Cast Iron Skillet');
});
// #endregion test-and-deploy/test-resources/authorization-1
