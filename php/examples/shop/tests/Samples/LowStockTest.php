<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Docs\Lenses\ProductResource;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

beforeEach(function () {
    ServesPanel::serve(ServesPanel::panel()->resources([ProductResource::class, CategoryResource::class]));
});

// #region resources/lenses/2
it('lists the products to restock', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    [$low, $enough] = Product::query()->limit(2)->get()->all();
    $low->forceFill(['stock' => 9, 'status' => ProductStatus::Active])->save();
    $enough->forceFill(['stock' => 10, 'status' => ProductStatus::Active])->save();

    $this->panel()->resource(ProductResource::class)->lens('low-stock')->index()
        ->assertCanSeeTableRecords($low)
        ->assertCanNotSeeTableRecords($enough);
});
// #endregion resources/lenses/2
