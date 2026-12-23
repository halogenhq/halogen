<?php

declare(strict_types=1);

namespace Docs\Trash;

// #region resources/soft-deletes/2
use App\Models\User;
use Docs\Models\Customer;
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

    public function delete(User $user, Customer $customer): Response
    {
        return $this->admin($user, 'Only an admin deletes a customer.');
    }

    public function restore(User $user, Customer $customer): Response
    {
        return $this->admin($user, 'Only an admin restores a customer.');
    }

    public function forceDelete(User $user, Customer $customer): Response
    {
        return $this->admin($user, 'Only an admin deletes a customer for good.');
    }

    private function admin(User $user, string $denial): Response
    {
        return $user->isAdmin() ? Response::allow() : Response::deny($denial);
    }
}
// #endregion resources/soft-deletes/2
