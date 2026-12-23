<?php

declare(strict_types=1);

namespace Docs\RecordPages;

use App\Models\Product;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class ProductPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Product $product): bool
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

    // #region resources/record-pages/policy
    /** The whole team counts stock, though only an admin changes the catalog. */
    public function restock(User $user, Product $product): bool
    {
        return true;
    }
    // #endregion resources/record-pages/policy

    private function keepsCatalog(User $user): Response
    {
        return $user->isAdmin() ? Response::allow() : Response::deny('Only an admin changes the catalog.');
    }
}
