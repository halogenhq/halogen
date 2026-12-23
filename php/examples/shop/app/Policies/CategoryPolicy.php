<?php

declare(strict_types=1);

namespace App\Policies;

use App\Models\Category;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class CategoryPolicy
{
    use KeepsCatalog;

    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Category $category): bool
    {
        return true;
    }

    public function create(User $user): Response
    {
        return $this->keepsCatalog($user);
    }

    public function update(User $user, Category $category): Response
    {
        return $this->keepsCatalog($user);
    }

    public function delete(User $user, Category $category): Response
    {
        return $this->keepsCatalog($user);
    }

    // #region tables/reordering/2
    public function reorder(User $user): Response
    {
        return $this->keepsCatalog($user);
    }
    // #endregion tables/reordering/2
}
