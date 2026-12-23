<?php

declare(strict_types=1);

namespace Docs\Policies;

use App\Models\Category;
use App\Models\User;

final class CategoryPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Category $category): bool
    {
        return true;
    }

    // #region users-and-access/policies/lists
    public function reorder(User $user): bool
    {
        return $user->isAdmin();
    }

    public function export(User $user): bool
    {
        return $user->isAdmin();
    }

    public function import(User $user): bool
    {
        return $user->isAdmin();
    }

    public function shareViews(User $user): bool
    {
        return $user->isAdmin();
    }
    // #endregion users-and-access/policies/lists
}
