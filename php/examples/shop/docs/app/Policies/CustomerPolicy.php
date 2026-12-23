<?php

declare(strict_types=1);

namespace Docs\Policies;

use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;

final class CustomerPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Customer $customer): bool
    {
        return true;
    }

    public function delete(User $user, Customer $customer): bool
    {
        return false;
    }

    // #region users-and-access/authorization/authorization-2
    public function viewPhone(User $user): bool
    {
        return $user->role === Role::Admin;
    }
    // #endregion users-and-access/authorization/authorization-2

    // #region tables/column-basics/1
    /** What customers spend is the admins' business. */
    public function viewRevenue(User $user): bool
    {
        return $user->isAdmin();
    }
    // #endregion tables/column-basics/1
}
