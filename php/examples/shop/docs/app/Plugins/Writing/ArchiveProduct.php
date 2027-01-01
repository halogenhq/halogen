<?php

declare(strict_types=1);

namespace Docs\Plugins\Writing;

// #region extending/build-a-plugin/write-records
use App\Admin\ProductResource;
use App\Models\Product;
use App\Models\User;
use Halogen\Records\UserRecords;

final class ArchiveProduct
{
    /** Archives a product that its supplier stopped making. */
    public function __invoke(User $user, Product $product): void
    {
        $products = UserRecords::of(ProductResource::class, $user);

        $products->update($product, ['status' => 'archived'], $products->read($product)->version);
    }
}
// #endregion extending/build-a-plugin/write-records
