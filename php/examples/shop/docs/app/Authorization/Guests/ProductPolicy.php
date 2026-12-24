<?php

declare(strict_types=1);

namespace Docs\Authorization\Guests;

// #region users-and-access/authorization/guest-access-1
use App\Enums\ProductStatus;
use App\Models\Product;
use App\Models\User;

final class ProductPolicy
{
    public function viewAny(?User $user): bool
    {
        return true;
    }

    public function view(?User $user, Product $product): bool
    {
        return $user?->isAdmin() === true || $product->status === ProductStatus::Active;
    }

    public function create(User $user): bool
    {
        return $user->isAdmin();
    }

    public function update(User $user, Product $product): bool
    {
        return $user->isAdmin();
    }

    public function delete(User $user, Product $product): bool
    {
        return $user->isAdmin();
    }
}
// #endregion users-and-access/authorization/guest-access-1
