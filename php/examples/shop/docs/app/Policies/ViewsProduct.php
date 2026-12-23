<?php

declare(strict_types=1);

namespace Docs\Policies;

use App\Enums\ProductStatus;
use App\Models\Product;
use App\Models\User;

final class ViewsProduct
{
    // #region users-and-access/policies/records
    public function view(User $user, Product $product): bool
    {
        return $user->isAdmin() || $product->status !== ProductStatus::Archived;
    }

    public function viewActivity(User $user, Product $product): bool
    {
        return $user->isAdmin();
    }

    public function restore(User $user, Product $product): bool
    {
        return $user->isAdmin();
    }

    public function forceDelete(User $user, Product $product): bool
    {
        return false;
    }
    // #endregion users-and-access/policies/records
}
