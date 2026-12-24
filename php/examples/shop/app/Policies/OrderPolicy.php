<?php

declare(strict_types=1);

namespace App\Policies;

// #region users-and-access/policies/1
use App\Models\Order;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class OrderPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Order $order): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Order $order): bool
    {
        return true;
    }

    // #region getting-started/tutorial-actions/1
    public function ship(User $user, Order $order): Response
    {
        return $order->status->isOpen()
            ? Response::allow()
            : Response::deny('Only a pending or processing order ships.');
    }
    // #endregion getting-started/tutorial-actions/1

    public function delete(User $user, Order $order): Response
    {
        return $user->isAdmin() ? Response::allow() : Response::deny('Only an admin deletes an order.');
    }
}
// #endregion users-and-access/policies/1
