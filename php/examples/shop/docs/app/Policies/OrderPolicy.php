<?php

declare(strict_types=1);

namespace Docs\Policies;

use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class OrderPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    // #region users-and-access/authorization/authorization-1
    public function update(User $user, Order $order): Response
    {
        return $order->status->isOpen()
            ? Response::allow()
            : Response::deny('Only a pending or processing order changes.');
    }

    public function delete(User $user, Order $order): Response
    {
        return $user->role === Role::Admin
            ? Response::allow()
            : Response::deny('Only an admin deletes an order.');
    }
    // #endregion users-and-access/authorization/authorization-1

    // #region users-and-access/authorization/field-authorization-1
    public function setStatus(User $user): bool
    {
        return $user->role === Role::Admin;
    }
    // #endregion users-and-access/authorization/field-authorization-1
}
