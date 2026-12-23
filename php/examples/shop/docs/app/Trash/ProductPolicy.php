<?php

declare(strict_types=1);

namespace Docs\Trash;

use App\Models\User;
use Docs\Models\Product;
use Illuminate\Auth\Access\Response;

final class ProductPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): Response
    {
        return $this->keepsCatalog($user);
    }

    public function update(User $user, Product $product): Response
    {
        return $this->keepsCatalog($user);
    }

    public function delete(User $user, Product $product): Response
    {
        return $this->keepsCatalog($user);
    }

    // #region resources/soft-deletes/trashed-filter-3
    public function restore(User $user, Product $product): Response
    {
        return $this->keepsCatalog($user);
    }

    public function forceDelete(User $user, Product $product): Response
    {
        return $this->keepsCatalog($user);
    }
    // #endregion resources/soft-deletes/trashed-filter-3

    private function keepsCatalog(User $user): Response
    {
        return $user->isAdmin() ? Response::allow() : Response::deny('Only an admin changes the catalog.');
    }
}
