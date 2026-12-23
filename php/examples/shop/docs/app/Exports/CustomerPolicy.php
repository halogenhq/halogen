<?php

declare(strict_types=1);

namespace Docs\Exports;

use App\Models\Customer;
use App\Models\User;
use Illuminate\Auth\Access\Response;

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
        return $user->isAdmin();
    }

    // #region resources/exports/7
    public function export(User $user): Response
    {
        return $user->isAdmin()
            ? Response::allow()
            : Response::deny('Only an admin exports the customers.');
    }
    // #endregion resources/exports/7
}
