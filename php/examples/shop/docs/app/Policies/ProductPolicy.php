<?php

declare(strict_types=1);

namespace Docs\Policies;

// #region users-and-access/authorization/1
use App\Models\Product;
use App\Models\User;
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

    private function keepsCatalog(User $user): Response
    {
        return $user->isAdmin() ? Response::allow() : Response::deny('Only an admin changes the catalog.');
    }
}
// #endregion users-and-access/authorization/1
